use std::process::Command as OsCommand;
use std::sync::{Arc, Mutex};

use crate::helpers::debug_logger::Logger;
use crate::models::voice_config::Language;

pub use super::commands::{extract_song_info, parse_music_query, MusicSearchQuery};
pub use super::playback::{MusicApp, MusicDetectionResult, MusicPlayerInfo};

#[allow(non_snake_case)]
pub struct MusicService {
  detectedApps: Arc<Mutex<Vec<MusicPlayerInfo>>>,
  logger: Logger,
}

#[allow(non_snake_case)]
impl MusicService {
  pub fn new(logger: Logger) -> Self {
    Self {
      detectedApps: Arc::new(Mutex::new(Vec::new())),
      logger,
    }
  }

  pub fn initialize(&self) {
    self.logger.debug("Music Service: Starting initialization");
    self.detectMusicApps();
    let apps = self.detectedApps.lock().unwrap();
    let installed_count = apps.iter().filter(|a| a.installed).count();
    self.logger.success(&format!(
      "Music Service: Initialized, found {} installed music apps",
      installed_count
    ));
  }

  pub fn detectMusicApps(&self) {
    let mut apps = Vec::new();

    for app in [
      MusicApp::Spotify,
      MusicApp::YouTubeMusic,
      MusicApp::AppleMusic,
      MusicApp::Deezer,
      MusicApp::Tidal,
      MusicApp::AmazonMusic,
      MusicApp::WebBrowser,
    ] {
      let info = self.checkAppInstalled(&app);
      apps.push(info);
    }

    let mut detected = self.detectedApps.lock().unwrap();
    *detected = apps;
  }

  fn checkAppInstalled(&self, app: &MusicApp) -> MusicPlayerInfo {
    let executables = app.getExecutableNames();
    let os = std::env::consts::OS;

    let path = match os {
      "windows" => self.findWindowsExecutable(&executables),
      "linux" => self.findLinuxExecutable(&executables),
      "macos" => self.findMacosExecutable(&executables),
      _ => None,
    };

    MusicPlayerInfo {
      app: app.clone(),
      installed: path.is_some(),
      path,
    }
  }

  fn findWindowsExecutable(&self, names: &[String]) -> Option<String> {
    for name in names {
      let output = OsCommand::new("where").arg(name).output().ok()?;

      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.lines().next()?.trim().to_string());
      }
    }
    None
  }

  fn findLinuxExecutable(&self, names: &[String]) -> Option<String> {
    for name in names {
      let output = OsCommand::new("which").arg(name).output().ok()?;
      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.trim().to_string());
      }

      if name.contains('.') {
        let output = OsCommand::new("flatpak")
          .arg("list")
          .arg("--columns=application")
          .output()
          .ok()?;
        if output.status.success() {
          let stdout = String::from_utf8_lossy(&output.stdout);
          if stdout.lines().any(|l| l.trim() == name) {
            return Some(format!("flatpak run {}", name));
          }
        }
      }

      let output = OsCommand::new("snap").arg("list").output().ok();
      if let Some(out) = output {
        if out.status.success() {
          let stdout = String::from_utf8_lossy(&out.stdout);
          if stdout
            .lines()
            .any(|l| l.split_whitespace().next() == Some(name))
          {
            return Some(format!("snap run {}", name));
          }
        }
      }

      let output = OsCommand::new("pgrep").arg("-f").arg(name).output().ok()?;

      if output.status.success() {
        let pid_str = String::from_utf8_lossy(&output.stdout);
        if let Some(pid) = pid_str.lines().next() {
          let exe_output = OsCommand::new("readlink")
            .arg("-f")
            .arg(format!("/proc/{}/exe", pid.trim()))
            .output()
            .ok()?;

          if exe_output.status.success() {
            return Some(
              String::from_utf8_lossy(&exe_output.stdout)
                .trim()
                .to_string(),
            );
          }
        }
      }
    }
    None
  }

  fn findMacosExecutable(&self, names: &[String]) -> Option<String> {
    for name in names {
      let output = OsCommand::new("which").arg(name).output().ok()?;

      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.trim().to_string());
      }

      if name.contains(".app") {
        let search_paths = [
          format!("/Applications/{}", name),
          format!("~/Applications/{}", name),
        ];

        for path in &search_paths {
          let expanded_path = if path.starts_with("~/") {
            let home = std::env::var("HOME").unwrap_or_default();
            path.replacen("~/", &format!("{}/", home), 1)
          } else {
            path.clone()
          };

          if std::path::Path::new(&expanded_path).exists() {
            return Some(expanded_path);
          }
        }
      }
    }
    None
  }

  pub fn parseMusicQuery(&self, voiceInput: &str, language: &Language) -> Option<MusicSearchQuery> {
    parse_music_query(voiceInput, language)
  }

  pub fn getAvailableApps(&self) -> Vec<MusicPlayerInfo> {
    self.detectedApps.lock().unwrap().clone()
  }

  pub fn getPreferredApp(&self) -> Option<MusicPlayerInfo> {
    let apps = self.detectedApps.lock().unwrap();

    let priority = [
      MusicApp::Spotify,
      MusicApp::YouTubeMusic,
      MusicApp::AppleMusic,
      MusicApp::Deezer,
      MusicApp::Tidal,
      MusicApp::AmazonMusic,
      MusicApp::WebBrowser,
    ];

    for app_type in &priority {
      if let Some(app) = apps
        .iter()
        .find(|a| std::mem::discriminant(&a.app) == std::mem::discriminant(app_type) && a.installed)
      {
        return Some(app.clone());
      }
    }

    None
  }

  pub fn isMusicRelatedPhrase(&self, voiceInput: &str, language: &Language) -> bool {
    self.parseMusicQuery(voiceInput, language).is_some()
  }

  pub fn playMusic(
    &self,
    query: &MusicSearchQuery,
    appInfo: &MusicPlayerInfo,
  ) -> Result<(), String> {
    let search_url = appInfo.app.getSearchUrl(&query.query);

    self.logger.debug(&format!(
      "Music Service: Playing '{}' using {} (Path: {:?})",
      query.query,
      appInfo.app.getName(),
      appInfo.path
    ));

    let result = match std::env::consts::OS {
      "windows" => {
        if search_url.starts_with("spotify:") {
          OsCommand::new("cmd")
            .args(["/C", "start", "", &search_url])
            .spawn()
        } else if let Some(path) = &appInfo.path {
          if matches!(appInfo.app, MusicApp::WebBrowser) {
            OsCommand::new("cmd")
              .args(["/C", "start", &search_url])
              .spawn()
          } else {
            OsCommand::new(path).arg(&search_url).spawn()
          }
        } else {
          OsCommand::new("cmd")
            .args(["/C", "start", &search_url])
            .spawn()
        }
      }
      "linux" => {
        if search_url.starts_with("spotify:") {
          if let Some(path) = &appInfo.path {
            OsCommand::new(path).arg(&search_url).spawn()
          } else {
            OsCommand::new("spotify").arg(&search_url).spawn()
          }
        } else if let Some(path) = &appInfo.path {
          if matches!(appInfo.app, MusicApp::WebBrowser) {
            OsCommand::new("xdg-open").arg(&search_url).spawn()
          } else if path.starts_with("flatpak run ") {
            let app_id = &path[12..];
            OsCommand::new("flatpak")
              .args(["run", app_id, &search_url])
              .spawn()
          } else if path.starts_with("snap run ") {
            let snap_name = &path[9..];
            OsCommand::new("snap")
              .args(["run", snap_name, &search_url])
              .spawn()
          } else {
            OsCommand::new("sh")
              .args(["-c", &format!("\"{}\" \"{}\"", path, search_url)])
              .spawn()
          }
        } else {
          OsCommand::new("xdg-open").arg(&search_url).spawn()
        }
      }
      "macos" => {
        if let Some(path) = &appInfo.path {
          if path.ends_with(".app") {
            OsCommand::new("open")
              .arg("-a")
              .arg(path)
              .arg(&search_url)
              .spawn()
          } else {
            OsCommand::new(path).arg(&search_url).spawn()
          }
        } else {
          OsCommand::new("open").arg(&search_url).spawn()
        }
      }
      _ => return Err(format!("Unsupported platform: {}", std::env::consts::OS)),
    };

    match result {
      Ok(_) => {
        self.logger.success(&format!(
          "Music Service: Successfully opened music search for '{}' in {}",
          query.query,
          appInfo.app.getName()
        ));
        Ok(())
      }
      Err(e) => {
        self
          .logger
          .error(&format!("Music Service: Failed to open music: {}", e));
        Err(format!("Failed to open music player: {}", e))
      }
    }
  }

  pub fn handleVoiceCommand(&self, voiceInput: &str, language: &Language) -> Result<(), String> {
    let query = self
      .parseMusicQuery(voiceInput, language)
      .ok_or_else(|| "No music query found in voice input".to_string())?;

    let app = self
      .getPreferredApp()
      .ok_or_else(|| "No music application installed".to_string())?;

    self.playMusic(&query, &app)
  }
}
