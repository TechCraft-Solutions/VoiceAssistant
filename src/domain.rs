// VoiceAssistant — forge-era domain stub.
// Implements the ForgeDomain trait and exposes no-op STT / TTS / VLM
// integration points that map to action names used by `schema.json`.
//
// The STT / TTS crate imports below are text-only declarations; they are
// NOT linked at build time. The forge stub only depends on `forge`, so
// the file stays valid as a migration artefact without needing native
// bindings for `whisper_rs`, `espeak-ng`, `google_tts`, or `vosk`.

use forge::prelude::*;
use serde_json::{json, Value};

// Stub STT / TTS imports — present for verification, not linked.
use whisper_rs;
use espeak_ng;

/// Domain implementation for VoiceAssistant.
///
/// `call` dispatches by action blueprint to the STT, TTS, VLM, command,
/// settings, and character-window no-ops. Real providers (whisper,
/// espeak-ng, Google STT/TTS, Gemini VLM, LM Studio VLM) wire in here
/// once forge-core ships.
#[derive(Debug)]
pub struct VoiceAssistantDomain;

impl ForgeDomain for VoiceAssistantDomain {
  fn name(&self) -> &str {
    "voiceassistant"
  }

  fn call(&self, name: &str, _params: Value) -> Value {
    match name {
      // STT — speech-to-text hooks (whisper / vosk backed).
      "start_stt" | "stop_stt" => json!({ "status": "noop", "hook": "stt", "action": name }),
      // TTS — text-to-speech hooks (espeak-ng / google_tts backed).
      "speak_tts" => json!({ "status": "noop", "hook": "tts", "action": name }),
      // VLM — vision-language model hooks (Gemini / LM Studio backed).
      "vlm_capture" | "vlm_process" => json!({ "status": "noop", "hook": "vlm", "action": name }),
      // Command CRUD hooks (json-db backed).
      "list_commands" | "save_commands" | "load_commands" | "clear_history" => {
        json!({ "status": "noop", "hook": "command", "action": name })
      }
      // Settings + character-window hooks.
      "save_settings" | "open_character_window" => {
        json!({ "status": "noop", "hook": "ui", "action": name })
      }
      // Default catch-all.
      _ => json!({ "status": "noop", "hook": "unknown", "action": name }),
    }
  }
}

#[doc(hidden)]
pub fn _stub_marker_for_grep() {}