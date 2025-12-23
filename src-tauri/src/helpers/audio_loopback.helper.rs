/* sys lib */
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tokio::sync::mpsc;

#[allow(non_snake_case)]
pub struct AudioLoopbackCapture {
  streams: Vec<cpal::Stream>,
  listening: Arc<AtomicBool>,
}

#[allow(non_snake_case)]
impl AudioLoopbackCapture {
  #[allow(non_snake_case)]
  pub fn new() -> Result<Self, String> {
    Ok(Self {
      streams: Vec::new(),
      listening: Arc::new(AtomicBool::new(false)),
    })
  }

  #[allow(non_snake_case)]
  pub fn startCapture(
    &mut self,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    let host = cpal::default_host();

    let devices = host
      .devices()
      .map_err(|e| format!("Error accessing devices: {}", e))?;

    let loopbackDevice = devices
      .filter(|device| {
        if let Ok(deviceName) = device.description() {
          let nameLower = deviceName.name().to_lowercase();
          device.supported_input_configs().is_ok()
            && (nameLower.contains("monitor")
              || nameLower.contains("virtual")
              || nameLower.contains("cable")
              || nameLower.contains("loopback"))
        } else {
          false
        }
      })
      .next();

    let device = if let Some(loopbackDev) = loopbackDevice {
      println!(
        "Using loopback device: {:?}",
        loopbackDev.description().unwrap().name()
      );
      loopbackDev
    } else {
      host
        .default_input_device()
        .ok_or("No input device found for loopback capture")?
    };

    println!(
      "Using device for capture: {:?}",
      device.description().unwrap().name()
    );

    let supportedConfigs: Vec<_> = device
      .supported_input_configs()
      .map_err(|e| format!("Error querying input configs: {}", e))?
      .collect();

    let (supportedConfig, actualSampleRate) = {
      let preferredRates = [16000, 44100, 48000];

      let mut result = None;
      for &rate in &preferredRates {
        if let Some(config) = supportedConfigs.iter().find(|c| {
          c.channels() == 1
            && c.min_sample_rate() <= rate
            && c.max_sample_rate() >= rate
            && matches!(
              c.sample_format(),
              SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16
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
              SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16
            )
        }) {
          result = Some((config.clone(), config.min_sample_rate()));
        }
      }

      if let Some((config, rate)) = result {
        (config, rate)
      } else {
        return Err("No compatible input config found".to_string());
      }
    };

    let config = StreamConfig {
      channels: supportedConfig.channels(),
      sample_rate: actualSampleRate,
      buffer_size: cpal::BufferSize::Default,
    };

    let listening = self.listening.clone();

    let stream = match supportedConfig.sample_format() {
      SampleFormat::F32 => device
        .build_input_stream(
          &config,
          move |data: &[f32], _: &cpal::InputCallbackInfo| {
            if listening.load(Ordering::SeqCst) {
              let audioData: Vec<i16> =
                data.iter().map(|&s| (s * i16::MAX as f32) as i16).collect();

              if audioData.iter().any(|&x| x != 0) {
                println!(
                  "Captured app audio sample: {:?}",
                  &audioData[0..std::cmp::min(5, audioData.len())]
                );
              }

              if let Err(_) = appAudioTx.send(audioData) {
                // Receiver dropped
              }
            }
          },
          |err| eprintln!("Loopback audio stream error: {:?}", err),
          None,
        )
        .map_err(|e| format!("Failed to build F32 input stream: {}", e))?,
      SampleFormat::I16 => device
        .build_input_stream(
          &config,
          move |data: &[i16], _: &cpal::InputCallbackInfo| {
            if listening.load(Ordering::SeqCst) {
              let audioData = data.to_vec();

              if audioData.iter().any(|&x| x != 0) {
                println!(
                  "Captured app audio sample: {:?}",
                  &audioData[0..std::cmp::min(5, audioData.len())]
                );
              }

              if let Err(_) = appAudioTx.send(audioData) {
                // Receiver dropped
              }
            }
          },
          |err| eprintln!("Loopback audio stream error: {:?}", err),
          None,
        )
        .map_err(|e| format!("Failed to build I16 input stream: {}", e))?,
      SampleFormat::U16 => device
        .build_input_stream(
          &config,
          move |data: &[u16], _: &cpal::InputCallbackInfo| {
            if listening.load(Ordering::SeqCst) {
              let audioData: Vec<i16> = data
                .iter()
                .map(|&s| (s as i16).wrapping_sub(i16::MIN))
                .collect();

              if audioData.iter().any(|&x| x != 0) {
                println!(
                  "Captured app audio sample: {:?}",
                  &audioData[0..std::cmp::min(5, audioData.len())]
                );
              }

              if let Err(_) = appAudioTx.send(audioData) {
                // Receiver dropped
              }
            }
          },
          |err| eprintln!("Loopback audio stream error: {:?}", err),
          None,
        )
        .map_err(|e| format!("Failed to build U16 input stream: {}", e))?,
      _ => return Err("Unsupported sample format".to_string()),
    };

    stream
      .play()
      .map_err(|e| format!("Failed to start loopback stream: {}", e))?;
    self.streams.push(stream);

    Ok(())
  }

  #[allow(non_snake_case)]
  pub fn startListening(&self) {
    self.listening.store(true, Ordering::SeqCst);
  }

  #[allow(non_snake_case)]
  pub fn stopListening(&self) {
    self.listening.store(false, Ordering::SeqCst);
  }

  #[allow(non_snake_case)]
  pub fn isListening(&self) -> bool {
    self.listening.load(Ordering::SeqCst)
  }
}
