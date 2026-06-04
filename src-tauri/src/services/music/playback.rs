use serde::{Deserialize, Serialize};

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
