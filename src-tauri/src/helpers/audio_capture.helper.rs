/* sys lib */
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tokio::sync::mpsc;

/* helpers */
use crate::helpers::{audio_loopback::AudioLoopbackCapture, debug_logger::Logger};

#[derive(Debug, Clone)]
pub enum AudioCaptureMode {
  MicrophoneOnly,
  ApplicationOnly,
  MicrophoneAndApplication,
}

#[derive(Debug)]
#[allow(non_snake_case)]
pub struct AudioCaptureResult {
  pub microphoneData: Option<Vec<i16>>,
  pub applicationData: Option<Vec<i16>>,
}

#[allow(non_snake_case)]
pub struct AudioCaptureHelper {
  microphoneStream: Option<cpal::Stream>,
  applicationCapture: Option<crate::helpers::audio_loopback::AudioLoopbackCapture>,
  listening: Arc<AtomicBool>,
  logger: Logger,
  // appWhitelist no longer needed - captures all system audio
}

#[allow(non_snake_case)]
impl AudioCaptureHelper {
  pub fn new(logger: Logger) -> Self {
    Self {
      microphoneStream: None,
      applicationCapture: None,
      listening: Arc::new(AtomicBool::new(false)),
      logger,
      // appWhitelist no longer needed
    }
  }

  pub async fn startCapture(
    &mut self,
    mode: AudioCaptureMode,
    audioTx: mpsc::UnboundedSender<AudioCaptureResult>,
    targetDevice: Option<String>,
  ) -> Result<(), String> {
    self.logger.debug(&format!(
      "Starting audio capture with mode: {:?}, target device: {:?}",
      mode, targetDevice
    ));

    self.listening.store(true, Ordering::SeqCst);

    if cfg!(target_os = "linux") {
      std::env::set_var("ALSA_CONFIG_PATH", "/usr/share/alsa/alsa.conf");
      std::env::set_var("ALSA_DEFAULT_PCM", "pulse");
      std::env::set_var("ALSA_DEFAULT_CTL", "pulse");
    }

    let host = cpal::default_host();
    let availableHosts = cpal::available_hosts();
    self
      .logger
      .debug(&format!("Available CPAL hosts: {:?}", availableHosts));
    self.logger.debug(&format!("Using host: {:?}", host.id()));

    if matches!(
      mode,
      AudioCaptureMode::MicrophoneOnly | AudioCaptureMode::MicrophoneAndApplication
    ) {
      self
        .startMicrophoneCapture(&host, &audioTx, targetDevice)
        .await?;
    }

    if matches!(
      mode,
      AudioCaptureMode::ApplicationOnly | AudioCaptureMode::MicrophoneAndApplication
    ) {
      self.startApplicationCapture(&host, &audioTx, None).await?;
    }

    self.logger.debug("Audio capture started successfully");

    Ok(())
  }

  pub fn stopCapture(&mut self) {
    self.logger.debug("Stopping audio capture");

    self.listening.store(false, Ordering::SeqCst);

    if let Some(stream) = &self.microphoneStream {
      let _ = stream.pause();
    }

    if let Some(capture) = &self.applicationCapture {
      capture.stopListening();
      capture.cleanupModules();
    }

    self.microphoneStream = None;
    self.applicationCapture = None;

    self.logger.debug("Audio capture stopped");
  }

  pub fn isCapturing(&self) -> bool {
    self.listening.load(Ordering::SeqCst)
  }

  async fn startMicrophoneCapture(
    &mut self,
    host: &cpal::Host,
    audioTx: &mpsc::UnboundedSender<AudioCaptureResult>,
    targetDevice_name: Option<String>,
  ) -> Result<(), String> {
    self.logger.debug("Starting microphone capture");

    let inputDevices = host
      .input_devices()
      .map_err(|e| format!("Error accessing input devices: {}", e))?
      .collect::<Vec<_>>();

    let mut listDevice: String = "".to_string();

    listDevice += &format!("Found {} input devices: ", inputDevices.len());

    for (i, device) in inputDevices.iter().enumerate() {
      if let Ok(name) = device.description() {
        listDevice += &format!("{}) {} ", i, name.name());
      }
    }

    self.logger.debug(&format!("{}", listDevice));

    let device = if let Some(name) = targetDevice_name {
      let mut found = None;
      for d in inputDevices {
        if let Ok(desc) = d.description() {
          if desc.name().contains(&name) {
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

    let deviceName = device
      .description()
      .map(|d| d.name().to_string())
      .unwrap_or_else(|_| "Unknown Device".to_string());

    self
      .logger
      .debug(&format!("Using microphone device: {}", deviceName));

    let supportedConfigs: Vec<_> = device
      .supported_input_configs()
      .map_err(|e| format!("Error querying audio configs: {}", e))?
      .collect();

    let (supportedConfig, actualSampleRate) = {
      let preferredRates = [16000, 44100, 48000, 8000, 22050, 32000];

      let mut result = None;
      for &rate in &preferredRates {
        if let Some(config) = supportedConfigs.iter().find(|c| {
          c.channels() == 1
            && c.min_sample_rate() <= rate
            && c.max_sample_rate() >= rate
            && matches!(
              c.sample_format(),
              SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
            )
        }) {
          result = Some((config.clone(), rate));
          break;
        }
      }

      if result.is_none() {
        if let Some(config) = supportedConfigs.iter().find(|c| {
          c.channels() == 1
            && matches!(
              c.sample_format(),
              SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
            )
        }) {
          result = Some((config.clone(), config.min_sample_rate()));
        }
      }

      result.ok_or("No compatible audio configuration found")?
    };

    self.logger.debug(&format!(
      "Selected audio config: {}Hz, {} channels, {:?}",
      actualSampleRate,
      supportedConfig.channels(),
      supportedConfig.sample_format()
    ));

    let audioConfig = StreamConfig {
      channels: supportedConfig.channels(),
      sample_rate: actualSampleRate,
      buffer_size: cpal::BufferSize::Default,
    };

    let (micTx, mut micRx) = mpsc::unbounded_channel::<Vec<i16>>();
    let listening = self.listening.clone();
    let audioTx = audioTx.clone();

    tokio::spawn(async move {
      while listening.load(Ordering::SeqCst) {
        if let Ok(audioChunk) = micRx.try_recv() {
          let result = AudioCaptureResult {
            microphoneData: Some(audioChunk),
            applicationData: None,
          };

          if let Err(_) = audioTx.send(result) {
            break;
          }
        }
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
      }
    });

    let stream = match supportedConfig.sample_format() {
      SampleFormat::I16 => {
        let micTxClone = micTx.clone();
        let listening = self.listening.clone();

        device
          .build_input_stream(
            &audioConfig,
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
              if listening.load(Ordering::SeqCst) {
                let audioData = data.to_vec();

                if audioData.iter().any(|&x| (x as i32).abs() > 10) {
                  if let Err(_) = micTxClone.send(audioData) {}
                }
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
        let micTxClone = micTx.clone();
        let listening = self.listening.clone();

        device
          .build_input_stream(
            &audioConfig,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
              if listening.load(Ordering::SeqCst) {
                let audioData: Vec<i16> = data
                  .iter()
                  .map(|&s| (s * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16)
                  .collect();

                if audioData.iter().any(|&x| (x as i32).abs() > 10) {
                  if let Err(_) = micTxClone.send(audioData) {}
                }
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
        let micTxClone = micTx.clone();
        let listening = self.listening.clone();

        device
          .build_input_stream(
            &audioConfig,
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
              if listening.load(Ordering::SeqCst) {
                let audioData: Vec<i16> = data.iter().map(|&s| (s as i32 - 32768) as i16).collect();

                if audioData.iter().any(|&x| (x as i32).abs() > 10) {
                  if let Err(_) = micTxClone.send(audioData) {}
                }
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

    self.microphoneStream = Some(stream);
    self.logger.debug("Microphone capture started successfully");

    Ok(())
  }

  async fn startApplicationCapture(
    &mut self,
    host: &cpal::Host,
    audioTx: &mpsc::UnboundedSender<AudioCaptureResult>,
    _appWhitelist: Option<Vec<String>>, // Now ignored - captures all system audio
  ) -> Result<(), String> {
    println!("🎵 AudioCaptureHelper.startApplicationCapture: Capturing all system audio");
    self.logger.debug("Starting system-wide audio capture");

    let (appTx, mut appRx) = mpsc::unbounded_channel::<Vec<i16>>();
    let listening = self.listening.clone();
    let audioTx = audioTx.clone();

    tokio::spawn(async move {
      while listening.load(Ordering::SeqCst) {
        if let Ok(audioChunk) = appRx.try_recv() {
          let result = AudioCaptureResult {
            microphoneData: None,
            applicationData: Some(audioChunk),
          };

          if let Err(_) = audioTx.send(result) {
            break;
          }
        }
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
      }
    });

    let mut loopbackCapture = AudioLoopbackCapture::new()?;
    loopbackCapture.setListeningFlag(self.listening.clone());
    // No longer setting app whitelist - captures all system audio
    loopbackCapture.startCaptureWithHost(host, appTx)?;

    self.applicationCapture = Some(loopbackCapture);
    self
      .logger
      .debug("System-wide audio capture started successfully");

    Ok(())
  }
}
