# Voice Assistant

A local voice assistant with real text-to-speech, speech-to-text and vision-model chat.

Bundle id: `com.tcs.voiceassistant` · Default platforms: Linux, Windows, Android (macOS opt-in) · **0.1.3 candidate** (`forge@d3094dc2`, `forge-ci@28e9b4c`)

## Features

- Text-to-speech with espeak-ng (writes WAV audio)
- Speech-to-text with whisper-cli
- Vision-language chat against a local Ollama server
- Voice command execution with a language gate
- Commands screen, command editor, conversation and execution logs

The engines run locally and need their tools installed: `espeak-ng`,
`whisper-cli` and a running Ollama at `localhost:11434` for the model features.
The app has four screens - Home, Commands, Manage Command and Logs - plus the
shared Appearance page.

## Install

- **KomiStore** - <https://komistore.app/>
- **GitHub Releases** - download the asset for your platform from this repository's Releases page.

## Build from source

Voice Assistant is a Forge thin shell: the crate holds no application logic,
it only calls `forge::start("com.tcs.voiceassistant")`. Building it needs the
`forge` and `nosql_orm` checkouts beside it (private repositories; CI checks
them out with the organization's `FORGE_CHECKOUT_TOKEN`).

From the Forge workspace root:

```bash
cargo run -p voiceassistant
cargo run -p forge-runner -- com.tcs.voiceassistant
```

## License

MIT - see [LICENSE](LICENSE).
