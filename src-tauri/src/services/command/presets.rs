use crate::models::{
  command::{Command, TriggerPhrase},
  voice_config::Language,
};

fn createProgrammaticCommand(
  id: &str,
  name: &str,
  englishPhrase: &str,
  russianPhrase: &str,
  target: &str,
) -> Command {
  Command {
    id: id.to_string(),
    name: name.to_string(),
    trigger_phrases: vec![
      TriggerPhrase {
        language: Language::English,
        phrase: englishPhrase.to_string(),
      },
      TriggerPhrase {
        language: Language::Russian,
        phrase: russianPhrase.to_string(),
      },
    ],
    target: target.to_string(),
    command_type: "programmatic".to_string(),
    enabled: true,
    is_programmatic: true,
  }
}

fn createEmotionCommand(
  id: &str,
  name: &str,
  englishPhrases: Vec<&str>,
  russianPhrase: &str,
  target: &str,
) -> Command {
  let mut trigger_phrases = englishPhrases
    .into_iter()
    .map(|phrase| TriggerPhrase {
      language: Language::English,
      phrase: phrase.to_string(),
    })
    .collect::<Vec<_>>();

  trigger_phrases.push(TriggerPhrase {
    language: Language::Russian,
    phrase: russianPhrase.to_string(),
  });

  Command {
    id: id.to_string(),
    name: name.to_string(),
    trigger_phrases,
    target: target.to_string(),
    command_type: "programmatic".to_string(),
    enabled: true,
    is_programmatic: true,
  }
}

fn createMusicCommand(
  id: &str,
  name: &str,
  englishPhrase: &str,
  russianPhrase: &str,
  target: &str,
) -> Command {
  Command {
    id: id.to_string(),
    name: name.to_string(),
    trigger_phrases: vec![
      TriggerPhrase {
        language: Language::English,
        phrase: englishPhrase.to_string(),
      },
      TriggerPhrase {
        language: Language::Russian,
        phrase: russianPhrase.to_string(),
      },
    ],
    target: target.to_string(),
    command_type: "music".to_string(),
    enabled: true,
    is_programmatic: true,
  }
}

pub fn getProgrammaticCommands() -> Vec<Command> {
  vec![
    createProgrammaticCommand(
      "programmatic-stop-listening",
      "Stop Listening",
      "stop listening",
      "остановить прослушивание",
      "stop_listening",
    ),
    createProgrammaticCommand(
      "programmatic-stop",
      "Stop (stop speech and AI)",
      "stop",
      "стоп",
      "stop_all",
    ),
    createProgrammaticCommand(
      "programmatic-switch-chat",
      "Switching to chat",
      "switching to chat",
      "переключиться в чат",
      "exit_chat",
    ),
    createProgrammaticCommand(
      "programmatic-switch-vlm-chat",
      "Switching to VLM chat",
      "switching to vision chat",
      "переключиться в зрительный чат",
      "switch_vlm_chat",
    ),
    createProgrammaticCommand(
      "programmatic-exit-chat",
      "Exit from chat",
      "exit from chat",
      "выйти из чата",
      "exit_chat",
    ),
    createProgrammaticCommand(
      "programmatic-exit-vlm-chat",
      "Exit from chat",
      "exit from vision chat",
      "выйти из зрительного чата",
      "exit_chat",
    ),
    createProgrammaticCommand(
      "programmatic-switch-to-vlm-mode",
      "Switch to Vision Mode",
      "switching to vision mode",
      "переключиться в режим зрения",
      "switch_to_vlm_mode",
    ),
    createProgrammaticCommand(
      "programmatic-switch-to-normal-mode",
      "Switch to Normal Mode",
      "switching to simple mode",
      "переключиться в простой режим",
      "switch_to_normal_mode",
    ),
    createProgrammaticCommand(
      "programmatic-show-character",
      "Show Character",
      "show yourself",
      "покажи себя",
      "show_character",
    ),
    createProgrammaticCommand(
      "programmatic-hide-character",
      "Hide Character",
      "hide yourself",
      "спрячься",
      "hide_character",
    ),
    createEmotionCommand(
      "programmatic-character-happy",
      "Character Happy Emotion",
      vec!["you make me happy", "show happiness"],
      "покажи радость",
      "emotion_happy",
    ),
    createEmotionCommand(
      "programmatic-character-sad",
      "Character Sad Emotion",
      vec!["show sadness"],
      "покажи грусть",
      "emotion_sad",
    ),
    createEmotionCommand(
      "programmatic-character-surprised",
      "Character Surprised Emotion",
      vec!["show surprise"],
      "покажи удивление",
      "emotion_surprised",
    ),
    createEmotionCommand(
      "programmatic-character-thinking",
      "Character Thinking Emotion",
      vec!["show thinking"],
      "покажи размышление",
      "emotion_thinking",
    ),
    createMusicCommand(
      "programmatic-music-play",
      "Play Music",
      "play ${message}",
      "включи ${message}",
      "music_play|${message}",
    ),
  ]
}
