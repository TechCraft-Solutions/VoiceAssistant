fn main() {
  // Build Vosk native libraries if the vosk feature is enabled
  #[cfg(feature = "vosk")]
  build_vosk_library();

  // Continue with Tauri build
  tauri_build::build()
}

#[cfg(feature = "vosk")]
fn build_vosk_library() {
  use std::env;

  let target = env::var("TARGET").expect("TARGET environment variable not set");

  if target.contains("windows") {
    // On Windows, we expect the vosk.lib to be available for linking
    // The actual vosk.dll will be needed at runtime
    println!("cargo:rustc-link-lib=dylib=vosk");
    println!("cargo:rerun-if-env-changed=VOSK_DLL_PATH");

    if let Ok(vosk_path) = env::var("VOSK_DLL_PATH") {
      println!("cargo:rustc-link-search=native={}", vosk_path);
      println!("cargo:warning=Using VOSK_DLL_PATH: {}", vosk_path);
    } else {
      // Default to looking in the project root and common build locations
      println!("cargo:rustc-link-search=native=.");
      println!("cargo:rustc-link-search=native=./lib");
      println!("cargo:rustc-link-search=native=./libs");
      println!("cargo:rustc-link-search=native=./dependencies");
      println!(
        "cargo:warning=VOSK_DLL_PATH environment variable not set, searching in common locations"
      );
      println!(
        "cargo:warning=Please ensure vosk.lib is available in the project root or the paths above"
      );
      println!(
        "cargo:warning=For Windows, download from: https://github.com/alphacep/vosk-api/releases"
      );
    }
  } else if target.contains("darwin") {
    // On macOS, we expect the libvosk.dylib to be available
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-lib=dylib=vosk");
    println!("cargo:rerun-if-env-changed=VOSK_DYLIB_PATH");

    if let Ok(vosk_path) = env::var("VOSK_DYLIB_PATH") {
      println!("cargo:rustc-link-search=native={}", vosk_path);
    } else {
      // Default to looking in the project root
      println!("cargo:rustc-link-search=native=.");
    }
  } else if target.contains("android") {
    // On Android, we expect the libvosk.so to be available
    println!("cargo:rustc-link-lib=dylib=c++_static");
    println!("cargo:rustc-link-lib=dylib=vosk");
    println!("cargo:rerun-if-env-changed=VOSK_SO_PATH");

    if let Ok(vosk_path) = env::var("VOSK_SO_PATH") {
      println!("cargo:rustc-link-search=native={}", vosk_path);
    } else {
      // Default to looking in the project root
      println!("cargo:rustc-link-search=native=.");
    }
  } else {
    // On Linux and other Unix-like systems
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-lib=dylib=vosk");
    println!("cargo:rustc-link-search=native=/usr/local/lib");
    println!("cargo:rustc-link-search=native=/usr/lib");
    println!("cargo:rerun-if-env-changed=VOSK_SO_PATH");

    if let Ok(vosk_path) = env::var("VOSK_SO_PATH") {
      println!("cargo:rustc-link-search=native={}", vosk_path);
    } else {
      // Default to looking in the project root
      println!("cargo:rustc-link-search=native=.");
    }
  }
}
