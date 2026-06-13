use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tokio::sync::mpsc;

use crate::constants::SAMPLE_RATE;
use crate::helpers::{audio_loopback::AudioLoopbackCapture, audio_utils, debug_logger::Logger};

#[derive(Debug, Clone)]
pub enum AudioCaptureMode {
  MicrophoneOnly,
  ApplicationOnly,
  MicrophoneAndApplication,
}

#[derive(Debug)]
pub struct AudioCaptureResult {
  pub microphone_data: Option<Vec<i16>>,
  pub application_data: Option<Vec<i16>>,
}

pub struct AudioCaptureHelper {
  microphone_stream: Option<cpal::Stream>,
  application_capture: Option<crate::helpers::audio_loopback::AudioLoopbackCapture>,
  listening: Arc<AtomicBool>,
  logger: Logger,
}

impl AudioCaptureHelper {
  pub fn new(logger: Logger) -> Self {
    Self {
      microphone_stream: None,
      application_capture: None,
      listening: Arc::new(AtomicBool::new(false)),
      logger,
    }
  }

  pub async fn start_capture(
    &mut self,
    mode: AudioCaptureMode,
    audio_tx: mpsc::UnboundedSender<AudioCaptureResult>,
    target_device: Option<String>,
  ) -> Result<(), String> {
    self.logger.debug(&format!(
      "Starting audio capture with mode: {:?}, target device: {:?}",
      mode, target_device
    ));

    self.listening.store(true, Ordering::SeqCst);

    if cfg!(target_os = "linux") {
      std::env::set_var("ALSA_CONFIG_PATH", "/usr/share/alsa/alsa.conf");
      std::env::set_var("ALSA_DEFAULT_PCM", "pulse");
      std::env::set_var("ALSA_DEFAULT_CTL", "pulse");
    }

    let host = cpal::default_host();
    let available_hosts = cpal::available_hosts();
    self
      .logger
      .debug(&format!("Available CPAL hosts: {:?}", available_hosts));
    self.logger.debug(&format!("Using host: {:?}", host.id()));

    if matches!(
      mode,
      AudioCaptureMode::MicrophoneOnly | AudioCaptureMode::MicrophoneAndApplication
    ) {
      self
        .start_microphone_capture(&host, &audio_tx, target_device)
        .await?;
    }

    if matches!(
      mode,
      AudioCaptureMode::ApplicationOnly | AudioCaptureMode::MicrophoneAndApplication
    ) {
      self
        .start_application_capture(&host, &audio_tx, None)
        .await?;
    }

    self.logger.debug("Audio capture started successfully");

    Ok(())
  }

  pub fn stop_capture(&mut self) {
    self.logger.debug("Stopping audio capture");

    self.listening.store(false, Ordering::SeqCst);

    if let Some(stream) = &self.microphone_stream {
      let _ = stream.pause();
    }

    if let Some(capture) = &self.application_capture {
      capture.stop_listening();
      capture.cleanup_modules();
    }

    self.microphone_stream = None;
    self.application_capture = None;

    self.logger.debug("Audio capture stopped");
  }

  pub fn is_capturing(&self) -> bool {
    self.listening.load(Ordering::SeqCst)
  }

  async fn start_microphone_capture(
    &mut self,
    host: &cpal::Host,
    audio_tx: &mpsc::UnboundedSender<AudioCaptureResult>,
    target_device_name: Option<String>,
  ) -> Result<(), String> {
    self.logger.debug("Starting microphone capture");

    let mut input_devices = Vec::new();
    for host_id in cpal::available_hosts() {
      if let Ok(host) = cpal::host_from_id(host_id) {
        if let Ok(devices) = host.input_devices() {
          for device in devices {
            input_devices.push(device);
          }
        }
      }
    }

    let mut list_device: String = "".to_string();
    list_device += &format!("Found {} input devices: ", input_devices.len());

    for (i, device) in input_devices.iter().enumerate() {
      if let Ok(name) = device.description().map(|d| d.name().to_string()) {
        list_device += &format!("{}) {} ", i, name);
      }
    }

    self.logger.debug(&list_device.to_string());

    let device = if let Some(name) = target_device_name {
      let mut found = None;
      for d in input_devices {
        if let Ok(d_name) = d.description().map(|d| d.name().to_string()) {
          if d_name.contains(&name) {
            found = Some(d);
            break;
          }
        }
      }
      found.ok_or_else(|| format!("Device containing '{}' not found", name))?
    } else {
      host
        .default_input_device()
        .ok_or("No default input device found")?
    };

    let device_name = device
      .description()
      .map(|d| d.name().to_string())
      .unwrap_or_else(|_| "Unknown Device".to_string());

    self
      .logger
      .debug(&format!("Using microphone device: {}", device_name));

    let _supported_configs: Vec<_> = device
      .supported_input_configs()
      .map_err(|e| format!("Error querying audio configs: {}", e))?
      .collect();

    let (supported_config, actual_sample_rate) = {
      const PREFERRED_SAMPLE_RATES: [u32; 6] = [SAMPLE_RATE, 44100, 48000, 8000, 22050, 32000];

      let audio_config = audio_utils::select_preferred_audio_config(
        device
          .supported_input_configs()
          .map_err(|e| format!("Error querying audio configs: {}", e))?,
        &PREFERRED_SAMPLE_RATES,
        |c| {
          c.channels() == 1
            && matches!(
              c.sample_format(),
              SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
            )
        },
        &self.logger,
      )
      .ok_or("No compatible audio configuration found")?;

      (audio_config.config, audio_config.sample_rate)
    };

    self.logger.debug(&format!(
      "Selected audio config: {}Hz, {} channels, {:?}",
      actual_sample_rate,
      supported_config.channels(),
      supported_config.sample_format()
    ));

    let audio_config = StreamConfig {
      channels: supported_config.channels(),
      sample_rate: actual_sample_rate,
      buffer_size: cpal::BufferSize::Default,
    };

    let (mic_tx, mut mic_rx) = mpsc::unbounded_channel::<Vec<i16>>();
    let listening = self.listening.clone();
    let audio_tx = audio_tx.clone();

    tokio::spawn(async move {
      while listening.load(Ordering::SeqCst) {
        if let Ok(audio_chunk) = mic_rx.try_recv() {
          let result = AudioCaptureResult {
            microphone_data: Some(audio_chunk),
            application_data: None,
          };

          if audio_tx.send(result).is_err() {
            break;
          }
        }
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
      }
    });

    let stream = match supported_config.sample_format() {
      SampleFormat::I16 => {
        let mic_tx_clone = mic_tx.clone();
        let listening = self.listening.clone();

        device
          .build_input_stream(
            &audio_config,
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
              if listening.load(Ordering::SeqCst) {
                let audio_data = data.to_vec();
                mic_tx_clone.send(audio_data).ok();
              }
            },
            {
              let logger = self.logger.clone();
              move |err| {
                logger.error(&format!("Microphone stream error: {:?}", err));
              }
            },
            None,
          )
          .map_err(|e| format!("Failed to build I16 microphone stream: {}", e))?
      }
      SampleFormat::F32 => {
        let mic_tx_clone = mic_tx.clone();
        let listening = self.listening.clone();

        device
          .build_input_stream(
            &audio_config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
              if listening.load(Ordering::SeqCst) {
                let audio_data: Vec<i16> = data
                  .iter()
                  .map(|&s| (s * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16)
                  .collect();
                mic_tx_clone.send(audio_data).ok();
              }
            },
            {
              let logger = self.logger.clone();
              move |err| {
                logger.error(&format!("Microphone stream error: {:?}", err));
              }
            },
            None,
          )
          .map_err(|e| format!("Failed to build F32 microphone stream: {}", e))?
      }
      SampleFormat::U16 => {
        let mic_tx_clone = mic_tx.clone();
        let listening = self.listening.clone();

        device
          .build_input_stream(
            &audio_config,
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
              if listening.load(Ordering::SeqCst) {
                let audio_data: Vec<i16> =
                  data.iter().map(|&s| (s as i32 - 32768) as i16).collect();
                mic_tx_clone.send(audio_data).ok();
              }
            },
            {
              let logger = self.logger.clone();
              move |err| {
                logger.error(&format!("Microphone stream error: {:?}", err));
              }
            },
            None,
          )
          .map_err(|e| format!("Failed to build U16 microphone stream: {}", e))?
      }
      _ => return Err("Unsupported sample format for microphone".to_string()),
    };

    stream
      .play()
      .map_err(|e| format!("Failed to start microphone stream: {}", e))?;

    self.microphone_stream = Some(stream);
    self.logger.debug("Microphone capture started successfully");

    Ok(())
  }

  async fn start_application_capture(
    &mut self,
    host: &cpal::Host,
    audio_tx: &mpsc::UnboundedSender<AudioCaptureResult>,
    _app_whitelist: Option<Vec<String>>,
  ) -> Result<(), String> {
    self
      .logger
      .debug("AudioCaptureHelper: Capturing all system audio");
    self.logger.debug("Starting system-wide audio capture");

    let (app_tx, mut app_rx) = mpsc::unbounded_channel::<Vec<i16>>();
    let listening = self.listening.clone();
    let audio_tx = audio_tx.clone();

    tokio::spawn(async move {
      while listening.load(Ordering::SeqCst) {
        if let Ok(audio_chunk) = app_rx.try_recv() {
          let result = AudioCaptureResult {
            microphone_data: None,
            application_data: Some(audio_chunk),
          };

          if audio_tx.send(result).is_err() {
            break;
          }
        }
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
      }
    });

    let mut loopback_capture = AudioLoopbackCapture::new(self.logger.clone())?;
    loopback_capture.set_listening_flag(self.listening.clone());
    loopback_capture.start_capture_with_host(host, app_tx)?;

    self.application_capture = Some(loopback_capture);
    self
      .logger
      .debug("System-wide audio capture started successfully");

    Ok(())
  }
}
