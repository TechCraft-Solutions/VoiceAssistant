# VoiceAssistant Refactoring Plan

## Project Overview
VoiceAssistant is a Tauri v2 desktop application with a Rust backend and Angular v22 frontend. The application provides voice-controlled command execution, AI chat capabilities, VLM (Vision Language Model) integration, and music playback functionality.

---

## 1. DEAD CODE TO REMOVE

### Rust Backend

| File | Lines | Reason | Remove Action |
|------|-------|--------|---------------|
| `src-tauri/src/services/voice_common/base.rs` | 1-104 | **ENTIRE FILE DEAD** - `VoiceServiceBase` struct and `BaseVoiceService` trait defined but NEVER used anywhere. `VoiceService` and `VlmVoiceService` implement their own state management directly. | **DELETE entire file** |
| `src-tauri/src/services/voice_common/mod.rs` | 50-145 | `ProgrammaticCommands` struct - methods `execute_voice_command` and `execute_vlm_command` never called externally. Logic is duplicated inline in `vlm_voice/chat_handler.rs:36-88`. | Remove `ProgrammaticCommands` impl block |
| `src-tauri/src/services/voice/text_handler.rs` | 1-106 | `handle_recognized_text` function - actual logic is in `voice/service.rs`. This file shadows the real implementation. | Merge into `voice/service.rs` and DELETE |
| `src-tauri/src/services/voice/chat_handler.rs` | 1-120 | `process_chat_mode` function - duplicated in `vlm_voice/chat_handler.rs`. | Consolidate into shared helper |
| `src-tauri/src/services/voice/search_handler.rs` | 1-80 | `process_search_mode` - only called from `voice/service.rs` but simple enough to inline. | Inline into `voice/service.rs` and DELETE |
| `src-tauri/src/services/vlm_voice/text_handler.rs` | 1-61 | `handle_recognized_text` for VLM - identical structure to `voice/text_handler.rs`. | DELETE - consolidation with voice |
| `src-tauri/src/services/vlm_voice/chat_handler.rs` | 1-120 | `process_vlm_chat_mode` - nearly identical to `voice/chat_handler.rs`. | Consolidate |
| `src-tauri/src/services/command/types.rs` | 1-50 | `CommandRepository`, `CommandValidator` traits - only `CommandExecutor` is used meaningfully. | Simplify to just `CommandExecutor` |
| `src-tauri/src/services/command/presets.rs` | 1-200 | Preset command definitions - only used by `templates.rs` which already has inline templates. | Merge into `templates.rs` and DELETE |
| `src-tauri/src/helpers/screenshot.helper.rs` | 1-100 | `ScreenshotHelper` - only `take_screenshot` method called once in `vlm_google_gemini.service.rs`. | Inline into VLM service |
| `src-tauri/src/helpers/audio_utils.rs` | 1-100 | `select_preferred_audio_config` duplicated in `audio_capture.helper.rs` and `audio_loopback.helper.rs`. | Move to single location |
| `src-tauri/src/routes/macros.rs` | 1-30 | Only one macro `!simple_response` used once - could be inlined. | Inline and DELETE |

### Rust - `#[allow(dead_code)]` annotations

| File | Line | Item | Reason |
|------|------|------|--------|
| `src-tauri/src/models/ai_config.model.rs` | 44 | `ApiKeyConfigTrait` trait | Marked dead_code but may be intentional for future use |
| `src-tauri/src/services/google_stt.service.rs` | 17 | `confidence` field | Marked dead_code - confidence not used |

### Frontend

| File | Lines | Reason | Remove Action |
|------|-------|--------|---------------|
| `src/app/components/button/button.component.ts` | 1-30 | `ButtonComponent` - used once. Can use native `<button>` with Tailwind. | Replace usage and DELETE |
| `src/app/components/card/card.component.ts` | 1-30 | `CardComponent` - used in 3 places. Can use `<div>` with Tailwind. | Replace usage and DELETE |
| `src/app/components/list-item/list-item.component.ts` | 1-30 | `ListItemComponent` - used once in `command-list.component.html`. | Inline into parent and DELETE |
| `src/app/components/ui/*` | Multiple | UI components (`tabs`, `select`, `button`, `input`, `toggle`, `badge`, `accordion`) - Angular Material equivalents exist. | Replace with Material components |
| `src/app/components/notification/notification.component.ts` | 1-50 | Can use Angular Material Snackbar instead. | Replace with Material Snackbar |
| `src/app/components/bottom-nav/bottom-nav.component.ts` | 1-50 | Only used in `app.html` - simple enough to inline. | Inline into app component |
| `src/app/components/api-key-input/api-key-input.component.ts` | 1-80 | Only used in settings view - can use Material input. | Replace with Material input |
| `src/app/components/search-input/search-input.component.ts` | 1-50 | Used once - simple wrapper. | Inline into parent |
| `src/app/components/confirm-dialog/confirm-dialog.component.ts` | 1-50 | Can use Angular Material Dialog. | Replace with Material Dialog |
| `src/app/services/chat.service.ts` | 1-100 | `ChatService` - empty service, chat is in `UnifiedStorageService`. | DELETE |
| `src/app/services/debug.service.ts` | 1-50 | Only wraps invoke calls - can inline. | Inline into callers |
| `src/app/stores/voice.store.ts` | 1-46 | `VoiceStore` duplicates state in `VoiceService`. Only `isListening` is used. | Remove, use `VoiceService.isListening` |

---

## 2. UNUSED DEPENDENCIES TO REMOVE

### Cargo.toml

| Crate | Version | Reason | Proof |
|-------|---------|--------|-------|
| `uuid` | 1.18.1 | **NOT FOUND** in any Rust source file | `grep -r "uuid" src-tauri/src/` returns nothing |
| `sysinfo` | 0.37.2 | **NOT FOUND** in any Rust source file | `grep -r "sysinfo" src-tauri/src/` returns nothing |
| `lazy_static` | 1.4 | Replaced by Rust's `OnceLock` and `std::sync::LazyLock` (1.80+) | Consider replacing |
| `image` | 0.25 | Only used in `vlm_google_gemini.service.rs` for base64 image handling | Could inline small helper |
| `regex` | 1.10 | Only used in `phrase_matching.helper.rs` | Could use simple contains |
| `chrono` | 0.4 | Only used for timestamps in logging | Could use `std::time::SystemTime` |
| `zip` | 2.2 | Only used for downloading Vosk models | Could use simpler approach |
| `urlencoding` | 2.1 | Only used in `search.service.rs:102` | Could use `percent-encoding` |
| `dotenv` | 0.15 | Only used in `lib.rs` | Could use Tauri's built-in env handling |
| `ts-rs` | 12.0.1 | TypeScript bindings - verify if frontend uses generated types | If not, remove |

### package.json

| Package | Version | Reason | Proof |
|---------|---------|--------|-------|
| `three` | ^0.184.0 | Only used in character view - verify if 3D rendering is used | Check for `THREE` imports |
| `@types/three` | ^0.184.1 | Only needed if Three.js is used | Check for `THREE` imports |
| `uuid` | ^14.0.0 | Frontend can use `crypto.randomUUID()` | `grep -r "uuid" src/app/` |

---

## 3. DUPLICATED CODE TO CONSOLIDATE

### Pattern 1: Window Helper Functions

| Function | Location | Issue |
|----------|----------|-------|
| `select_best_window<T: AsRef<str>>` | `window/mod.rs:31-41` | Works on tuples `(u32, T)` |
| `select_best_window_info` | `window/mod.rs:43-59` | Works on `WindowInfo` structs |

**Solution:** Create single generic `select_best_window(windows: Vec<WindowInfo>) -> Option<WindowInfo>`

### Pattern 2: Voice/VLM Service Duplication

**`services/voice/` and `services/vlm_voice/` have nearly identical structure:**
```
voice/
  ├── text_handler.rs    (106 lines)
  ├── chat_handler.rs   (120 lines)
  ├── audio_processor.rs
  └── service.rs

vlm_voice/
  ├── text_handler.rs    (61 lines)
  ├── chat_handler.rs    (120 lines)
  ├── audio_processor.rs
  └── service.rs
```

**Duplicated logic:**
- `check_wake_word` exists in both `voice_common/mod.rs` and inline in services
- `extract_command_after_wake_word` exists in multiple places

**Solution:** 
1. Ensure `VoiceCommon::check_wake_word` is the single source of truth
2. Consolidate text handlers into shared module
3. Merge `ProgrammaticCommands` handling (currently duplicated in `vlm_voice/chat_handler.rs:36-88`)

### Pattern 3: Audio Context Initialization

| File | Lines | Issue |
|------|-------|-------|
| `audio-base.service.ts` | 45-83 | `initializeAudioContextBase()` - 39 lines |
| `audio-playback.service.ts` | 18-42 | `initializeAudioContext()` - 25 lines, nearly identical |

**Solution:** Single initialization method in base class.

### Pattern 4: Settings Handler Registry

**File:** `settings_handler.rs` - 673 lines with 26 settings keys

**Problem:** All handlers crammed into one file with massive match statement.

**Solution:** Break into per-domain handlers (theme, audio, voice, AI, VLM).

---

## 4. ARCHITECTURAL IMPROVEMENTS

### Issue 1: State Management

- **File:** `lib.rs:60-110`
- **Problem:** 8 separate state structs could be simplified
- **Suggestion:** Consider `DashMap` for cross-service state sharing

### Issue 2: Service Initialization

- **File:** `lib.rs:130-337`
- **Problem:** Complex initialization with multiple `Arc::new(TokioMutex::new(...))` patterns
- **Suggestion:** Builder pattern or dependency injection container

### Issue 3: Async Runtime Issue

- **File:** `lib.rs:210-244`
- **Problem:** `VoiceService::start_recognition` spawns new tokio runtime - anti-pattern
- **Suggestion:** Use existing tauri async runtime

### Issue 4: Logger Clone Overhead

- **Problem:** `Logger` is cloned constantly
- **Suggestion:** Use `Arc<Logger>` internally to reduce clone costs

### Issue 5: Type Safety (`any` - 33 occurrences)

| File | Count |
|------|-------|
| `api.service.ts` | 6 |
| `settings.service.ts` | 3 |
| `voice.service.ts` | 3 |
| `window.service.ts` | 4 |
| AI provider files | multiple |

---

## 5. STEP-BY-STEP REFACTORING GUIDE

### Phase 1: Cleanup (Week 1)

1. **Delete dead voice_common files:**
   ```bash
   rm src-tauri/src/services/voice_common/base.rs
   # Edit: src-tauri/src/services/voice_common/mod.rs
   # Remove: ProgrammaticCommands impl block (lines 50-145)
   # Keep: VoiceCommon struct and its methods (check_wake_word, etc.)
   ```

2. **Delete duplicate voice handlers:**
   ```bash
   rm src-tauri/src/services/voice/text_handler.rs
   rm src-tauri/src/services/voice/search_handler.rs
   rm src-tauri/src/services/vlm_voice/text_handler.rs
   ```

3. **Delete unused UI components:**
   ```bash
   rm -r src/app/components/button/
   rm -r src/app/components/card/
   rm -r src/app/components/list-item/
   rm -r src/app/components/notification/
   rm -r src/app/components/bottom-nav/
   rm -r src/app/components/api-key-input/
   rm -r src/app/components/search-input/
   rm -r src/app/components/confirm-dialog/
   ```

4. **Delete empty services:**
   ```bash
   rm src/app/services/chat.service.ts
   # Edit: src/app/stores/voice.store.ts - remove or inline into VoiceService
   ```

5. **Remove unused Cargo dependencies:**
   ```bash
   # Edit: src-tauri/Cargo.toml
   # Remove: uuid, sysinfo, lazy_static, urlencoding
   ```

6. **Verify compilation:**
   ```bash
   cargo check --manifest-path src-tauri/Cargo.toml
   ```

### Phase 2: Deduplication (Week 2)

1. **Consolidate wake word logic:**
   - Ensure `VoiceCommon::check_wake_word` is single source
   - Update `voice/service.rs` and `vlm_voice/service.rs` to use it
   - Remove inline duplicates

2. **Consolidate window helpers:**
   ```rust
   // In window/mod.rs - merge into single generic function
   pub fn select_best_window(windows: Vec<WindowInfo>) -> Option<WindowInfo>
   ```

3. **Consolidate programmatic command handling:**
   - Use `ProgrammaticCommands` consistently in both voice and vlm_voice
   - Remove inline duplicate in `vlm_voice/chat_handler.rs:36-88`

4. **Merge command presets into templates:**
   ```bash
   # Edit: src-tauri/src/services/command/templates.rs
   # Incorporate presets.rs content
   rm src-tauri/src/services/command/presets.rs
   ```

5. **Split settings_handler.rs:**
   - Create `settings/theme_handler.rs`
   - Create `settings/audio_handler.rs`
   - Create `settings/voice_handler.rs`
   - Create `settings/ai_handler.rs`

### Phase 3: Architecture (Week 3)

1. **Simplify state management:**
   - Review `lib.rs:60-110` state structs
   - Consider `DashMap` for dynamic entries
   - Use builder pattern for service initialization

2. **Fix async runtime issue:**
   ```rust
   // Remove tokio::runtime::Builder from voice/service.rs
   // Use existing tauri async runtime
   ```

3. **Add Arc<Logger> internally:**
   - Reduce logger clone overhead

4. **Fix `any` type usage:**
   - Create proper interfaces for API responses
   - Start with critical files (`api.service.ts`)

5. **Frontend store consolidation:**
   - Merge `VoiceStore` into `VoiceService`
   - Remove redundant signal stores

---

## 6. VERIFICATION COMMANDS

```bash
# Phase 1 Verification
cargo check --manifest-path src-tauri/Cargo.toml
bun run ng lint

# Phase 2 Verification
cargo test --manifest-path src-tauri/Cargo.toml
bun run ng serve --open

# Phase 3 Verification
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
bun run tauri:build
```

---

## 7. RISK ASSESSMENT

| Change | Risk Level | Mitigation |
|--------|------------|------------|
| Delete `voice_common/base.rs` | **HIGH** | May be imported transitively - verify: `grep -r "voice_common" src-tauri/src/` |
| Delete UI components | **MEDIUM** | Search templates first - `grep -r "ButtonComponent" src/app/` |
| Remove `uuid`, `sysinfo` crates | **LOW** | Not used in codebase - verified by grep |
| Consolidate voice/VLM handlers | **HIGH** | Test both voice and VLM paths thoroughly |
| Split `settings_handler.rs` | **HIGH** | All settings depend on this - test saving/loading |
| Fix async runtime | **HIGH** | Audio processing isolation may be intentional |
| Merge frontend stores | **MEDIUM** | Update all signal consumers |