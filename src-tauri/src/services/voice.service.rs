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
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::{sleep, Duration};
use vosk::{CompleteResult, DecodingState, Model, PartialResult, Recognizer};

/* models */
use crate::models::{
  command,
  response::{Response, Status},
  settings::SettingsModel,
  voice_config::{Language, STTType, VoiceConfig},
};

/* services */
use crate::services::{ai::AiService, command::CommandService, tts::TtsService};

/* types */
type AiServiceMutex = TokioMutex<AiService>;
type TtsServiceMutex = TokioMutex<TtsService>;

const WAKE_WORD_RESPONSES: &[&str] = &[
  "audio/listen.wav",
  "audio/yes_sir.wav",
  "audio/your_service.wav",
  "audio/can_help.wav",
  "audio/ready_commands.wav",
];

const COMMAND_CONFIRMATION_PHRASES: &[&str] = &[
  "audio/yes_sir.wav",
  "audio/doing_it.wav",
  "audio/affirmative.wav",
  "audio/roger_that.wav",
  "audio/understood.wav",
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
  activeModel: Option<Arc<Model>>,
  voiceRecognizer: Option<Arc<Mutex<Recognizer>>>,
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
    let host = cpal::default_host();
    let audioDevice = host
      .default_input_device()
      .ok_or_else(|| "No default input device found".to_string())?;

    let supportedConfig = audioDevice
      .supported_input_configs()
      .map_err(|e| format!("Error querying audio configs: {}", e))?
      .find(|config| {
        config.channels() == 1
          && config.min_sample_rate().0 <= 16000
          && config.max_sample_rate().0 >= 16000
          && matches!(
            config.sample_format(),
            SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16
          )
      })
      .ok_or_else(|| {
        "No compatible audio config found (1 channel, 16kHz, F32/I16/U16)".to_string()
      })?;

    let sampleFormat = supportedConfig.sample_format();
    let audioConfig = supportedConfig.with_sample_rate(cpal::SampleRate(16000));

    let (activeModel, voiceRecognizer) = if matches!(voiceConfig.selectedSTT, STTType::Local) {
      if voiceConfig.modelExists(&Language::English) {
        match voiceConfig.loadModel(&Language::English) {
          Ok(model) => {
            let recognizer = Recognizer::new(&model, 16000.0)
              .ok_or_else(|| "Failed to create Vosk recognizer".to_string())?;
            (Some(model), Some(Arc::new(Mutex::new(recognizer))))
          }
          Err(err) => {
            println!("Warning: Failed to load STT model: {}", err);
            println!("STT functionality will be disabled.");
            (None, None)
          }
        }
      } else {
        println!("Warning: Local STT models not found in the registered paths. STT functionality will be disabled. Specify model paths in settings to enable Local STT.");
        (None, None)
      }
    } else {
      // For non-local STT (like Google STT/Gemini), no local model loading needed
      (None, None)
    };

    Ok(VoiceService {
      voiceConfig: voiceConfig.clone(),
      currentLanguage: Language::English,
      activeModel,
      voiceRecognizer,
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
    if self.voiceConfig.modelExists(&language) {
      match self.voiceConfig.loadModel(&language.clone()) {
        Ok(model) => {
          self.activeModel = Some(model.clone());
          let newVoiceRecognizer = Recognizer::new(&model, 16000.0).ok_or_else(|| {
            format!(
              "Failed to create Vosk recognizer for language: {:?}",
              language
            )
          })?;
          if let Some(ref voice_recognizer) = self.voiceRecognizer {
            *voice_recognizer.lock().unwrap() = newVoiceRecognizer;
          }
          self.currentLanguage = language;
          Ok(())
        }
        Err(e) => {
          println!("Failed to load model for language {:?}: {}", language, e);
          Ok(())
        }
      }
    } else {
      println!(
        "Warning: Model for language {:?} not found. STT functionality will be disabled.",
        language
      );
      Ok(())
    }
  }

  #[allow(non_snake_case)]
  pub fn updateVoiceConfig(&mut self, voiceConfig: &VoiceConfig) -> Result<(), String> {
    self.voiceConfig = voiceConfig.clone();

    if voiceConfig.modelExists(&self.currentLanguage) {
      match voiceConfig.loadModel(&self.currentLanguage) {
        Ok(model) => {
          let recognizer = Recognizer::new(&model, 16000.0)
            .ok_or_else(|| "Failed to create Vosk recognizer".to_string())?;
          self.activeModel = Some(model);
          self.voiceRecognizer = Some(Arc::new(Mutex::new(recognizer)));
          println!(
            "Successfully loaded STT model for language: {:?}",
            self.currentLanguage
          );
          Ok(())
        }
        Err(err) => {
          println!(
            "Warning: Failed to load STT model for {:?}: {}",
            self.currentLanguage, err
          );
          println!("STT functionality will be disabled.");
          self.activeModel = None;
          self.voiceRecognizer = None;
          Err(format!(
            "Failed to load model for language {:?}: {}",
            self.currentLanguage, err
          ))
        }
      }
    } else {
      println!(
        "Warning: No model path specified for language {:?}. STT functionality will be disabled.",
        self.currentLanguage
      );
      self.activeModel = None;
      self.voiceRecognizer = None;
      Err(format!(
        "No model path for language {:?}",
        self.currentLanguage
      ))
    }
  }

  #[allow(non_snake_case)]
  pub fn startRecognition(&mut self) -> Response {
    if self.stopTx.lock().unwrap().is_some() {
      let response = Response::info("Voice recognition already active.".to_string(), Value::Null);
      let _ = self
        .appHandle
        .emit("ResponseNotification", response.clone());
      return response;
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

    let appHandleCloneForTts = appHandleClone.clone();
    tokio::spawn(async move {
      let handle = tokio::runtime::Handle::current();
      let appHandleRef = appHandleCloneForTts;
      tokio::task::spawn_blocking(move || loop {
        match ttsRx.recv() {
          Ok(command) => {
            let ttsServiceCloneForTask = ttsServiceCloneForTask.clone();
            let commandServiceForTask = commandServiceForTask.clone();
            let appHandleForAsync = appHandleRef.clone();
            handle.spawn(async move {
              match command {
                TtsCommand::PlayFile(fileName) => {
                  let resolvedPath = appHandleForAsync
                    .path()
                    .resolve(fileName, tauri::path::BaseDirectory::Resource)
                    .map_err(|e| format!("Failed to resolve resource path: {}", e))
                    .unwrap();
                  // .resource_dir()
                  // .unwrap()
                  // .join("resources")
                  // .join(fileName);
                  if !resolvedPath.exists() {
                    println!("TTS: File does not exist: {}", resolvedPath.display());
                  } else {
                    let mut service = ttsServiceCloneForTask.lock().await;
                    let _ = service.speak(&resolvedPath.to_string_lossy(), "file").await;
                  }
                }
                TtsCommand::PlayConfirmation(fileName, commandsToExecute) => {
                  let resolvedPath = appHandleForAsync
                    .path()
                    .resolve(fileName, tauri::path::BaseDirectory::Resource)
                    .map_err(|e| format!("Failed to resolve resource path: {}", e))
                    .unwrap();
                  // .resource_dir()
                  // .unwrap()
                  // .join("resources")
                  // .join(fileName);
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
                      let status = if result.contains("Error") {
                        "error"
                      } else {
                        "success"
                      };
                      let responseData = serde_json::json!({
                        "operation": "command_execution",
                        "command": commandPart,
                        "result": result
                      });
                      let notification = Response::new(
                        match status {
                          "success" => Status::Success,
                          "error" => Status::Error,
                          _ => Status::Info,
                        },
                        result.clone(),
                        responseData,
                      );
                      let _ = appHandleForAsync.emit("ResponseNotification", notification);
                      if result.contains("Error") {
                        println!("TTS: Command execution failed: {}", result);
                      } else {
                        println!("TTS: Command executed: {}", result);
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

                  let _ = appHandleForAsync.emit("ResponseNotification", aiResponse.clone());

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
            if voiceRecognizerClone.is_none() {
              return;
            }
            let mut voiceRecognizer = voiceRecognizerClone.as_ref().unwrap().lock().unwrap();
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
                    let _ =
                      ttsTxClone.send(TtsCommand::PlayFile("audio/understood.wav".to_string()));
                    let _ = appHandleClone.emit("VoskStateChanged", Payload { isListening: false });
                    if let Some(stopper) = stopTxArc.lock().unwrap().take() {
                      let _ = stopper.send(());
                    }
                    return;
                  }

                  if textLower.contains("switch to chat") {
                    currentState = ListeningState::ChatMode;
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("audio/can_help.wav".to_string()));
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
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("audio/can_help.wav".to_string()));
                  } else if recognizedText.to_lowercase().contains(&wakeWord) {
                    let _ = ttsTxClone.send(TtsCommand::PlayFile("audio/can_help.wav".to_string()));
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
    let response = Response::success("Voice recognition initiated".to_string(), Value::Null);
    let _ = self
      .appHandle
      .emit("ResponseNotification", response.clone());
    let _ = self
      .appHandle
      .emit("VoskStateChanged", Payload { isListening: true });

    response
  }

  #[allow(non_snake_case)]
  pub fn stopRecognition(&mut self) -> Response {
    if let Some(stopTx) = self.stopTx.lock().unwrap().take() {
      if stopTx.send(()).is_err() {
        let response = Response::error("Failed to send stop signal".to_string());
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        return response;
      }
      let response = Response::success("Voice recognition halted".to_string(), Value::Null);
      let _ = self
        .appHandle
        .emit("ResponseNotification", response.clone());
      let _ = self
        .appHandle
        .emit("VoskStateChanged", Payload { isListening: false });
      response
    } else {
      let response = Response::info("Voice recognition not running".to_string(), Value::Null);
      let _ = self
        .appHandle
        .emit("ResponseNotification", response.clone());
      response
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
