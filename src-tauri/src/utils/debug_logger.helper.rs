use std::env;
use std::sync::Arc;

use log::{debug, error, info, warn};
use tauri::AppHandle;

use crate::utils::logger::logger_backend::log_from_frontend_global;

#[derive(Clone)]
pub struct Logger {
    pub app_handle: Arc<AppHandle>,
}

impl Logger {
    pub fn new(app_handle: AppHandle) -> Self {
        if let Ok(profile) = env::var("PROFILE") {
            let env_file = format!(".env.{}", profile);
            dotenv::from_filename(env_file).ok();
        } else {
            dotenv::dotenv().ok();
        }
        Self {
            app_handle: Arc::new(app_handle),
        }
    }

    fn is_enabled(&self) -> bool {
        if let Ok(enabled) = env::var("LOGGING_ENABLED") {
            if enabled.to_lowercase() == "false" {
                return false;
            }
        }
        true
    }

    fn is_level_enabled(level: &str) -> bool {
        let env_key = format!("LOG_{}", level.to_uppercase());
        match env::var(&env_key) {
            Ok(val) => val.to_lowercase() != "false",
            Err(_) => true,
        }
    }

    fn should_log(&self, level: &str) -> bool {
        if !self.is_enabled() {
            return false;
        }
        Self::is_level_enabled(level)
    }

    pub fn is_all_disabled(&self) -> bool {
        !self.is_enabled()
    }

    pub fn log(&self, level: &str, message: &str) {
        self.log_with_target(level, message);
    }

    pub fn log_with_target(&self, level: &str, message: &str) {
        if !self.should_log(level) {
            return;
        }

        log_from_frontend_global(level, "system", message);

        match level {
            "DEBUG" => debug!("{}", message),
            "INFO" => info!("{}", message),
            "WARN" => warn!("{}", message),
            "ERROR" => error!("{}", message),
            "SUCCESS" => info!("✓ {}", message),
            _ => info!("{}", message),
        }
    }

    pub fn debug(&self, message: &str) {
        self.log("DEBUG", message);
    }

    pub fn info(&self, message: &str) {
        self.log("INFO", message);
    }

    pub fn warn(&self, message: &str) {
        self.log("WARN", message);
    }

    pub fn error(&self, message: &str) {
        self.log("ERROR", message);
    }

    pub fn success(&self, message: &str) {
        self.log("SUCCESS", message);
    }

    pub fn log_to_file(&self, level: &str, message: &str, data: Option<&str>) {
        if !self.should_log(level) {
            return;
        }
        let msg = if let Some(d) = data {
            format!("{} | data={}", message, d)
        } else {
            message.to_string()
        };
        log_from_frontend_global(level, "system", &msg);
    }
}