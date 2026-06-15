use crate::helpers::platform_utils::Platform;
use crate::models::{
  command::{
    CommandTemplate, CommandTemplateExtended, PlaceholderDefinition, PlatformInfo, PlatformTarget,
    TriggerPhraseTemplate,
  },
  voice_config::Language,
};

pub fn get_all_command_templates() -> Vec<CommandTemplateExtended> {
  vec![
    create_programmatic_template(
      "programmatic-stop-listening",
      "Stop Listening",
      "Stop voice recognition and listening",
      "stop_listening",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "stop listening".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "остановить прослушивание".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-stop",
      "Stop All",
      "Stop speech output and AI processing",
      "stop_all",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "stop".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "стоп".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-switch-chat",
      "Switch to Chat",
      "Switch to chat mode",
      "exit_chat",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "switching to chat".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "переключиться в чат".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-switch-vlm-chat",
      "Switch to Vision Chat",
      "Switch to vision (VLM) chat mode",
      "switch_vlm_chat",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "switching to vision chat".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "переключиться в зрительный чат".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-exit-chat",
      "Exit from Chat",
      "Exit from current chat mode",
      "exit_chat",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "exit from chat".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "выйти из чата".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-switch-to-vlm-mode",
      "Switch to Vision Mode",
      "Switch to vision mode",
      "switch_to_vlm_mode",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "switching to vision mode".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "переключиться в режим зрения".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-switch-to-normal-mode",
      "Switch to Normal Mode",
      "Switch to normal (non-vision) mode",
      "switch_to_normal_mode",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "switching to simple mode".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "переключиться в простой режим".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-show-character",
      "Show Character",
      "Show the character on screen",
      "show_character",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "show yourself".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "покажи себя".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-hide-character",
      "Hide Character",
      "Hide the character from screen",
      "hide_character",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "hide yourself".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "спрячься".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-character-happy",
      "Character Happy Emotion",
      "Make character show happiness",
      "emotion_happy",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "you make me happy".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "show happiness".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "покажи радость".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-character-sad",
      "Character Sad Emotion",
      "Make character show sadness",
      "emotion_sad",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "show sadness".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "покажи грусть".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-character-surprised",
      "Character Surprised Emotion",
      "Make character show surprise",
      "emotion_surprised",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "show surprise".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "покажи удивление".to_string(),
        },
      ],
      vec![],
    ),
    create_programmatic_template(
      "programmatic-character-thinking",
      "Character Thinking Emotion",
      "Make character show thinking",
      "emotion_thinking",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "show thinking".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "покажи размышление".to_string(),
        },
      ],
      vec![],
    ),
    create_template_with_placeholder(
      "programmatic-music-play",
      "Play Music",
      "Play a music track",
      "music_play|${message}",
      "music",
      vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "play ${message}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "включи ${message}".to_string(),
        },
      ],
      PlaceholderDefinition {
        name: "message".to_string(),
        display_name: "Song name".to_string(),
        description: "Name of the song or artist to play".to_string(),
      },
    ),
    create_open_application_template(),
    create_close_application_template(),
    create_run_command_template(),
  ]
}

fn create_programmatic_template(
  id: &str,
  name: &str,
  description: &str,
  target: &str,
  trigger_phrases: Vec<TriggerPhraseTemplate>,
  _placeholders: Vec<PlaceholderDefinition>,
) -> CommandTemplateExtended {
  CommandTemplateExtended {
    template: CommandTemplate {
      id: id.to_string(),
      name: name.to_string(),
      description: description.to_string(),
      command_type: "programmatic".to_string(),
      platform_target: PlatformTarget {
        windows: target.to_string(),
        linux: target.to_string(),
        macos: target.to_string(),
        android: Some(target.to_string()),
        ios: Some(target.to_string()),
      },
      trigger_phrases,
    },
    placeholders: vec![],
    is_programmatic: true,
  }
}

fn create_template_with_placeholder(
  id: &str,
  name: &str,
  description: &str,
  target: &str,
  command_type: &str,
  trigger_phrases: Vec<TriggerPhraseTemplate>,
  placeholder: PlaceholderDefinition,
) -> CommandTemplateExtended {
  CommandTemplateExtended {
    template: CommandTemplate {
      id: id.to_string(),
      name: name.to_string(),
      description: description.to_string(),
      command_type: command_type.to_string(),
      platform_target: PlatformTarget {
        windows: target.to_string(),
        linux: target.to_string(),
        macos: target.to_string(),
        android: None,
        ios: None,
      },
      trigger_phrases,
    },
    placeholders: vec![placeholder],
    is_programmatic: true,
  }
}

fn create_open_application_template() -> CommandTemplateExtended {
  CommandTemplateExtended {
    template: CommandTemplate {
      id: "template-open-application".to_string(),
      name: "Open Application".to_string(),
      description: "Open an application on your device".to_string(),
      command_type: "open".to_string(),
      platform_target: PlatformTarget {
        windows: "start ${app}".to_string(),
        linux: "${app}".to_string(),
        macos: "open ${app}".to_string(),
        android: Some("am start -n ${app}".to_string()),
        ios: Some("open ${app}".to_string()),
      },
      trigger_phrases: vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "open ${app}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "открой ${app}".to_string(),
        },
      ],
    },
    placeholders: vec![PlaceholderDefinition {
      name: "app".to_string(),
      display_name: "Application name".to_string(),
      description: "Name of the application to open".to_string(),
    }],
    is_programmatic: false,
  }
}

fn create_close_application_template() -> CommandTemplateExtended {
  CommandTemplateExtended {
    template: CommandTemplate {
      id: "template-close-application".to_string(),
      name: "Close Application".to_string(),
      description: "Close a running application".to_string(),
      command_type: "close".to_string(),
      platform_target: PlatformTarget {
        windows: "taskkill /IM ${app} /F".to_string(),
        linux: "pkill -f ${app}".to_string(),
        macos: "pkill -f ${app}".to_string(),
        android: Some("am force-stop ${app}".to_string()),
        ios: None,
      },
      trigger_phrases: vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "close ${app}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "quit ${app}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "закрой ${app}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "выключи ${app}".to_string(),
        },
      ],
    },
    placeholders: vec![PlaceholderDefinition {
      name: "app".to_string(),
      display_name: "Application name".to_string(),
      description: "Name of the application to close".to_string(),
    }],
    is_programmatic: false,
  }
}

fn create_run_command_template() -> CommandTemplateExtended {
  CommandTemplateExtended {
    template: CommandTemplate {
      id: "template-run-command".to_string(),
      name: "Run Command".to_string(),
      description: "Execute a shell command".to_string(),
      command_type: "other".to_string(),
      platform_target: PlatformTarget {
        windows: "cmd /C ${command}".to_string(),
        linux: "sh -c ${command}".to_string(),
        macos: "sh -c ${command}".to_string(),
        android: Some("sh -c ${command}".to_string()),
        ios: Some("sh -c ${command}".to_string()),
      },
      trigger_phrases: vec![
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "run ${command}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::English,
          phrase_template: "execute ${command}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "выполни ${command}".to_string(),
        },
        TriggerPhraseTemplate {
          language: Language::Russian,
          phrase_template: "запусти ${command}".to_string(),
        },
      ],
    },
    placeholders: vec![PlaceholderDefinition {
      name: "command".to_string(),
      display_name: "Command".to_string(),
      description: "Shell command to execute".to_string(),
    }],
    is_programmatic: false,
  }
}

pub fn get_platform_info() -> PlatformInfo {
  let platform = Platform::current();
  let os = match platform {
    Platform::Windows => "windows",
    Platform::Linux => "linux",
    Platform::MacOS => "macos",
    Platform::Android => "android",
    Platform::IOS => "ios",
  };
  let is_mobile = platform.is_mobile();

  PlatformInfo {
    os: os.to_string(),
    is_mobile,
  }
}
