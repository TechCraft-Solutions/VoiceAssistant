/* sys lib */
use cpal::{
  traits::{DeviceTrait, HostTrait, StreamTrait},
  SampleFormat,
};
use rand::{thread_rng, Rng};
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::{sleep, Duration};
use vosk::{CompleteResult, DecodingState, Model, PartialResult, Recognizer};

/* models */
use crate::models::{
  command,
  response::{Response, Status},
  settings::SettingsModel,
  voice_config::{Language, VoiceConfig},
};

/* services */
use crate::services::{ai::AiService, command::CommandService, tts::TtsService};

/* types */
type AiServiceMutex = TokioMutex<AiService>;
type TtsServiceMutex = TokioMutex<TtsService>;

const WAKE_WORD_RESPONSES: &[&str] = &[
  "listen.wav",
  "yes_sir.wav",
  "your_service.wav",
  "can_help.wav",
  "ready_commands.wav",
];

const COMMAND_CONFIRMATION_PHRASES: &[&str] = &[
  "yes_sir.wav",
  "doing_it.wav",
  "affirmative.wav",
  "roger_that.wav",
  "understood.wav",
];

#[derive(Clone, Serialize)]
#[allow(non_snake_case)]
struct Payload {
  #[serde(rename = "isListening")]
  isListening: bool,
}

#[derive(Clone, Copy, PartialEq)]
#[allow(non_snake_case)]
enum ListeningState {
  WaitingForWakeWord,
  CommandMode { startTime: std::time::Instant },
  ChatMode,
}

#[derive(Clone)]
enum TtsCommand {
  PlayFile(String),
  PlayConfirmation(String, Vec<String>),
  ProcessChatRequest(
    String,
    Arc<AiServiceMutex>,
    Arc<TtsServiceMutex>,
    Arc<AtomicBool>,
  ),
  StopSpeech(Arc<TtsServiceMutex>),
}

#[allow(non_snake_case)]
pub struct VoiceService {
  voiceConfig: VoiceConfig,
  currentLanguage: Language,
  activeModel: Arc<Model>,
  voiceRecognizer: Arc<Mutex<Recognizer>>,
  audioDevice: cpal::Device,
  audioConfig: cpal::SupportedStreamConfig,
  stopTx: Arc<Mutex<Option<mpsc::Sender<()>>>>,
  commandService: Arc<Mutex<CommandService>>,
  ttsService: Arc<TtsServiceMutex>,
  aiService: Arc<AiServiceMutex>,
  appHandle: AppHandle,
  voiceSettings: Arc<Mutex<SettingsModel>>,
  is_processing_chat: Arc<AtomicBool>,
}

impl VoiceService {
  #[allow(non_snake_case)]
  pub fn new(
    voiceConfig: &VoiceConfig,
    commandService: Arc<Mutex<CommandService>>,
    ttsService: Arc<TtsServiceMutex>,
    aiService: Arc<AiServiceMutex>,
    appHandle: AppHandle,
    voiceSettings: Arc<Mutex<SettingsModel>>,
  ) -> Result<Self, String> {
    let activeModel = voiceConfig.loadModel(voiceConfig.selectedLanguage.clone())?;

    let voiceRecognizer = Recognizer::new(&activeModel, 16000.0)
      .ok_or_else(|| "Failed to create Vosk recognizer".to_string())?;
    let voiceRecognizerArc = Arc::new(Mutex::new(voiceRecognizer));

    let host = cpal::default_host();
    let audioDevice = host
      .default_input_device()
      .ok_or_else(|| "No default input device found".to_string())?;

    let audioConfig = audioDevice
      .supported_input_configs()
      .map_err(|e| format!("Error querying audio configs: {}", e))?
      .find(|config| {
        config.channels() == 1
          && config.sample_format() == SampleFormat::F32
          && config.min_sample_rate().0 <= 16000
          && config.max_sample_rate().0 >= 16000
      })
      .ok_or_else(|| "No compatible audio config found (1 channel, f32, 16kHz)".to_string())?
      .with_sample_rate(cpal::SampleRate(16000));

    Ok(VoiceService {
      voiceConfig: voiceConfig.clone(),
      currentLanguage: voiceConfig.selectedLanguage.clone(),
      activeModel,
      voiceRecognizer: voiceRecognizerArc,
      audioDevice,
      audioConfig,
      commandService,
      ttsService,
      aiService,
      appHandle,
      stopTx: Arc::new(Mutex::new(None)),
      voiceSettings,
      is_processing_chat: Arc::new(AtomicBool::new(false)),
    })
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let language = match settings.selectedVoiceLanguage.as_str() {
      "English" => Language::English,
      "Russian" => Language::Russian,
      _ => Language::English,
    };
    let _ = self.setLanguage(language);
  }

  #[allow(non_snake_case)]
  pub fn setLanguage(&mut self, language: Language) -> Result<(), String> {
    if language == self.currentLanguage {
      return Ok(());
    }
    let model = self.voiceConfig.loadModel(language.clone())?;
    self.activeModel = model;
    let newVoiceRecognizer = Recognizer::new(&self.activeModel, 16000.0).ok_or_else(|| {
      format!(
        "Failed to create Vosk recognizer for language: {:?}",
        language
      )
    })?;
    *self.voiceRecognizer.lock().unwrap() = newVoiceRecognizer;
    self.currentLanguage = language;
    Ok(())
  }

  #[allow(non_snake_case)]
  pub fn startRecognition(&mut self) -> Response {
    if self.stopTx.lock().unwrap().is_some() {
      return Response::info("Voice recognition already active.".to_string(), Value::Null);
    }

    let voiceRecognizerClone = self.voiceRecognizer.clone();
    let commandServiceClone = self.commandService.clone();
    let ttsServiceClone = self.ttsService.clone();
    let audioConfigClone = self.audioConfig.clone();
    let audioDeviceClone = self.audioDevice.clone();
    let stopTxArc = self.stopTx.clone();
    let appHandleClone = self.appHandle.clone();
    let voiceSettingsClone = self.voiceSettings.clone();

    let (stopTx, stopRx) = mpsc::channel::<()>();
    let (ttsTx, ttsRx) = mpsc::channel::<TtsCommand>();

    let ttsServiceCloneForTask = ttsServiceClone.clone();
    let commandServiceForTask = commandServiceClone.clone();

    tokio::spawn(async move {
      let handle = tokio::runtime::Handle::current();
      tokio::task::spawn_blocking(move || loop {
        match ttsRx.recv() {
          Ok(command) => {
            let ttsServiceCloneForTask = ttsServiceCloneForTask.clone();
            let commandServiceForTask = commandServiceForTask.clone();
            handle.spawn(async move {
              match command {
                TtsCommand::PlayFile(fileName) => {
                  let resolvedPath = std::env::current_dir()
                    .unwrap()
                    .join("assets")
                    .join(fileName);
                  if !resolvedPath.exists() {
                    println!("TTS: File does not exist: {}", resolvedPath.display());
                  } else {
                    let mut service = ttsServiceCloneForTask.lock().await;
                    let _ = service.speak(&resolvedPath.to_string_lossy(), "file").await;
                  }
                }
                TtsCommand::PlayConfirmation(fileName, commandsToExecute) => {
                  let resolvedPath = std::env::current_dir()
                    .unwrap()
                    .join("assets")
                    .join(fileName);
                  if !resolvedPath.exists() {
                    println!("TTS: Conf File does not exist: {}", resolvedPath.display());
                  } else {
                    let mut service = ttsServiceCloneForTask.lock().await;
                    let _ = service.speak(&resolvedPath.to_string_lossy(), "file").await;
                  }
                  sleep(Duration::from_secs(2)).await;
                  for commandPart in commandsToExecute {
                    let serviceLock = commandServiceForTask.lock().unwrap();
                    let executionResult = serviceLock.executeCommand(&commandPart);
                    drop(serviceLock);
                    if let Some(result) = executionResult {
                      if result.contains("Error") {
                        println!("TTS: Command execution failed: {}", result);
                      }
                    }
                  }
                }
                TtsCommand::ProcessChatRequest(prompt, aiService, ttsService, isProcessingFlag) => {
                  isProcessingFlag.store(true, Ordering::SeqCst);

                  println!("Processing chat request: {}", prompt);

                  let mut aiServiceLock = aiService.lock().await;
                  let aiResponse = aiServiceLock.generateText(&prompt).await;
                  drop(aiServiceLock);

                  let isSuccess = matches!(aiResponse.status, Status::Success);
                  if isSuccess {
                    if let Some(responseText) = aiResponse.data.as_str() {
                      println!("AI Response: {}", responseText);

                      let cleanedText = responseText.replace("**", "");

                      let mut ttsServiceLock = ttsService.lock().await;
                      let _resp = ttsServiceLock.speak(&cleanedText, "text").await;
                    }
                  } else {
                    println!("AI request failed: {}", aiResponse.message);
                  }

                  isProcessingFlag.store(false, Ordering::SeqCst);
                }
                TtsCommand::StopSpeech(ttsService) => {
                  println!("Stopping current speech process");
                  let service = ttsService.lock().await;
                  service.stopSpeech();
                }
              }
            });
          }
          Err(_) => break,
        }
      })
      .await
      .unwrap();
    });

    let ttsTxClone = ttsTx.clone();
    let aiServiceClone = self.aiService.clone();
    let isProcessingFlag = self.is_processing_chat.clone();

    thread::spawn(move || {
      let mut lastRecognizedText = String::new();
      let mut currentState = ListeningState::WaitingForWakeWord;
      let errFn = |err| eprintln!("Audio stream error: {}", err);

      let stream = audioDeviceClone
        .build_input_stream(
          &audioConfigClone.into(),
          move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let mut voiceRecognizer = voiceRecognizerClone.lock().unwrap();
            let i16Data: Vec<i16> = data
              .iter()
              .map(|&sample| (sample * 32767.0) as i16)
              .collect();
            let state = voiceRecognizer.accept_waveform(&i16Data).unwrap();

            let recognizedText = match state {
              DecodingState::Running => {
                let partial: PartialResult = voiceRecognizer.partial_result().into();
                partial.partial.to_string()
              }
              DecodingState::Finalized => {
                let result: CompleteResult = voiceRecognizer.result().into();
                result
                  .single()
                  .map_or(String::new(), |s| s.text.to_string())
              }
              _ => String::new(),
            };

            if let ListeningState::CommandMode { startTime } = currentState {
              let voiceSettingsLock = voiceSettingsClone.lock().unwrap();
              let timeoutDuration =
                std::time::Duration::from_secs(voiceSettingsLock.listeningTimeoutSeconds);
              if startTime.elapsed() >= timeoutDuration {
                currentState = ListeningState::WaitingForWakeWord;
              }
              drop(voiceSettingsLock);
            }

            if !recognizedText.is_empty()
              && recognizedText != lastRecognizedText
              && state == DecodingState::Finalized
            {
              println!("Recognized: '{}'", recognizedText);
              let voiceSettingsLock = voiceSettingsClone.lock().unwrap();
              let wakeWord = voiceSettingsLock.wakeWord.to_lowercase();
              drop(voiceSettingsLock);

              match currentState {
                ListeningState::WaitingForWakeWord => {
                  if recognizedText.to_lowercase().contains(&wakeWord) {
                    currentState = ListeningState::CommandMode {
                      startTime: std::time::Instant::now(),
                    };
                    let randomIndex = thread_rng().gen_range(0..WAKE_WORD_RESPONSES.len());
                    let responseFile = WAKE_WORD_RESPONSES[randomIndex].to_string();
                    let _ = ttsTxClone.send(TtsCommand::PlayFile(responseFile));
                  }
                }
                ListeningState::CommandMode { .. } => {
                  let textLower = recognizedText.to_lowercase();

                  if textLower.contains("stop listen") {
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("understood.wav".to_string()));
                    let _ = appHandleClone.emit("VoskStateChanged", Payload { isListening: false });
                    if let Some(stopper) = stopTxArc.lock().unwrap().take() {
                      let _ = stopper.send(());
                    }
                    return;
                  }

                  if textLower.contains("switch to chat") {
                    currentState = ListeningState::ChatMode;
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("can_help.wav".to_string()));
                  }

                  let commandsLock = commandServiceClone.lock().unwrap();
                  let availableCommands = commandsLock.getCommands().clone();
                  let commandsToExecute =
                    parseCommandPhrases(&recognizedText, &availableCommands, &commandServiceClone);
                  drop(commandsLock);

                  if !commandsToExecute.is_empty() {
                    let randomIndex = thread_rng().gen_range(0..COMMAND_CONFIRMATION_PHRASES.len());
                    let confirmationFile = COMMAND_CONFIRMATION_PHRASES[randomIndex].to_string();
                    let _ = ttsTxClone.send(TtsCommand::PlayConfirmation(
                      confirmationFile,
                      commandsToExecute,
                    ));
                  }
                }
                ListeningState::ChatMode => {
                  let voiceSettingsLock = voiceSettingsClone.lock().unwrap();
                  let wakeWord = voiceSettingsLock.wakeWord.to_lowercase();
                  drop(voiceSettingsLock);

                  let textLower = recognizedText.to_lowercase();

                  if textLower.contains("exit from chat") || textLower.contains("stop chat") {
                    currentState = ListeningState::CommandMode {
                      startTime: std::time::Instant::now(),
                    };
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("can_help.wav".to_string()));
                  } else if recognizedText.to_lowercase().contains(&wakeWord) {
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("can_help.wav".to_string()));
                  } else if textLower.contains("stop speech") {
                    println!("Stopping speech 1");
                    let _ = ttsTxClone.send(TtsCommand::StopSpeech(ttsServiceClone.clone()));
                  } else if !isProcessingFlag.load(Ordering::SeqCst) {
                    let _ = ttsTxClone.send(TtsCommand::ProcessChatRequest(
                      recognizedText.clone(),
                      aiServiceClone.clone(),
                      ttsServiceClone.clone(),
                      isProcessingFlag.clone(),
                    ));
                  }
                }
              }

              lastRecognizedText = recognizedText;
            } else if recognizedText.is_empty() && state == DecodingState::Finalized {
              lastRecognizedText.clear();
            }
          },
          errFn,
          None,
        )
        .expect("Failed to build input stream");

      stream.play().expect("Failed to play stream");
      let _ = stopRx.recv();
      stream.pause().expect("Failed to pause stream");
      println!("Audio stream stopped");
    });

    *self.stopTx.lock().unwrap() = Some(stopTx);
    let _ = self
      .appHandle
      .emit("VoskStateChanged", Payload { isListening: true });

    Response::success("Voice recognition initiated".to_string(), Value::Null)
  }

  #[allow(non_snake_case)]
  pub fn stopRecognition(&mut self) -> Response {
    if let Some(stopTx) = self.stopTx.lock().unwrap().take() {
      if stopTx.send(()).is_err() {
        return Response::error("Failed to send stop signal".to_string());
      }
      let _ = self
        .appHandle
        .emit("VoskStateChanged", Payload { isListening: false });
      Response::success("Voice recognition halted".to_string(), Value::Null)
    } else {
      Response::info("Voice recognition not running".to_string(), Value::Null)
    }
  }
}

#[allow(non_snake_case)]
fn parseCommandPhrases(
  text: &str,
  availableCommands: &[command::Command],
  _commandService: &Arc<Mutex<CommandService>>,
) -> Vec<String> {
  let mut matchedParts = Vec::new();
  let separators = [
    " and ",
    " then ",
    ";",
    ",",
    " also ",
    " next ",
    " after ",
    " followed by ",
  ];

  let mut commandParts: Vec<String> = vec![text.to_string()];

  for sep in &separators {
    let mut newParts = Vec::new();
    for part in commandParts {
      if part.contains(sep) {
        let splits: Vec<String> = part
          .split(sep)
          .map(|s| s.trim().to_string())
          .filter(|s| !s.is_empty())
          .collect();
        newParts.extend(splits);
      } else {
        newParts.push(part);
      }
    }
    commandParts = newParts;
  }

  for part in commandParts {
    if part.trim().is_empty() {
      continue;
    }

    for command in availableCommands {
      let trigger = command.triggerPhrase.to_lowercase();
      if part.to_lowercase().contains(&trigger) {
        matchedParts.push(part);
        break;
      }
    }
  }

  matchedParts
}
