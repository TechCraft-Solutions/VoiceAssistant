/* sys lib */
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use libpulse_binding::{sample, stream::Direction};
use libpulse_simple_binding::Simple;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use std::thread;
use tokio::sync::mpsc;

#[allow(non_snake_case)]
pub struct AudioLoopbackCapture {
  streams: Vec<cpal::Stream>,
  listening: Option<Arc<AtomicBool>>,
}

#[allow(non_snake_case)]
impl AudioLoopbackCapture {
  #[allow(non_snake_case)]
  pub fn new() -> Result<Self, String> {
    Ok(Self {
      streams: Vec::new(),
      listening: None,
    })
  }

  #[allow(non_snake_case)]
  pub fn setListeningFlag(&mut self, listening: Arc<AtomicBool>) {
    self.listening = Some(listening);
  }

  #[allow(non_snake_case)]
  pub fn startCapture(
    &mut self,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    let host = cpal::default_host();
    self.startCaptureWithHost(&host, appAudioTx)
  }

  #[allow(non_snake_case)]
  pub fn startCaptureWithHost(
    &mut self,
    host: &cpal::Host,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    match self.startCaptureWithPulseAudio(appAudioTx.clone()) {
      Ok(_) => {
        println!("Successfully started capture using PulseAudio direct approach");
        return Ok(());
      }
      Err(e) => {
        println!(
          "PulseAudio direct approach failed: {}, trying PULSE_SOURCE fallback",
          e
        );
      }
    }

    match self.startCaptureWithPulseSource(host, appAudioTx.clone()) {
      Ok(_) => {
        println!("Successfully started capture using PULSE_SOURCE approach");
        return Ok(());
      }
      Err(e) => {
        println!(
          "PULSE_SOURCE approach failed: {}, trying other fallback methods",
          e
        );
      }
    }

    let devices: Vec<cpal::Device> = host
      .devices()
      .map_err(|e| format!("Error accessing devices: {}", e))?
      .collect();

    println!("Available audio devices:");
    for device in &devices {
      if let Ok(desc) = device.description() {
        println!(
          "  - {} (input: {})",
          desc.name(),
          device.supported_input_configs().is_ok()
        );
      }
    }

    let loopbackDevice = devices
      .into_iter()
      .filter(|device| {
        if let Ok(deviceName) = device.description() {
          let name = deviceName.name();
          let nameLower = name.to_lowercase();
          let isInput = device.supported_input_configs().is_ok() || nameLower.contains("monitor");
          let isMonitor = nameLower.contains("monitor")
            || nameLower.contains("virtual")
            || nameLower.contains("cable")
            || nameLower.contains("loopback")
            || name.contains(".monitor");

          isInput && isMonitor
        } else {
          false
        }
      })
      .next();

    if let Some(loopbackDev) = loopbackDevice {
      println!(
        "Using loopback device: {:?}",
        loopbackDev.description().unwrap().name()
      );

      self.startCaptureWithCpalDevice(loopbackDev, appAudioTx)
    } else {
      println!("No loopback device found via CPAL, trying PulseAudio directly");

      self.startCaptureWithPulseAudio(appAudioTx)
    }
  }

  #[allow(non_snake_case)]
  fn startCaptureWithPulseSource(
    &mut self,
    host: &cpal::Host,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!("Attempting direct PULSE_SOURCE capture approach");

    let monitorSource = self.findPulseAudioMonitorSource()?;

    std::env::set_var("PULSE_SOURCE", &monitorSource);
    println!("Set PULSE_SOURCE to: {}", monitorSource);

    let device = host
      .default_input_device()
      .ok_or_else(|| "No default input device available after setting PULSE_SOURCE".to_string())?;

    let deviceName = device.description().unwrap().name().to_string();
    println!("Using device after PULSE_SOURCE: {}", deviceName);

    let mut supportedConfigs = device
      .supported_input_configs()
      .map_err(|e| format!("Error querying input configs: {}", e))?;

    let sampleRate = 16000;
    let config = supportedConfigs
      .find(|c| {
        c.channels() == 1
          && c.min_sample_rate() <= sampleRate.clone()
          && c.max_sample_rate() >= sampleRate.clone()
          && matches!(
            c.sample_format(),
            SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16
          )
      })
      .map(|c| c.with_sample_rate(sampleRate.clone()))
      .unwrap_or_else(|| device.default_input_config().expect("No default config"));

    println!("Selected PULSE_SOURCE config: {:?}", config);

    let channels = config.channels();

    let listening = self.listening.as_ref().unwrap().clone();
    let appAudioTx = appAudioTx;

    let stream = match config.sample_format() {
      SampleFormat::F32 => device
        .build_input_stream(
          &config.into(),
          move |data: &[f32], _: &cpal::InputCallbackInfo| {
            if listening.load(Ordering::SeqCst) {
              let mut monoSamples: Vec<i16> = Vec::with_capacity(data.len() / channels as usize);

              for chunk in data.chunks(channels as usize) {
                if let Some(&sample) = chunk.first() {
                  let i16_sample = (sample * 32767.0_f32).clamp(-32768.0_f32, 32767.0_f32) as i16;
                  monoSamples.push(i16_sample);
                }
              }

              if !monoSamples.is_empty() {
                if let Err(_) = appAudioTx.send(monoSamples) {}
              }
            }
          },
          |err| eprintln!("PULSE_SOURCE stream error: {}", err),
          None,
        )
        .map_err(|e| format!("Failed to build F32 input stream: {}", e))?,
      SampleFormat::I16 => device
        .build_input_stream(
          &config.into(),
          move |data: &[i16], _: &cpal::InputCallbackInfo| {
            if listening.load(Ordering::SeqCst) {
              let mut monoSamples: Vec<i16> = Vec::with_capacity(data.len() / channels as usize);

              for chunk in data.chunks(channels as usize) {
                if let Some(&sample) = chunk.first() {
                  monoSamples.push(sample);
                }
              }

              if !monoSamples.is_empty() {
                if let Err(_) = appAudioTx.send(monoSamples) {}
              }
            }
          },
          |err| eprintln!("PULSE_SOURCE stream error: {}", err),
          None,
        )
        .map_err(|e| format!("Failed to build I16 input stream: {}", e))?,
      SampleFormat::U16 => device
        .build_input_stream(
          &config.into(),
          move |data: &[u16], _: &cpal::InputCallbackInfo| {
            if listening.load(Ordering::SeqCst) {
              let mut monoSamples: Vec<i16> = Vec::with_capacity(data.len() / channels as usize);

              for chunk in data.chunks(channels as usize) {
                if let Some(&sample) = chunk.first() {
                  let i16_sample = (sample as i16).wrapping_sub(i16::MIN);
                  monoSamples.push(i16_sample);
                }
              }

              if !monoSamples.is_empty() {
                if let Err(_) = appAudioTx.send(monoSamples) {}
              }
            }
          },
          |err| eprintln!("PULSE_SOURCE stream error: {}", err),
          None,
        )
        .map_err(|e| format!("Failed to build U16 input stream: {}", e))?,
      _ => return Err("Unsupported sample format for PULSE_SOURCE".to_string()),
    };

    stream
      .play()
      .map_err(|e| format!("Failed to start PULSE_SOURCE stream: {}", e))?;

    self.streams.push(stream);
    println!("PULSE_SOURCE capture started successfully");

    Ok(())
  }

  #[allow(non_snake_case)]
  fn startCaptureWithPulseAudio(
    &mut self,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!("Attempting PulseAudio capture from monitor source");

    let monitorSource = self.findPulseAudioMonitorSource()?;

    println!("Using PulseAudio monitor source: {}", monitorSource);

    let spec = sample::Spec {
      format: sample::Format::S16le,
      channels: 1,
      rate: 16000,
    };

    let recorder = Simple::new(
      None,
      "Voice Assistant",
      Direction::Record,
      Some(&monitorSource),
      "App Audio Capture",
      &spec,
      None,
      None,
    )
    .map_err(|e| format!("Failed to create PulseAudio recorder: {:?}", e))?;

    let listening = self.listening.as_ref().unwrap().clone();
    let appAudioTx = appAudioTx;

    thread::spawn(move || {
      let mut buffer = [0u8; 2048];

      while listening.load(Ordering::SeqCst) {
        match recorder.read(&mut buffer) {
          Ok(_) => {
            let mut audioData = Vec::with_capacity(1024);
            for chunk in buffer.chunks_exact(2) {
              let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
              audioData.push(sample);
            }

            let hasNonZero = audioData.iter().any(|&x| x != 0);

            if hasNonZero {
              if let Err(_) = appAudioTx.send(audioData) {
                eprintln!("Failed to send audio data, receiver dropped");
                break;
              }
            }
          }
          Err(e) => {
            eprintln!("PulseAudio read error: {:?}", e);
            break;
          }
        }

        thread::sleep(std::time::Duration::from_millis(10));
      }

      println!(
        "PulseAudio capture thread stopped, final listening: {}",
        listening.load(Ordering::SeqCst)
      );
    });

    Ok(())
  }

  #[allow(non_snake_case)]
  fn startCaptureWithCpalDevice(
    &mut self,
    device: cpal::Device,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!(
      "Using CPAL device for application audio capture: {:?}",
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

    let listening = self.listening.as_ref().unwrap().clone();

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

              if let Err(_) = appAudioTx.send(audioData) {}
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

              if let Err(_) = appAudioTx.send(audioData) {}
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

              if let Err(_) = appAudioTx.send(audioData) {}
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

  fn findPulseAudioMonitorSource(&self) -> Result<String, String> {
    use std::process::Command;

    let defaultSinkOutput = Command::new("pactl")
      .args(&["info"])
      .output()
      .map_err(|e| format!("Failed to run pactl info: {}", e))?;

    let defaultSinkInfo = String::from_utf8_lossy(&defaultSinkOutput.stdout);
    let defaultSink = defaultSinkInfo
      .lines()
      .find(|line| line.contains("Default Sink:"))
      .and_then(|line| line.split(": ").nth(1))
      .unwrap_or("");

    let preferredMonitor = format!("{}.monitor", defaultSink);

    let output = Command::new("pactl")
      .args(&["list", "sources", "short"])
      .output()
      .map_err(|e| format!("Failed to run pactl: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    println!("Looking for preferred monitor: {}", preferredMonitor);
    for line in stdout.lines() {
      let parts: Vec<&str> = line.split('\t').collect();
      if parts.len() >= 2 {
        let sourceName = parts[1];
        println!("Available source: {}", sourceName);
        if sourceName == preferredMonitor {
          println!("Found preferred monitor: {}", sourceName);
          return Ok(sourceName.to_string());
        }
      }
    }

    println!("Preferred monitor not found, looking for any monitor");
    for line in stdout.lines() {
      let parts: Vec<&str> = line.split('\t').collect();
      if parts.len() >= 2 {
        let sourceName = parts[1];
        if sourceName.contains("monitor") {
          println!("Found monitor source: {}", sourceName);
          return Ok(sourceName.to_string());
        }
      }
    }

    Err("No PulseAudio monitor source found".to_string())
  }

  #[allow(non_snake_case)]
  pub fn stopListening(&self) {
    if let Some(ref listening) = self.listening {
      listening.store(false, Ordering::SeqCst);
    }
  }

  #[allow(non_snake_case)]
  pub fn isListening(&self) -> bool {
    self
      .listening
      .as_ref()
      .map(|l| l.load(Ordering::SeqCst))
      .unwrap_or(false)
  }
}
