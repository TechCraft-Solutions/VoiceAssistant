/* sys lib */
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};

use tauri::{path::BaseDirectory, AppHandle, Emitter, Manager};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::{Duration, Instant};
use vosk::{CompleteResult, DecodingState, Model, Recognizer};

/* helpers */
use crate::helpers::common::CommonHelper;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
  voice_config::{Language, STTType, VoiceConfig},
};

/* services */
use crate::services::{
  ai::AiService, command::CommandService, google_stt::GoogleSTTService, tts::TtsService,
};

static AI_CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone)]
pub enum VoiceState {
  Standby,
  WaitingCommand(tokio::time::Instant),
  Chat,
}

#[derive(Clone)]
enum STTService {
  Local(Arc<Model>),
  Gemini(GoogleSTTService),
}

#[allow(non_snake_case)]
#[allow(non_camel_case_types)]
pub struct VoiceService {
  config: VoiceConfig,
  state: VoiceState,
  listening: Arc<AtomicBool>,
  appHandle: Option<AppHandle>,
  ttsService: Option<Arc<TokioMutex<TtsService>>>,
  aiService: Option<Arc<TokioMutex<AiService>>>,
  commandService: Option<Arc<TokioMutex<CommandService>>>,
  sttService: Option<STTService>,
  previousSelectedLanguage: Option<Language>,
}

impl VoiceService {
  #[allow(non_snake_case)]
  pub fn new(config: VoiceConfig, commandService: Arc<TokioMutex<CommandService>>) -> Self {
    Self {
      config,
      state: VoiceState::Standby,
      listening: Arc::new(AtomicBool::new(false)),
      appHandle: None,
      ttsService: None,
      aiService: None,
      commandService: Some(commandService),
      sttService: None,
      previousSelectedLanguage: None,
    }
  }

  #[allow(non_snake_case)]
  pub fn setServices(
    &mut self,
    appHandle: AppHandle,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
  ) {
    self.appHandle = Some(appHandle);
    self.ttsService = Some(ttsService);
    self.aiService = Some(aiService);
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
    self.initializeSttService(settings);
  }

  #[allow(non_snake_case)]
  fn initializeSttService(&mut self, settings: &SettingsModel) {
    let prev = self.previousSelectedLanguage.take();
    let languageChanged = prev.map_or(false, |prev| prev != self.config.selectedLanguage);

    let needsReload = match (&self.sttService, &self.config.selectedSTT) {
      (Some(STTService::Gemini(_)), STTType::Gemini) => false,
      (Some(STTService::Local(_)), STTType::Local) => languageChanged,
      _ => true,
    };

    self.previousSelectedLanguage = Some(self.config.selectedLanguage.clone());

    if needsReload {
      self.sttService = match self.config.selectedSTT {
        STTType::Gemini => Some(STTService::Gemini(GoogleSTTService::new(
          settings.googleGeminiApiKey.clone(),
        ))),
        STTType::Local => {
          if let Some(model) = self.getVoskModel() {
            Some(STTService::Local(model))
          } else {
            None
          }
        }
      };
    }
  }

  #[allow(non_snake_case)]
  fn getVoskModel(&self) -> Option<Arc<Model>> {
    self
      .config
      .loadVoskModel(&self.config.selectedLanguage)
      .ok()
  }

  #[allow(non_snake_case)]
  pub async fn startRecognition(&mut self) -> Response {
    if self.listening.load(Ordering::SeqCst) {
      return Response::error("Already listening".to_string());
    }
    if self.appHandle.is_none()
      || self.ttsService.is_none()
      || self.aiService.is_none()
      || self.commandService.is_none()
      || self.sttService.is_none()
    {
      return Response::error("Services not initialized".to_string());
    }

    if let Some(STTService::Local(_)) = &self.sttService {
      if self.getVoskModel().is_none() {
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!("⚠️  Vosk model not found!");
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!("For better recognition accuracy, download a larger model:");
        eprintln!("");
        eprintln!("RECOMMENDED MODELS:");
        eprintln!("  • vosk-model-en-us-0.22 (1.8GB) - Best accuracy");
        eprintln!("  • vosk-model-en-us-0.22-lgraph (128MB) - Good balance");
        eprintln!("");
        eprintln!("Download from: https://alphacephei.com/vosk/models");
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
      }
    }

    AI_CANCEL_REQUESTED.store(false, Ordering::SeqCst);

    self.listening.store(true, Ordering::SeqCst);

    self
      .appHandle
      .as_ref()
      .unwrap()
      .emit("VoskStateChanged", serde_json::json!({"isListening": true}))
      .unwrap();

    let listening = self.listening.clone();
    let appHandle = self.appHandle.as_ref().unwrap().clone();
    let config = self.config.clone();
    let ttsService = self.ttsService.as_ref().unwrap().clone();
    let aiService = self.aiService.as_ref().unwrap().clone();
    let commandService = self.commandService.as_ref().unwrap().clone();
    let sttService = self.sttService.as_ref().unwrap().clone();

    std::thread::spawn(move || {
      let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
      rt.block_on(async {
        let _ = voiceRecognitionLoop(
          listening.clone(),
          appHandle.clone(),
          &config,
          ttsService.clone(),
          aiService.clone(),
          commandService.clone(),
          sttService,
        )
        .await;
      });
    });

    Response::success("Started listening".to_string(), serde_json::Value::Null)
  }

  #[allow(non_snake_case)]
  pub async fn stopRecognition(&mut self) -> Response {
    self.listening.store(false, Ordering::SeqCst);
    self.state = VoiceState::Standby;

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.stopSpeech();
    }

    self
      .appHandle
      .as_ref()
      .unwrap()
      .emit(
        "VoskStateChanged",
        serde_json::json!({"isListening": false}),
      )
      .unwrap();

    Response::success("Stopped listening".to_string(), serde_json::Value::Null)
  }
}

#[allow(non_snake_case)]
async fn voiceRecognitionLoop(
  listening: Arc<AtomicBool>,
  appHandle: AppHandle,
  config: &VoiceConfig,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  commandService: Arc<TokioMutex<CommandService>>,
  sttService: STTService,
) -> Result<(), Box<dyn std::error::Error>> {
  use cpal::SampleFormat;

  let mut state = VoiceState::Standby;
  let mut audioSamples: Vec<i16> = Vec::new();
  let mut lastCollect = Instant::now();

  let host = cpal::default_host();
  let device = host.default_input_device().ok_or("No input device found")?;
  let supportedConfig = device
    .supported_input_configs()
    .map_err(|e| format!("Error querying audio configs: {}", e))?
    .find(|c| {
      c.channels() == 1
        && c.min_sample_rate().0 <= 16000
        && c.max_sample_rate().0 >= 16000
        && matches!(
          c.sample_format(),
          SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
        )
    })
    .ok_or("No compatible audio config found (1 channel, 16kHz, I16/F32/U16)")?;

  let sampleFormat = supportedConfig.sample_format();
  let audioConfig = cpal::StreamConfig {
    channels: supportedConfig.channels(),
    sample_rate: cpal::SampleRate(16000),
    buffer_size: cpal::BufferSize::Default,
  };

  let (tx, mut rx) = tokio::sync::mpsc::channel::<Vec<i16>>(200);
  let isListening = listening.clone();

  let stream = if matches!(sampleFormat, SampleFormat::I16) {
    device.build_input_stream(
      &audioConfig,
      move |data: &[i16], _: &cpal::InputCallbackInfo| {
        if isListening.load(Ordering::SeqCst) {
          tx.try_send(data.to_vec()).ok();
        }
      },
      |err| eprintln!("Audio stream error: {:?}", err),
      None,
    )?
  } else if matches!(sampleFormat, SampleFormat::F32) {
    device.build_input_stream(
      &audioConfig,
      move |data: &[f32], _: &cpal::InputCallbackInfo| {
        if isListening.load(Ordering::SeqCst) {
          let dataI16: Vec<i16> = data.iter().map(|&s| (s * i16::MAX as f32) as i16).collect();
          tx.try_send(dataI16).ok();
        }
      },
      |err| eprintln!("Audio stream error: {:?}", err),
      None,
    )?
  } else if matches!(sampleFormat, SampleFormat::U16) {
    device.build_input_stream(
      &audioConfig,
      move |data: &[u16], _: &cpal::InputCallbackInfo| {
        if isListening.load(Ordering::SeqCst) {
          let dataI16: Vec<i16> = data
            .iter()
            .map(|&s| (s as i16).wrapping_sub(i16::MIN))
            .collect();
          tx.try_send(dataI16).ok();
        }
      },
      |err| eprintln!("Audio stream error: {:?}", err),
      None,
    )?
  } else {
    return Err(Box::new(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "Unsupported sample format",
    )));
  };

  stream.play()?;
  eprintln!("Using input device: {:?}", device.name());

  let localModel = if let STTService::Local(ctx) = &sttService {
    Some(ctx.clone())
  } else {
    None
  };

  let mut recognizer = if let Some(model) = &localModel {
    Some(Recognizer::new(&**model, 16000.0).expect("Failed to create recognizer"))
  } else {
    None
  };

  while listening.load(Ordering::SeqCst) {
    if let Ok(audioChunk) = rx.try_recv() {
      if let STTService::Local(_) = &sttService {
        if let Some(rec) = &mut recognizer {
          match rec.accept_waveform(&audioChunk) {
            Ok(DecodingState::Finalized) => {
              let finalResult = rec.final_result();
              let finalText = match finalResult {
                CompleteResult::Single(single) => single.text.trim().to_string(),
                CompleteResult::Multiple(results) => results
                  .alternatives
                  .first()
                  .map(|alt| alt.text.trim().to_string())
                  .unwrap_or_default(),
              };

              if !finalText.is_empty() {
                println!("{}", finalText);
                let textLower = finalText.to_lowercase();
                handleText(
                  &finalText,
                  &textLower,
                  config,
                  &mut state,
                  &appHandle,
                  &ttsService,
                  &aiService,
                  &commandService,
                  &listening,
                )
                .await?;
              }
            }
            Ok(DecodingState::Running) => {
              let partial = rec.partial_result().partial.trim();
              if !partial.is_empty() {
                std::io::Write::flush(&mut std::io::stdout()).ok();
              }
            }
            _ => {}
          }
        }
      } else if let STTService::Gemini(_) = &sttService {
        audioSamples.extend(audioChunk);

        if lastCollect.elapsed() > Duration::from_millis(400) && audioSamples.len() > 6400 {
          let languageStr = match config.selectedLanguage {
            Language::English => "English",
            Language::Russian => "Russian",
          };

          if let STTService::Gemini(gs) = &sttService {
            let samplesToSend = audioSamples.clone();
            audioSamples.clear();
            lastCollect = Instant::now();

            let text = gs
              .recognize_speech(&samplesToSend, languageStr)
              .await
              .unwrap_or_default();

            if !text.is_empty() {
              println!("Google STT: {}", text);
              let textLower = text.to_lowercase();
              handleText(
                &text,
                &textLower,
                config,
                &mut state,
                &appHandle,
                &ttsService,
                &aiService,
                &commandService,
                &listening,
              )
              .await?;
            }
          }
        }
      }
    }

    updateStateTimeout(&mut state, config, &appHandle)?;

    {
      let ttsService = ttsService.lock().await;
      ttsService.cleanupFinishedProcesses();
    }

    tokio::time::sleep(Duration::from_millis(30)).await;
  }

  stream.pause().ok();
  Ok(())
}

#[allow(non_snake_case)]
async fn handleText(
  result: &str,
  textLower: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  aiService: &Arc<TokioMutex<AiService>>,
  commandService: &Arc<TokioMutex<CommandService>>,
  listening: &Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
  match state {
    VoiceState::Standby => {
      if textLower.contains(&config.wakeWord.to_lowercase()) {
        *state = VoiceState::WaitingCommand(Instant::now());

        let audioFile = appHandle
          .path()
          .resolve("audio/ready_commands.wav", BaseDirectory::Resource)
          .unwrap()
          .to_string_lossy()
          .to_string();

        let mut tts = ttsService.lock().await;
        tts.speak(&audioFile, "file").await;
      }
    }
    VoiceState::WaitingCommand(_startTime) => {
      let commandsLk = commandService.lock().await;
      let commands: Vec<_> = (&*commandsLk.getCommands()).clone();
      drop(commandsLk);

      let mut matchedCommands = Vec::new();
      let mut programmaticCommands = Vec::new();

      for command in commands.into_iter() {
        for phrase in command.triggerPhrases.iter() {
          if phrase.language == config.selectedLanguage
            && textLower.contains(&phrase.phrase.to_lowercase())
          {
            if command.isProgrammatic {
              programmaticCommands.push(command.clone());
            } else {
              matchedCommands.push(command.clone());
            }
            break;
          }
        }
      }

      for cmd in programmaticCommands {
        match cmd.id.as_str() {
          "programmatic-stop-listening" => {
            *state = VoiceState::Standby;
            listening.store(false, Ordering::SeqCst);
            appHandle
              .emit(
                "VoskStateChanged",
                serde_json::json!({"isListening": false}),
              )
              .ok();

            let audioFile = match appHandle
              .path()
              .resolve("audio/stop_listening.wav", BaseDirectory::Resource)
            {
              Ok(path) => path.to_string_lossy().to_string(),
              Err(_) => "audio/stop_listening.wav".to_string(),
            };

            let mut tts = ttsService.lock().await;
            tts.speak(&audioFile, "file").await;
            return Ok(());
          }
          "programmatic-switch-chat" => {
            *state = VoiceState::Chat;

            let audioFile = match appHandle
              .path()
              .resolve("audio/switching_chat.wav", BaseDirectory::Resource)
            {
              Ok(path) => path.to_string_lossy().to_string(),
              Err(_) => "audio/switching_chat.wav".to_string(),
            };

            let mut tts = ttsService.lock().await;
            tts.speak(&audioFile, "file").await;
            return Ok(());
          }
          _ => {
            let commandSvc = commandService.lock().await;
            commandSvc.executeCommand(result);
          }
        }
      }

      if !matchedCommands.is_empty() {
        let commandSvc = commandService.lock().await;
        commandSvc.executeCommand(result);

        let audioFile = appHandle
          .path()
          .resolve("audio/command_executed.wav", BaseDirectory::Resource)
          .unwrap()
          .to_string_lossy()
          .to_string();

        let mut tts = ttsService.lock().await;
        tts.speak(&audioFile, "file").await;
      }
    }
    VoiceState::Chat => {
      let commandsLk = commandService.lock().await;
      let commands: Vec<_> = (&*commandsLk.getCommands()).clone();
      drop(commandsLk);

      let mut programmaticCommands = Vec::new();

      for command in commands.into_iter() {
        for phrase in command.triggerPhrases.iter() {
          if phrase.language == config.selectedLanguage
            && textLower.contains(&phrase.phrase.to_lowercase())
            && command.isProgrammatic
          {
            programmaticCommands.push(command.clone());
            break;
          }
        }
      }

      let mut handled = false;
      for cmd in programmaticCommands {
        match cmd.id.as_str() {
          "programmatic-exit-chat" => {
            *state = VoiceState::WaitingCommand(Instant::now());

            let audioFile = match appHandle
              .path()
              .resolve("audio/exit_chat.wav", BaseDirectory::Resource)
            {
              Ok(path) => path.to_string_lossy().to_string(),
              Err(_) => "audio/exit_chat.wav".to_string(),
            };

            let mut tts = ttsService.lock().await;
            tts.speak(&audioFile, "file").await;
            handled = true;
            break;
          }
          "programmatic-stop-speech" => {
            let tts = ttsService.lock().await;
            tts.stopSpeech();
            println!("Speech stopped successfully");
            handled = true;
            break;
          }
          "programmatic-stop-ai" => {
            AI_CANCEL_REQUESTED.store(true, Ordering::SeqCst);
            println!("AI generation stop requested");

            let audioFile = match appHandle
              .path()
              .resolve("audio/roger_that.wav", BaseDirectory::Resource)
            {
              Ok(path) => path.to_string_lossy().to_string(),
              Err(_) => "audio/roger_that.wav".to_string(),
            };

            let mut tts = ttsService.lock().await;
            tts.speak(&audioFile, "file").await;
            handled = true;
            break;
          }
          _ => {}
        }
      }

      if !handled {
        AI_CANCEL_REQUESTED.store(false, Ordering::SeqCst);

        let ai_service = aiService.clone();
        let tts_service = ttsService.clone();
        let user_query = result.to_string();

        tokio::spawn(async move {
          let mut ai_service_lock = ai_service.lock().await;
          let response = ai_service_lock.generateText(&user_query).await;
          drop(ai_service_lock);

          if !AI_CANCEL_REQUESTED.load(Ordering::SeqCst) {
            if let Response {
              status: Status::Success,
              data,
              ..
            } = response
            {
              if let Some(text) = data.as_str() {
                let cleaned_text = CommonHelper::cleanMarkdownForTts(text);
                let mut tts = tts_service.lock().await;
                let speak_result = tts.speak(&cleaned_text, "text").await;

                tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

                if let Response {
                  status: Status::Error,
                  message,
                  ..
                } = &speak_result
                {
                  eprintln!("TTS speak failed in chat mode: {}", message);
                }
              }
            }
          } else {
            println!("AI response cancelled, not speaking");
          }
        });
      }
    }
  }
  Ok(())
}

#[allow(non_snake_case)]
fn updateStateTimeout(
  state: &mut VoiceState,
  config: &VoiceConfig,
  appHandle: &AppHandle,
) -> Result<(), Box<dyn std::error::Error>> {
  if let VoiceState::WaitingCommand(start) = state {
    if start.elapsed() > Duration::from_secs(config.listeningTimeoutSeconds) {
      *state = VoiceState::Standby;
      appHandle.emit("CommandTimeout", serde_json::json!({})).ok();
    }
  }
  Ok(())
}
