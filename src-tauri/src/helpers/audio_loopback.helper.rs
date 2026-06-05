/* sys lib */
use cpal::traits::StreamTrait;
use cpal::SampleFormat;
use libpulse_binding::sample::{Format, Spec};
use libpulse_binding::stream::Direction;
use libpulse_simple_binding::Simple;
use std::process::Command;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep as async_sleep;

#[cfg(target_os = "windows")]
use windows::{
  core::*,
  Win32::{Media::Audio::*, System::Com::*},
};

pub struct AudioLoopbackCapture {
  streams: Vec<cpal::Stream>,
  listening: Option<Arc<AtomicBool>>,
}

impl AudioLoopbackCapture {
  pub fn new() -> Result<Self, String> {
    Ok(Self {
      streams: Vec::new(),
      listening: None,
    })
  }

  pub fn setListeningFlag(&mut self, listening: Arc<AtomicBool>) {
    self.listening = Some(listening);
  }

  pub fn startCaptureWithHost(
    &mut self,
    host: &cpal::Host,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!("🎯 Starting system-wide audio capture (all applications and system sounds)");

    #[cfg(target_os = "windows")]
    {
      self.startWindowsLoopback(host, appAudioTx)
    }

    #[cfg(target_os = "macos")]
    {
      self.startMacosLoopback(host, appAudioTx)
    }

    #[cfg(target_os = "linux")]
    {
      self.startLinuxLoopback(host, appAudioTx)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
      println!("⚠️ Application audio capture not implemented for this platform");
      Ok(())
    }
  }

  #[cfg(target_os = "windows")]
  fn startWindowsLoopback(
    &mut self,
    host: &cpal::Host,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!("Starting Windows WASAPI loopback capture");

    let inputDevices = host
      .inputDevices()
      .map_err(|e| format!("Error accessing input devices: {}", e))?
      .collect::<Vec<_>>();

    let mut loopbackDevice = None;
    for device in inputDevices {
      if let Ok(name) = device.name() {
        if name.contains("Loopback") || name.contains("Monitor") {
          loopbackDevice = Some(device);
          break;
        }
      }
    }

    let device = if let Some(dev) = loopbackDevice {
      dev
    } else {
      host
        .default_input_device()
        .ok_or("No default input device found")?
    };

    let deviceName = device
      .name()
      .unwrap_or_else(|_| "Unknown Device".to_string());

    println!("Using loopback device: {}", deviceName);

    let (supportedConfig, actualSampleRate) = {
      let preferredRates = [16000, 44100, 48000];

      let audio_config = audio_utils::select_preferred_audio_config(
        device
          .supported_input_configs()
          .map_err(|e| format!("Error querying audio configs: {}", e))?,
        &preferredRates,
        |c| {
          c.channels() == 1
            && matches!(
              c.sample_format(),
              SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
            )
        },
      )
      .ok_or("No compatible audio configuration found")?;

      (audio_config.config, audio_config.sample_rate)
    };

    println!(
      "Selected audio config: {}Hz, {} channels, {:?}",
      actualSampleRate,
      supportedConfig.channels(),
      supportedConfig.sample_format()
    );

    let audioConfig = StreamConfig {
      channels: supportedConfig.channels(),
      sampleRate: actualSampleRate,
      bufferSize: BufferSize::Default,
    };

    let listening = self
      .listening
      .as_ref()
      .ok_or("Listening flag not set")?
      .clone();
    let appAudioTx = appAudioTx.clone();

    let stream = match supportedConfig.sample_format() {
      SampleFormat::I16 => device.build_input_stream(
        &audioConfig,
        move |data: &[i16], _: &InputCallbackInfo| {
          if listening.load(Ordering::SeqCst) {
            let audioData = data.to_vec();
            if audioData.iter().any(|&x| x.abs() > 10) {
              let _ = appAudioTx.send(audioData);
            }
          }
        },
        |err| eprintln!("Stream error: {}", err),
        None,
      ),
      SampleFormat::F32 => device.build_input_stream(
        &audioConfig,
        move |data: &[f32], _: &InputCallbackInfo| {
          if listening.load(Ordering::SeqCst) {
            let audioData: Vec<i16> = data.iter().map(|&s| (s * i16::MAX as f32) as i16).collect();
            if audioData.iter().any(|&x| x.abs() > 10) {
              let _ = appAudioTx.send(audioData);
            }
          }
        },
        |err| eprintln!("Stream error: {}", err),
        None,
      ),
      SampleFormat::U16 => device.build_input_stream(
        &audioConfig,
        move |data: &[u16], _: &InputCallbackInfo| {
          if listening.load(Ordering::SeqCst) {
            let audioData: Vec<i16> = data
              .iter()
              .map(|&s| (s as i16).saturating_sub(i16::MIN))
              .collect();
            if audioData.iter().any(|&x| x.abs() > 10) {
              let _ = appAudioTx.send(audioData);
            }
          }
        },
        |err| eprintln!("Stream error: {}", err),
        None,
      ),
      _ => return Err("Unsupported sample format".to_string()),
    }
    .map_err(|e| format!("Failed to build stream: {}", e))?;

    stream
      .play()
      .map_err(|e| format!("Failed to start loopback stream: {}", e))?;

    self.streams.push(stream);
    println!("✅ Windows loopback audio capture started");
    Ok(())
  }

  #[cfg(target_os = "macos")]
  fn startMacosLoopback(
    &mut self,
    _host: &cpal::Host,
    _appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!("macOS application audio capture not yet implemented - using system audio fallback");
    Ok(())
  }

  #[cfg(target_os = "linux")]
  fn findDefaultMonitorDevice() -> Result<String, String> {
    let output = Command::new("pactl")
      .args(&["info"])
      .output()
      .map_err(|e| format!("Failed to run pactl: {}", e))?;

    if !output.status.success() {
      return Err("pactl command failed".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut defaultSink = None;

    for line in stdout.lines() {
      if line.contains("Default Sink:") {
        if let Some(sink) = line.split(':').nth(1) {
          defaultSink = Some(sink.trim().to_string());
          break;
        }
      }
    }

    if let Some(sink) = defaultSink {
      let monitorDevice = format!("{}.monitor", sink);
      println!(
        "Found default sink: {}, using monitor: {}",
        sink, monitorDevice
      );
      Ok(monitorDevice)
    } else {
      let commonMonitors = vec![
        "alsa_output.pci-0000_00_1b.0.analog-stereo.monitor",
        "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor",
        "alsa_output.usb.monitor",
        "combined.monitor",
      ];

      for monitor in commonMonitors {
        let spec = Spec {
          format: Format::S16le,
          channels: 1,
          rate: 16000,
        };

        match Simple::new(
          None,
          "test_monitor",
          Direction::Record,
          Some(monitor),
          "Test Monitor",
          &spec,
          None,
          None,
        ) {
          Ok(_) => {
            println!("Found working monitor device: {}", monitor);
            return Ok(monitor.to_string());
          }
          Err(_) => continue,
        }
      }

      Err("Could not find a working monitor device".to_string())
    }
  }

  #[cfg(target_os = "linux")]
  fn startLinuxLoopback(
    &mut self,
    _host: &cpal::Host,
    appAudioTx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    println!("Starting Linux system audio capture from output monitor");

    let spec = Spec {
      format: Format::S16le,
      channels: 1,
      rate: 16000,
    };

    let monitorDevice = Self::findDefaultMonitorDevice()?;

    println!("Using monitor device: {}", monitorDevice);

    let simple: Simple = match Simple::new(
      None,
      "voice_assistant_monitor",
      Direction::Record,
      Some(&monitorDevice),
      "System Audio Monitor",
      &spec,
      None,
      None,
    ) {
      Ok(s) => s,
      Err(e) => {
        return Err(format!(
          "Failed to create PulseAudio simple recorder: {:?}",
          e
        ));
      }
    };

    let listening = self.listening.as_ref().unwrap().clone();
    let tx = appAudioTx.clone();

    tokio::spawn(async move {
      println!("System audio monitor recording started");
      loop {
        if !listening.load(Ordering::SeqCst) {
          println!("System audio monitor recording stopped");
          break;
        }

        let mut buf = [0u8; 2048];
        match simple.read(&mut buf) {
          Ok(_) => {
            let samples = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const i16, 1024) };

            if samples.iter().any(|&x| x.abs() > 10) {
              if let Err(_) = tx.send(samples.to_vec()) {
                break;
              }
            }
          }
          Err(e) => {
            eprintln!("Error reading from audio monitor: {:?}", e);
            async_sleep(Duration::from_millis(100)).await;
          }
        }

        async_sleep(Duration::from_millis(10)).await;
      }
    });

    println!("✅ Linux system audio capture started (capturing all output audio)");
    Ok(())
  }

  pub fn stopListening(&self) {
    if let Some(ref listening) = self.listening {
      listening.store(false, Ordering::SeqCst);
    }
    for stream in &self.streams {
      let _ = stream.pause();
    }
  }

  pub fn cleanupModules(&self) {
    #[cfg(target_os = "linux")]
    {}
  }

  pub fn isListening(&self) -> bool {
    self
      .listening
      .as_ref()
      .map(|l| l.load(Ordering::SeqCst))
      .unwrap_or(false)
  }
}
