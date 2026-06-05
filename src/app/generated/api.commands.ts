// Auto-generated API commands - snake_case
export const API_COMMANDS = {
  voice: {
    start_recognition: "start_voice_recognition",
    start_application_only: "start_application_only_recognition",
    stop_recognition: "stop_voice_recognition",
  },
  command: {
    save: "save_commands",
    load: "load_commands",
    get_platform: "get_current_platform",
    get_templates: "get_command_templates",
  },
  settings: {
    load: "load_settings",
    save: "save_settings",
    get_ollama_models: "get_ollama_available_models",
    get_vosk_status: "get_vosk_model_status",
    download_vosk: "download_vosk_model",
    validate_path: "validate_model_path",
    open_folder: "open_folder_dialog",
    open_file: "open_file_dialog",
    get_device_type: "get_device_type",
  },
  stt: {
    start: "start_tauri_stt_recognition",
    stop: "stop_tauri_stt_recognition",
    get_devices: "get_input_devices",
  },
  vlm: {
    list_windows: "list_windows",
    process: "process_vlm_request",
    start: "start_vlm_recognition",
    stop: "stop_vlm_recognition",
  },
} as const;
