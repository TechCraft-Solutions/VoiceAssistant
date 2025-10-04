/* sys lib */
use serde_json;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/* models */
use crate::models::tts_config::TtsConfig;

pub struct FileHelper;

impl FileHelper {
  #[allow(non_snake_case)]
  pub fn saveCommandsToFile(app: &AppHandle, commands: &str) -> Result<(), io::Error> {
    let mut path = Self::getAppDir(app);
    path.push("commands.json");
    let mut file = File::create(path)?;
    file.write_all(commands.as_bytes())?;
    Ok(())
  }

  #[allow(non_snake_case)]
  pub fn loadCommandsFromFile(app: &AppHandle) -> Result<String, io::Error> {
    let mut path = Self::getAppDir(app);
    path.push("commands.json");
    if !path.exists() {
      return Ok("[]".to_string());
    }
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
  }

  #[allow(non_snake_case)]
  pub fn saveTtsConfigToFile(app: &AppHandle, config: &TtsConfig) -> Result<(), io::Error> {
    let mut path = Self::getAppDir(app);
    path.push("ttsConfig.json");
    let jsonString = serde_json::to_string_pretty(config)?;
    let mut file = File::create(path)?;
    file.write_all(jsonString.as_bytes())?;
    Ok(())
  }

  #[allow(non_snake_case)]
  pub fn loadTtsConfigFromFile(app: &AppHandle) -> Result<TtsConfig, io::Error> {
    let mut path = Self::getAppDir(app);
    path.push("ttsConfig.json");
    if !path.exists() {
      return Ok(TtsConfig::default());
    }
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let config: TtsConfig = serde_json::from_str(&contents)?;
    Ok(config)
  }

  #[allow(non_snake_case)]
  fn getAppDir(app: &AppHandle) -> PathBuf {
    let path = app.path().app_data_dir().unwrap();
    if !path.exists() {
      fs::create_dir_all(&path).unwrap();
    }
    path
  }
}
