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
use vosk::{CompleteResult, DecodingState, Model, PartialResult, Recognizer};

const CONFIRMATION_PHRASES: &[&str] = &[
  "yes sir",
  "I'm doing it",
  "affirmative",
  "roger that",
  "understood",
];

/* models */
use crate::models::response::Response;

/* services */
use crate::services::command_executor::CommandExecutor;

#[derive(Clone, Serialize)]
#[allow(non_snake_case)]
struct Payload {
  #[serde(rename = "isListening")]
  isListening: bool,
}

#[allow(non_snake_case)]
pub struct VoiceRecognizer {
  #[allow(dead_code)]
  model: Arc<Model>,
  recognizer: Arc<Mutex<Recognizer>>,
  audioInputDevice: cpal::Device,
  audioConfig: cpal::SupportedStreamConfig,
  stopTx: Arc<Mutex<Option<mpsc::Sender<()>>>>,
  commandExecutor: Arc<Mutex<CommandExecutor>>,
  appHandle: AppHandle,
}

impl VoiceRecognizer {
  #[allow(non_snake_case)]
  pub fn new(
    modelPath: &str,
    commandExecutor: Arc<Mutex<CommandExecutor>>,
    appHandle: AppHandle,
  ) -> Result<Self, String> {
    let model = Model::new(modelPath)
      .ok_or_else(|| format!("Failed to load Vosk model from: {}", modelPath))?;
    let modelArc = Arc::new(model);

    let recognizer = Recognizer::new(&modelArc, 16000.0)
      .ok_or_else(|| format!("Failed to create Vosk recognizer with model: {}", modelPath))?;
    let recognizerArc = Arc::new(Mutex::new(recognizer));

    let host = cpal::default_host();
    let audioInputDevice = host
      .default_input_device()
      .ok_or_else(|| "No default input device found".to_string())?;

    let audioConfig = audioInputDevice
      .supported_input_configs()
      .map_err(|e| format!("Error querying audio configs: {}", e))?
      .find(|cfg| {
        cfg.channels() == 1
          && cfg.sample_format() == SampleFormat::F32
          && cfg.min_sample_rate().0 <= 16000
          && cfg.max_sample_rate().0 >= 16000
      })
      .ok_or_else(|| "No compatible audio config found (1 channel, f32, 16kHz)".to_string())?
      .with_sample_rate(cpal::SampleRate(16000));

    Ok(VoiceRecognizer {
      model: modelArc,
      recognizer: recognizerArc,
      audioInputDevice,
      audioConfig,
      commandExecutor,
      appHandle,
      stopTx: Arc::new(Mutex::new(None)),
    })
  }

  #[allow(non_snake_case)]
  pub fn startRecognition(&mut self) -> Result<Response, String> {
    if self.stopTx.lock().unwrap().is_some() {
      return Ok(Response::info(
        "Voice recognition already active.".to_string(),
        Value::Null,
      ));
    }

    let recognizerClone = self.recognizer.clone();
    let commandExecutorClone = self.commandExecutor.clone();
    let config = self.audioConfig.clone();
    let audioInputDevice = self.audioInputDevice.clone();
    let stopTxArc = self.stopTx.clone();
    let appHandleClone = self.appHandle.clone();

    let (stopTx, stopRx) = mpsc::channel();

    thread::spawn(move || {
      let mut lastRecognizedText = String::new();
      let errFn = |err| eprintln!("an error occurred on stream: {}", err);

      let stream = audioInputDevice
        .build_input_stream(
          &config.into(),
          move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let mut recognizer = recognizerClone.lock().unwrap();
            let i16Data: Vec<i16> = data.iter().map(|&s| (s * 32767.0) as i16).collect();

            let state = recognizer.accept_waveform(&i16Data).unwrap();

            let text = if state == DecodingState::Running {
              let partial: PartialResult = recognizer.partial_result().into();
              partial.partial.to_string()
            } else if state == DecodingState::Finalized {
              let result: CompleteResult = recognizer.result().into();
              result
                .single()
                .map_or("".to_string(), |s| s.text.to_string())
            } else {
              "".to_string()
            };

            if !text.is_empty() && text != lastRecognizedText && state == DecodingState::Finalized {
              println!("Recognized text: '{}'", text);
              if text.to_lowercase().contains("stop listen") {
                println!("Recognized stop command");
                let _ = appHandleClone.emit("VoskStateChanged", Payload { isListening: false });
                if let Some(stopTx) = stopTxArc.lock().unwrap().take() {
                  let _ = stopTx.send(());
                }
              } else {
                let executor = commandExecutorClone.lock().unwrap();
                if let Some(command) = executor.executeCommand(&text) {
                  println!("Executed command: {}", command);
                  let randomIndex = thread_rng().gen_range(0..CONFIRMATION_PHRASES.len());
                  let randomPhrase = CONFIRMATION_PHRASES[randomIndex];
                  let _ = appHandleClone.emit("TtsConfirm", randomPhrase);
                }
                lastRecognizedText = text.to_string();
              }
            } else if text.is_empty() && state == DecodingState::Finalized {
              lastRecognizedText = "".to_string();
            }
          },
          errFn,
          None,
        )
        .expect("Failed to build audio stream");

      stream.play().expect("Failed to play audio stream");
      stopRx.recv().unwrap();
      stream.pause().expect("Failed to pause audio stream");
      println!("Audio stream stopped.");
    });

    *self.stopTx.lock().unwrap() = Some(stopTx);
    self
      .appHandle
      .emit("VoskStateChanged", Payload { isListening: true })
      .unwrap();

    Ok(Response::success(
      "Voice recognition started.".to_string(),
      Value::Null,
    ))
  }

  #[allow(non_snake_case)]
  pub fn stopRecognition(&mut self) -> Result<Response, String> {
    if let Some(stopTx) = self.stopTx.lock().unwrap().take() {
      stopTx
        .send(())
        .map_err(|e| format!("Failed to send stop signal: {}", e))?;
      self
        .appHandle
        .emit("VoskStateChanged", Payload { isListening: false })
        .unwrap();
      Ok(Response::success(
        "Voice recognition stopped.".to_string(),
        Value::Null,
      ))
    } else {
      Ok(Response::info(
        "Voice recognition not active.".to_string(),
        Value::Null,
      ))
    }
  }
}
