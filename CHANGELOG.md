# Changelog

All notable changes to VoiceAssistant are documented here.

## [Unreleased] – 0.1.3 candidate

### Changed
- Aligned `.github/workflows/release.yml` and `ci/pinned-refs.env` to `forge@d3094dc2`, `nosql_orm@151eba67` and `forge-ci@28e9b4c` (preserving `v0.1.0`–`v0.1.2` pins).
- Shared `output-block` on Commands and compact headerless Home with pinned dock (`test` channel).

### Fixed
- Windows launcher (`packaging/launcher/voiceassistant.cmd`): replaced `%errorlevel%` inside the hub-mode `if (...)` block with `goto launch` so executable failure codes propagate properly.

## [0.1.2]
- Updated Forge pin for Android `HubConfig.api_url` handling.

## [0.1.0]
- First Forge-era release (`com.tcs.voiceassistant`).
