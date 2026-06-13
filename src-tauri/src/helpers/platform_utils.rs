use std::io::Result;
use std::process::Command as OsCommand;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Platform {
  Windows,
  Linux,
  MacOS,
  Android,
  IOS,
}

impl Platform {
  pub fn current() -> Self {
    match std::env::consts::OS {
      "windows" => Platform::Windows,
      "linux" => Platform::Linux,
      "macos" => Platform::MacOS,
      "android" => Platform::Android,
      "ios" => Platform::IOS,
      _ => Platform::Linux,
    }
  }

  pub fn is_mobile(&self) -> bool {
    matches!(self, Platform::Android | Platform::IOS)
  }
}

pub fn open_url(url: &str) -> Result<std::process::Child> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("cmd").args(["/C", "start", "", url]).spawn(),
    Platform::Linux => OsCommand::new("xdg-open").arg(url).spawn(),
    Platform::MacOS => OsCommand::new("open").arg(url).spawn(),
    Platform::Android => OsCommand::new("sh")
      .arg("-c")
      .arg(&format!("xdg-open {}", url))
      .spawn(),
    Platform::IOS => OsCommand::new("open").arg(url).spawn(),
  }
}

pub fn kill_process(name: &str) -> Result<std::process::Child> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("taskkill").args(["/IM", name, "/F"]).spawn(),
    Platform::Linux | Platform::MacOS => OsCommand::new("pkill").args(["-f", name]).spawn(),
    Platform::Android => OsCommand::new("am").args(["force-stop", name]).spawn(),
    Platform::IOS => Err(std::io::Error::new(
      std::io::ErrorKind::Unsupported,
      "Not implemented",
    )), // TODO: Implement iOS process termination
  }
}

pub fn spawn_shell(command: &str) -> Result<std::process::Child> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("cmd").arg("/C").arg(command).spawn(),
    Platform::Linux | Platform::MacOS | Platform::Android | Platform::IOS => {
      OsCommand::new("sh").arg("-c").arg(command).spawn()
    }
  }
}

pub fn play_audio_file(path: &str) -> Result<std::process::Child> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("powershell")
      .args([
        "-c",
        &format!(
          "(New-Object Media.SoundPlayer '{}').PlaySync()",
          path.replace("'", "''")
        ),
      ])
      .spawn(),
    Platform::MacOS => OsCommand::new("afplay").arg(path).spawn(),
    Platform::Linux => OsCommand::new("paplay").arg(path).spawn(),
    Platform::Android | Platform::IOS => Err(std::io::Error::new(
      std::io::ErrorKind::Unsupported,
      "Not implemented",
    )),
  }
}

pub fn kill_audio_processes() {
  if Platform::current() == Platform::Linux {
    let _ = OsCommand::new("pkill").arg("-f").arg("paplay").spawn();
  }
}
