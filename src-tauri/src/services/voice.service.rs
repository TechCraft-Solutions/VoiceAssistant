/* sys lib */
use cpal::{
  traits::{DeviceTrait, HostTrait, StreamTrait},
  SampleFormat,
};
use rand::{thread_rng, Rng};
use serde::Serialize;
use serde_json::Value;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::{sleep, Duration};
use vosk::{CompleteResult, DecodingState, Model, PartialResult, Recognizer};

/* models */
use crate::models::{
  response::Response,
  settings::SettingsModel,
  voice_config::{Language, VoiceConfig},
};

/* services */
use crate::services::{command::CommandService, tts::TtsService};

/* types */
type TtsServiceMutex = TokioMutex<TtsService>;

const WAKE_WORD_RESPONSES: &[&str] = &[
  "src-tauri/assets/listen.wav",
  "src-tauri/assets/yes_sir.wav",
  "src-tauri/assets/your_service.wav",
  "src-tauri/assets/can_help.wav",
  "src-tauri/assets/ready_commands.wav",
];

const COMMAND_CONFIRMATION_PHRASES: &[&str] = &[
  "src-tauri/assets/yes_sir.wav",
  "src-tauri/assets/doing_it.wav",
  "src-tauri/assets/affirmative.wav",
  "src-tauri/assets/roger_that.wav",
  "src-tauri/assets/understood.wav",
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
}

#[derive(Clone)]
enum TtsCommand {
  PlayFile(String),
  PlayConfirmation(String, String, Vec<String>),
}

#[allow(non_snake_case)]
pub struct VoiceService {
  voiceModelMap: std::collections::HashMap<Language, Arc<Model>>,
  activeModel: Arc<Model>,
  voiceRecognizer: Arc<Mutex<Recognizer>>,
  audioDevice: cpal::Device,
  audioConfig: cpal::SupportedStreamConfig,
  stopTx: Arc<Mutex<Option<mpsc::Sender<()>>>>,
  commandService: Arc<Mutex<CommandService>>,
  ttsService: Arc<TtsServiceMutex>,
  appHandle: AppHandle,
  voiceSettings: Arc<Mutex<SettingsModel>>,
}

impl VoiceService {
  #[allow(non_snake_case)]
  pub fn new(
    voiceConfig: &VoiceConfig,
    commandService: Arc<Mutex<CommandService>>,
    ttsService: Arc<TtsServiceMutex>,
    appHandle: AppHandle,
    voiceSettings: Arc<Mutex<SettingsModel>>,
  ) -> Result<Self, String> {
    let mut voiceModelMap = std::collections::HashMap::new();

    if let Some(model) = Model::new(&voiceConfig.englishModelPath) {
      voiceModelMap.insert(Language::English, Arc::new(model));
    } else {
      println!(
        "Warning: Failed to load English model from: {}",
        voiceConfig.englishModelPath
      );
    }

    if let Some(model) = Model::new(&voiceConfig.russianModelPath) {
      voiceModelMap.insert(Language::Russian, Arc::new(model));
    } else {
      println!(
        "Warning: Failed to load Russian model from: {}",
        voiceConfig.russianModelPath
      );
    }

    if voiceModelMap.is_empty() {
      return Err("No Vosk models could be loaded.".to_string());
    }

    let activeModel = voiceModelMap
      .get(&voiceConfig.selectedLanguage)
      .or_else(|| voiceModelMap.values().next())
      .cloned()
      .unwrap();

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
      voiceModelMap,
      activeModel,
      voiceRecognizer: voiceRecognizerArc,
      audioDevice,
      audioConfig,
      commandService,
      ttsService,
      appHandle,
      stopTx: Arc::new(Mutex::new(None)),
      voiceSettings,
    })
  }

  #[allow(non_snake_case)]
  pub fn setLanguage(&mut self, language: Language) -> Result<(), String> {
    if let Some(model) = self.voiceModelMap.get(&language) {
      self.activeModel = model.clone();
      let newVoiceRecognizer = Recognizer::new(&self.activeModel, 16000.0).ok_or_else(|| {
        format!(
          "Failed to create Vosk recognizer for language: {:?}",
          language
        )
      })?;
      *self.voiceRecognizer.lock().unwrap() = newVoiceRecognizer;
      Ok(())
    } else {
      Err(format!("Model for language {:?} not available", language))
    }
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
                TtsCommand::PlayFile(filePath) => {
                  println!("TTS: Playing file: {}", filePath);
                  let fileName = filePath
                    .strip_prefix("src-tauri/assets/")
                    .unwrap_or(&filePath);
                  let resolvedPath = std::env::current_dir()
                    .unwrap()
                    .join("assets")
                    .join(fileName);
                  println!("TTS: Resolved path: {}", resolvedPath.display());
                  if !resolvedPath.exists() {
                    println!("TTS: File does not exist: {}", resolvedPath.display());
                  } else {
                    println!("TTS: File exists, playing: {}", resolvedPath.display());
                    let service = ttsServiceCloneForTask.lock().await;
                    service.playFile(&resolvedPath.to_string_lossy()).await;
                    println!("TTS: Finished playing file: {}", resolvedPath.display());
                  }
                }
                TtsCommand::PlayConfirmation(confirmationFile, text, commandsToExecute) => {
                  println!(
                    "TTS: Received PlayConfirmation for: '{}', {} commands",
                    text,
                    commandsToExecute.len()
                  );
                  let fileName = confirmationFile
                    .strip_prefix("src-tauri/assets/")
                    .unwrap_or(&confirmationFile);
                  let resolvedPath = std::env::current_dir()
                    .unwrap()
                    .join("assets")
                    .join(fileName);
                  println!("TTS: Resolved conf path: {}", resolvedPath.display());
                  if !resolvedPath.exists() {
                    println!("TTS: Conf File does not exist: {}", resolvedPath.display());
                  } else {
                    println!("TTS: Conf File exists, playing: {}", resolvedPath.display());
                    let service = ttsServiceCloneForTask.lock().await;
                    service.playFile(&resolvedPath.to_string_lossy()).await;
                    println!("TTS: Finished playing confirmation file");
                  }
                  sleep(Duration::from_secs(2)).await;
                  println!(
                    "TTS: After sleep, executing {} commands",
                    commandsToExecute.len()
                  );
                  for commandPart in commandsToExecute {
                    println!("TTS: Calling executeCommand with '{}'", commandPart);
                    let serviceLock = commandServiceForTask.lock().unwrap();
                    let executionResult = serviceLock.executeCommand(&commandPart);
                    drop(serviceLock);
                    println!("TTS: executeCommand returned: {:?}", executionResult);
                    if let Some(result) = executionResult {
                      if result.contains("Error") {
                        println!("TTS: Command execution failed: {}", result);
                      }
                    }
                  }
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
                    let _ = ttsTxClone.send(TtsCommand::PlayFile(
                      "src-tauri/assets/understood.wav".to_string(),
                    ));
                    let _ = appHandleClone.emit("VoskStateChanged", Payload { isListening: false });
                    if let Some(stopper) = stopTxArc.lock().unwrap().take() {
                      let _ = stopper.send(());
                    }
                    return;
                  }

                  if textLower.contains("switch to chat") {
                    println!("Switch to chat command recognized");
                    // Handle-switch-to-chat logic to be implemented
                    // For now, just log and continue listening
                  }

                  let commandsLock = commandServiceClone.lock().unwrap();
                  let availableCommands = commandsLock.getCommands().clone();
                  let commandsToExecute =
                    parseCommandPhrases(&recognizedText, &availableCommands, &commandServiceClone);
                  drop(commandsLock);

                  if !commandsToExecute.is_empty() {
                    println!("Found {} matching commands", commandsToExecute.len());
                    let randomIndex = thread_rng().gen_range(0..COMMAND_CONFIRMATION_PHRASES.len());
                    let confirmationFile = COMMAND_CONFIRMATION_PHRASES[randomIndex].to_string();
                    let _ = ttsTxClone.send(TtsCommand::PlayConfirmation(
                      confirmationFile,
                      recognizedText.clone(),
                      commandsToExecute,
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

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let language = match settings.selectedVoiceLanguage.as_str() {
      "English" => Language::English,
      "Russian" => Language::Russian,
      _ => Language::English,
    };
    let _ = self.setLanguage(language);
  }
}

#[allow(non_snake_case)]
fn parseCommandPhrases(
  text: &str,
  availableCommands: &[crate::models::command::Command],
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
