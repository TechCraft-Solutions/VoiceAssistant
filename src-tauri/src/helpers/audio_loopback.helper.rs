use cpal::traits::StreamTrait;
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

use crate::constants::{BUFFER_SIZE, SAMPLES_PER_READ, SAMPLE_RATE};
use crate::helpers::debug_logger::Logger;

pub struct AudioLoopbackCapture {
  streams: Vec<cpal::Stream>,
  listening: Option<Arc<AtomicBool>>,
  logger: Logger,
}

impl AudioLoopbackCapture {
  pub fn new(logger: Logger) -> Result<Self, String> {
    logger.debug("AudioLoopbackCapture: Initializing");
    Ok(Self {
      streams: Vec::new(),
      listening: None,
      logger,
    })
  }

  pub fn set_listening_flag(&mut self, listening: Arc<AtomicBool>) {
    self.listening = Some(listening);
  }

  pub fn start_capture_with_host(
    &mut self,
    host: &cpal::Host,
    app_audio_tx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    self
      .logger
      .debug("AudioLoopbackCapture: Starting capture with host");
    #[cfg(target_os = "windows")]
    {
      self.start_windows_loopback(host, app_audio_tx)
    }

    #[cfg(target_os = "macos")]
    {
      self.start_macos_loopback(host, app_audio_tx)
    }

    #[cfg(target_os = "linux")]
    {
      self.start_linux_loopback(host, app_audio_tx)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
      self
        .logger
        .warn("AudioLoopbackCapture: Unsupported platform");
      Ok(())
    }
  }

  #[cfg(target_os = "windows")]
  fn start_windows_loopback(
    &mut self,
    host: &cpal::Host,
    app_audio_tx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    let input_devices = host
      .input_devices()
      .map_err(|e| format!("Error accessing input devices: {}", e))?
      .collect::<Vec<_>>();

    let mut loopback_device = None;
    for device in input_devices {
      if let Ok(name) = device.name() {
        if name.contains("Loopback") || name.contains("Monitor") {
          loopback_device = Some(device);
          break;
        }
      }
    }

    let device = if let Some(dev) = loopback_device {
      dev
    } else {
      host
        .default_input_device()
        .ok_or("No default input device found")?
    };

    let device_name = device
      .name()
      .unwrap_or_else(|_| "Unknown Device".to_string());

    self.logger.debug(&format!(
      "AudioLoopbackCapture: Using device '{}'",
      device_name
    ));

    let (supported_config, actual_sample_rate) = {
      let preferred_rates = [SAMPLE_RATE, 44100, 48000];

      let audio_config = audio_utils::select_preferred_audio_config(
        device
          .supported_input_configs()
          .map_err(|e| format!("Error querying audio configs: {}", e))?,
        &preferred_rates,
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
      "AudioLoopbackCapture: Selected config {}Hz",
      actual_sample_rate
    ));

    let audio_config = StreamConfig {
      channels: supported_config.channels(),
      sample_rate: actual_sample_rate,
      buffer_size: BufferSize::Default,
    };

    let listening = self
      .listening
      .as_ref()
      .ok_or("Listening flag not set")?
      .clone();
    let app_audio_tx = app_audio_tx.clone();

    let logger = self.logger.clone();
    let stream = match supported_config.sample_format() {
      SampleFormat::I16 => device.build_input_stream(
        &audio_config,
        move |data: &[i16], _: &InputCallbackInfo| {
          if listening.load(Ordering::SeqCst) {
            let audio_data = data.to_vec();
            if audio_data.iter().any(|&x| x.abs() > 10) {
              let _ = app_audio_tx.send(audio_data);
            }
          }
        },
        move |err| {
          logger.error(&format!("Stream error: {}", err));
        },
        None,
      ),
      SampleFormat::F32 => device.build_input_stream(
        &audio_config,
        move |data: &[f32], _: &InputCallbackInfo| {
          if listening.load(Ordering::SeqCst) {
            let audio_data: Vec<i16> = data.iter().map(|&s| (s * i16::MAX as f32) as i16).collect();
            if audio_data.iter().any(|&x| x.abs() > 10) {
              let _ = app_audio_tx.send(audio_data);
            }
          }
        },
        move |err| {
          logger.error(&format!("Stream error: {}", err));
        },
        None,
      ),
      SampleFormat::U16 => device.build_input_stream(
        &audio_config,
        move |data: &[u16], _: &InputCallbackInfo| {
          if listening.load(Ordering::SeqCst) {
            let audio_data: Vec<i16> = data
              .iter()
              .map(|&s| (s as i16).saturating_sub(i16::MIN))
              .collect();
            if audio_data.iter().any(|&x| x.abs() > 10) {
              let _ = app_audio_tx.send(audio_data);
            }
          }
        },
        move |err| {
          logger.error(&format!("Stream error: {}", err));
        },
        None,
      ),
      _ => return Err("Unsupported sample format".to_string()),
    }
    .map_err(|e| format!("Failed to build stream: {}", e))?;

    stream
      .play()
      .map_err(|e| format!("Failed to start loopback stream: {}", e))?;

    self.streams.push(stream);
    Ok(())
  }

  #[cfg(target_os = "macos")]
  fn start_macos_loopback(
    &mut self,
    _host: &cpal::Host,
    _app_audio_tx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    Ok(())
  }

  #[cfg(target_os = "linux")]
  fn find_default_monitor_device(logger: &Logger) -> Result<String, String> {
    logger.debug("AudioLoopbackCapture: Finding default monitor device");
    let output = Command::new("pactl")
      .args(["info"])
      .output()
      .map_err(|e| format!("Failed to run pactl: {}", e))?;

    if !output.status.success() {
      logger.error("AudioLoopbackCapture: pactl command failed");
      return Err("pactl command failed".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut default_sink = None;

    for line in stdout.lines() {
      if line.contains("Default Sink:") {
        if let Some(sink) = line.split(':').nth(1) {
          default_sink = Some(sink.trim().to_string());
          break;
        }
      }
    }

    if let Some(sink) = default_sink {
      let monitor_device = format!("{}.monitor", sink);
      logger.debug(&format!(
        "AudioLoopbackCapture: Found monitor device '{}'",
        monitor_device
      ));
      Ok(monitor_device)
    } else {
      logger.debug("AudioLoopbackCapture: No default sink found, trying common monitors");
      let common_monitors = vec![
        "alsa_output.pci-0000_00_1b.0.analog-stereo.monitor",
        "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor",
        "alsa_output.usb.monitor",
        "combined.monitor",
      ];

      for monitor in common_monitors {
        let spec = Spec {
          format: Format::S16le,
          channels: 1,
          rate: SAMPLE_RATE,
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
            logger.debug(&format!(
              "AudioLoopbackCapture: Found working monitor '{}'",
              monitor
            ));
            return Ok(monitor.to_string());
          }
          Err(_) => continue,
        }
      }

      logger.error("AudioLoopbackCapture: Could not find a working monitor device");
      Err("Could not find a working monitor device".to_string())
    }
  }

  #[cfg(target_os = "linux")]
  fn start_linux_loopback(
    &mut self,
    _host: &cpal::Host,
    app_audio_tx: mpsc::UnboundedSender<Vec<i16>>,
  ) -> Result<(), String> {
    self
      .logger
      .debug("AudioLoopbackCapture: Starting Linux loopback");
    let spec = Spec {
      format: Format::S16le,
      channels: 1,
      rate: SAMPLE_RATE,
    };

    let monitor_device = Self::find_default_monitor_device(&self.logger)?;

    self.logger.debug(&format!(
      "AudioLoopbackCapture: Using monitor device '{}'",
      monitor_device
    ));

    let simple: Simple = match Simple::new(
      None,
      "voice_assistant_monitor",
      Direction::Record,
      Some(&monitor_device),
      "System Audio Monitor",
      &spec,
      None,
      None,
    ) {
      Ok(s) => s,
      Err(e) => {
        self.logger.error(&format!(
          "AudioLoopbackCapture: Failed to create PulseAudio simple recorder: {:?}",
          e
        ));
        return Err(format!(
          "Failed to create PulseAudio simple recorder: {:?}",
          e
        ));
      }
    };

    let listening = self.listening.as_ref().unwrap().clone();
    let tx = app_audio_tx.clone();
    let logger = self.logger.clone();

    tokio::spawn(async move {
      loop {
        if !listening.load(Ordering::SeqCst) {
          break;
        }

        let mut buf = [0u8; BUFFER_SIZE];
        match simple.read(&mut buf) {
          Ok(_) => {
            let samples =
              unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const i16, SAMPLES_PER_READ) };

            if samples.iter().any(|&x| x.abs() > 10) && tx.send(samples.to_vec()).is_err() {
              break;
            }
          }
          Err(e) => {
            logger.error(&format!("Error reading from audio monitor: {:?}", e));
            async_sleep(Duration::from_millis(100)).await;
          }
        }

        async_sleep(Duration::from_millis(10)).await;
      }
    });

    self
      .logger
      .debug("AudioLoopbackCapture: Linux loopback started successfully");
    Ok(())
  }

  pub fn stop_listening(&self) {
    self
      .logger
      .debug("AudioLoopbackCapture: Stopping listening");
    if let Some(ref listening) = self.listening {
      listening.store(false, Ordering::SeqCst);
    }
    for stream in &self.streams {
      let _ = stream.pause();
    }
    self.logger.debug("AudioLoopbackCapture: Listening stopped");
  }

  pub fn cleanup_modules(&self) {
    #[cfg(target_os = "linux")]
    {
      self
        .logger
        .debug("AudioLoopbackCapture: Cleaning up modules");
    }
  }

  pub fn is_listening(&self) -> bool {
    self
      .listening
      .as_ref()
      .map(|l| l.load(Ordering::SeqCst))
      .unwrap_or(false)
  }
}
