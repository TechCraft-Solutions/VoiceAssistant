use async_trait::async_trait;
use tauri::{AppHandle, Manager};

use crate::helpers::platform_utils::{kill_process, spawn_shell};
use crate::models::{command::Command, voice_config::Language};
use crate::services::music::MusicSearchQuery;
use crate::AppState;

use super::types::{CommandExecutionResult, CommandExecutor};

pub struct OpenCommandExecutor;

#[async_trait]
impl CommandExecutor for OpenCommandExecutor {
  async fn execute(
    &self,
    command: &Command,
    _app_handle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let start_time = std::time::Instant::now();

    let result = spawn_shell(&command.target);

    let execution_time = start_time.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Successfully opened {}: {}", command.name, command.target),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!(
          "Error opening {}: {}. Details: {}",
          command.name, command.target, e
        ),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
    }
  }
}

pub struct CloseCommandExecutor;

#[async_trait]
impl CommandExecutor for CloseCommandExecutor {
  async fn execute(
    &self,
    command: &Command,
    _app_handle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let start_time = std::time::Instant::now();

    let result = kill_process(&command.target);

    let execution_time = start_time.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Successfully closed {}: {}", command.name, command.target),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!(
          "Error closing {}: {}. Details: {}",
          command.name, command.target, e
        ),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
    }
  }
}

pub struct OtherCommandExecutor;

#[async_trait]
impl CommandExecutor for OtherCommandExecutor {
  async fn execute(
    &self,
    command: &Command,
    _app_handle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let start_time = std::time::Instant::now();

    let result = spawn_shell(&command.target);

    let execution_time = start_time.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Successfully executed {}: {}", command.name, command.target),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!(
          "Error executing {}: {}. Details: {}",
          command.name, command.target, e
        ),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
    }
  }
}

pub struct ProgrammaticCommandExecutor;

#[async_trait]
impl CommandExecutor for ProgrammaticCommandExecutor {
  async fn execute(
    &self,
    command: &Command,
    app_handle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let start_time = std::time::Instant::now();

    use crate::models::response::Status;

    let result = match command.target.as_str() {
      "stop_listening"
      | "exit_chat"
      | "stop_speech"
      | "stop_ai"
      | "switch_to_vlm_mode"
      | "switch_to_normal_mode"
      | "switch_to_standby" => Ok(()),
      "emotion_happy" => {
        let state = app_handle.state::<AppState>();
        let service = state.character_window_service.lock().await;
        let result = service.set_character_emotion("happy".to_string()).await;
        if result.status != Status::Success {
          state
            .logger
            .error(&format!("Error setting happy emotion: {}", result.message));
        }
        Ok(())
      }
      "emotion_sad" => {
        let state = app_handle.state::<AppState>();
        let service = state.character_window_service.lock().await;
        let result = service.set_character_emotion("sad".to_string()).await;
        if result.status != Status::Success {
          state
            .logger
            .error(&format!("Error setting sad emotion: {}", result.message));
        }
        Ok(())
      }
      "emotion_surprised" => {
        let state = app_handle.state::<AppState>();
        let service = state.character_window_service.lock().await;
        let result = service.set_character_emotion("surprised".to_string()).await;
        if result.status != Status::Success {
          state.logger.error(&format!(
            "Error setting surprised emotion: {}",
            result.message
          ));
        }
        Ok(())
      }
      "emotion_thinking" => {
        let state = app_handle.state::<AppState>();
        let service = state.character_window_service.lock().await;
        let result = service.set_character_emotion("thinking".to_string()).await;
        if result.status != Status::Success {
          state.logger.error(&format!(
            "Error setting thinking emotion: {}",
            result.message
          ));
        }
        Ok(())
      }
      _ => Err(format!("Unknown programmatic command: {}", command.target)),
    };

    let execution_time = start_time.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Programmatic command executed: {}", command.name),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!("Programmatic command failed: {}", e),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
    }
  }
}

pub struct MusicCommandExecutor;

#[async_trait]
impl CommandExecutor for MusicCommandExecutor {
  async fn execute(
    &self,
    command: &Command,
    app_handle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let start_time = std::time::Instant::now();

    let state = app_handle.state::<AppState>();
    let music_service = state.music_service.lock().await;
    let search_service = state.search_service.lock().await;

    let result = if command.target.starts_with("music_play|") {
      let query = &command.target[11..];
      let _language = if command
        .trigger_phrases
        .iter()
        .any(|p| p.language == Language::Russian)
      {
        Language::Russian
      } else {
        Language::English
      };

      if let Some(app) = music_service.get_preferred_app() {
        let mut music_query = MusicSearchQuery {
          query: query.to_string(),
          song_title: Some(query.to_string()),
          artist: None,
          album: None,
        };

        if matches!(app.app, crate::services::music::MusicApp::YouTubeMusic) {
          if let Some(direct_link) = search_service.find_youtube_link(query).await {
            music_query.query = direct_link;
          }
        }
        music_service.play_music(&music_query, &app)
      } else {
        Err("No music application installed".to_string())
      }
    } else {
      Err(format!("Unknown music command: {}", command.target))
    };

    let execution_time = start_time.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Music command executed: {}", command.name),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!("Music command failed: {}", e),
        command_id: command.id.clone(),
        execution_time_ms: execution_time,
      }),
    }
  }
}
