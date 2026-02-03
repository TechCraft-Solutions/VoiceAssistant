/* sys lib */
use lazy_static::lazy_static;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::process::Command as OsCommand;
use std::sync::{Arc, Mutex};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::voice_config::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub enum MusicApp {
  Spotify,
  YouTubeMusic,
  AppleMusic,
  Deezer,
  Tidal,
  AmazonMusic,
  WebBrowser,
}

#[allow(non_snake_case)]
impl MusicApp {
  pub fn getName(&self) -> String {
    match self {
      MusicApp::Spotify => "Spotify".to_string(),
      MusicApp::YouTubeMusic => "YouTube Music".to_string(),
      MusicApp::AppleMusic => "Apple Music".to_string(),
      MusicApp::Deezer => "Deezer".to_string(),
      MusicApp::Tidal => "Tidal".to_string(),
      MusicApp::AmazonMusic => "Amazon Music".to_string(),
      MusicApp::WebBrowser => "Web Browser".to_string(),
    }
  }

  pub fn getSearchUrl(&self, query: &str) -> String {
    if query.starts_with("http") || query.starts_with("spotify:") {
      return query.to_string();
    }
    let encodedQuery = urlencoding::encode(query);
    match self {
      MusicApp::Spotify => format!("spotify:search:{}", encodedQuery),
      MusicApp::YouTubeMusic => format!("https://music.youtube.com/search?q={}", encodedQuery),
      MusicApp::AppleMusic => format!("https://music.apple.com/search?term={}", encodedQuery),
      MusicApp::Deezer => format!("https://www.deezer.com/search/{}", encodedQuery),
      MusicApp::Tidal => format!("https://listen.tidal.com/search?q={}", encodedQuery),
      MusicApp::AmazonMusic => format!(
        "https://music.amazon.com/search/{}?filter=all",
        encodedQuery
      ),
      MusicApp::WebBrowser => format!("https://www.google.com/search?q=music+{}", encodedQuery),
    }
  }

  pub fn getExecutableNames(&self) -> Vec<String> {
    match self {
      MusicApp::Spotify => vec![
        "spotify".to_string(),
        "Spotify".to_string(),
        "Spotify.exe".to_string(),
      ],
      MusicApp::YouTubeMusic => vec![
        "youtube-music-desktop-app".to_string(),
        "youtube-music".to_string(),
        "yt-music".to_string(),
        "youtube-music-desktop".to_string(),
        "th-ch-youtube-music".to_string(),
        "com.github.th_ch.youtube_music".to_string(),
        "YouTube Music".to_string(),
      ],
      MusicApp::AppleMusic => vec![
        "AppleMusic".to_string(),
        "Music".to_string(),
        "Music.app".to_string(),
      ],
      MusicApp::Deezer => vec![
        "deezer".to_string(),
        "Deezer".to_string(),
        "Deezer.exe".to_string(),
      ],
      MusicApp::Tidal => vec![
        "tidal".to_string(),
        "TIDAL".to_string(),
        "TIDAL.exe".to_string(),
      ],
      MusicApp::AmazonMusic => vec![
        "amazon-music".to_string(),
        "Amazon Music".to_string(),
        "AmazonMusic.exe".to_string(),
      ],
      MusicApp::WebBrowser => vec![
        "google-chrome".to_string(),
        "firefox".to_string(),
        "safari".to_string(),
        "edge".to_string(),
        "chromium".to_string(),
        "brave".to_string(),
        "opera".to_string(),
        "chrome.exe".to_string(),
        "firefox.exe".to_string(),
        "msedge.exe".to_string(),
        "Safari.app".to_string(),
      ],
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct MusicSearchQuery {
  pub query: String,
  pub songTitle: Option<String>,
  pub artist: Option<String>,
  pub album: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct MusicPlayerInfo {
  pub app: MusicApp,
  pub installed: bool,
  pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct MusicDetectionResult {
  pub availableApps: Vec<MusicPlayerInfo>,
  pub preferredApp: Option<MusicPlayerInfo>,
}

lazy_static! {
  static ref MUSIC_PATTERNS_EN: Vec<(Regex, String)> = {
    vec![
      (Regex::new(r"(?i)^play (.+)").unwrap(), "play".to_string()),
      (
        Regex::new(r"(?i)^start playing (.+)").unwrap(),
        "play".to_string(),
      ),
      (
        Regex::new(r"(?i)^listen to (.+)").unwrap(),
        "play".to_string(),
      ),
      (Regex::new(r"(?i)^put on (.+)").unwrap(), "play".to_string()),
      (Regex::new(r"(?i)^spin (.+)").unwrap(), "play".to_string()),
      (Regex::new(r"(?i)^queue (.+)").unwrap(), "queue".to_string()),
      (Regex::new(r"(?i)^find (.+)").unwrap(), "search".to_string()),
      (
        Regex::new(r"(?i)^search for (.+)").unwrap(),
        "search".to_string(),
      ),
    ]
  };
  static ref MUSIC_PATTERNS_RU: Vec<(Regex, String)> = {
    vec![
      (Regex::new(r"(?i)^включи (.+)").unwrap(), "play".to_string()),
      (Regex::new(r"(?i)^играй (.+)").unwrap(), "play".to_string()),
      (
        Regex::new(r"(?i)^запусти (.+)").unwrap(),
        "play".to_string(),
      ),
      (
        Regex::new(r"(?i)^поставь (.+)").unwrap(),
        "play".to_string(),
      ),
      (
        Regex::new(r"(?i)^воспроизведи (.+)").unwrap(),
        "play".to_string(),
      ),
      (Regex::new(r"(?i)^сыграй (.+)").unwrap(), "play".to_string()),
      (
        Regex::new(r"(?i)^добавь (.+)").unwrap(),
        "queue".to_string(),
      ),
      (
        Regex::new(r"(?i)^найди (.+)").unwrap(),
        "search".to_string(),
      ),
      (
        Regex::new(r"(?i)^поиск (.+)").unwrap(),
        "search".to_string(),
      ),
      (
        Regex::new(r"(?i)^найти (.+)").unwrap(),
        "search".to_string(),
      ),
    ]
  };
  static ref SONG_ARTIST_PATTERN: Regex = Regex::new(r"(?i)(.+?)\s+by\s+(.+)").unwrap();
  static ref SONG_ARTIST_PATTERN_RU: Regex = Regex::new(r"(?i)(.+?)\s+от\s+(.+)").unwrap();
  static ref SONG_ARTIST_PATTERN_RU_2: Regex =
    Regex::new(r"(?i)(.+?)\s+исполнителя\s+(.+)").unwrap();
}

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
      // Check which
      let output = OsCommand::new("which").arg(name).output().ok()?;
      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.trim().to_string());
      }

      // Check flatpak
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

      // Check snap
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

      // Check pgrep as fallback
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
    let patterns = match language {
      Language::English => &*MUSIC_PATTERNS_EN,
      _ => &*MUSIC_PATTERNS_RU,
    };

    for (pattern, _action) in patterns.iter() {
      if let Some(captures) = pattern.captures(voiceInput) {
        if let Some(query_match) = captures.get(1) {
          let query = query_match.as_str().trim().to_string();
          return Some(self.extractSongInfo(&query, language));
        }
      }
    }

    None
  }

  fn extractSongInfo(&self, query: &str, language: &Language) -> MusicSearchQuery {
    let mut songTitle = None;
    let mut artist = None;

    let pattern = match language {
      Language::Russian => &*SONG_ARTIST_PATTERN_RU,
      _ => &*SONG_ARTIST_PATTERN,
    };

    if let Some(captures) = pattern.captures(query) {
      if let Some(title) = captures.get(1) {
        songTitle = Some(title.as_str().trim().to_string());
      }
      if let Some(art) = captures.get(2) {
        artist = Some(art.as_str().trim().to_string());
      }
    }

    if songTitle.is_none() && artist.is_none() {
      songTitle = Some(query.to_string());
    }

    MusicSearchQuery {
      query: query.to_string(),
      songTitle,
      artist,
      album: None,
    }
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
            // Run native binary with sh -c to ensure arguments are handled correctly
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
