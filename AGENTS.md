# AGENTS.md - Development Guide for VoiceAssistant

This document serves as the primary source of truth for agentic coding agents operating within the VoiceAssistant repository. It outlines the project structure, coding standards, and operational commands to ensure consistency across the Tauri (Rust) backend and Angular frontend.

## 1. Project Overview

| Property | Value |
|----------|-------|
| **Framework** | Tauri v2.11 |
| **Backend** | Rust |
| **Frontend** | Angular v22.0.0 |
| **Package Manager** | bun |
| **Database** | nosql_orm (JSON provider) |
| **Key Plugins** | tauri-plugin-opener, tauri-plugin-dialog, tauri-plugin-fs, tauri-plugin-stt, tauri-plugin-mcp-bridge |
| **Optional Features** | vosk (speech recognition), tts (text-to-speech) |

### Development Commands

- **Start Dev Environment:** `bun run tauri:dev` (Runs both Angular and Tauri in dev mode)
- **Start Angular Only:** `bun run start` (available at http://localhost:1420)

### Build Commands (CORRECT)

- **Rust Check:** `cargo check --manifest-path src-tauri/Cargo.toml` (NEVER cargo build for verification)
- **Rust Build:** `cargo build --manifest-path src-tauri/Cargo.toml` (only for actual builds)
- **Rust Build Release:** `cargo build --release --manifest-path src-tauri/Cargo.toml`
- **Build Application:** `bun run tauri:build`
- **Build Angular Only:** `bun run build`
- **Build Fast (no bundle):** `bun run tauri:build:fast`

### Verification Commands

- **Rust Check:** `cargo check --manifest-path src-tauri/Cargo.toml`
- **Rust Lint:** `cargo clippy --manifest-path src-tauri/Cargo.toml`
- **Rust Test (All):** `cargo test --manifest-path src-tauri/Cargo.toml`

---

## 2. Backend (Rust) Standards

Located in `src-tauri/src/`.

### Directory Structure

```
src-tauri/src/
├── commands/          # Tauri command handlers
├── constants.rs       # Application constants
├── entities/          # Entity definitions (nosql_orm)
├── errors/            # Error types (AppError)
├── models/            # Data structures (Response, Status, etc.)
├── repositories/      # Data access layer
├── services/          # Business logic
├── traits/            # Trait definitions
├── utils/             # Utilities
├── main.rs            # Entry point
└── lib.rs             # Library root with run()
```

### Naming Conventions

- **Files:** `<kebab-case-base-name>.<singular-folder-derivative>.rs`
  - Example: `models/user.model.rs`, `services/auth.service.rs`
- **Structs/Traits:** PascalCase with singular suffix
  - Example: `UserModel`, `AuthService`
- **Struct Fields:** **camelCase** (required for Angular frontend consistency)
  - Example: `userName`, `createdAt`
- **Functions/Variables:** **snake_case**
  - Example: `calculate_total`, `user_name`
- **Re-exports:** Use `mod.rs` in each directory for public re-exports

### Coding Practices

- **SOLID Principles:** Single Responsibility and Dependency Inversion
- **Error Handling:** Use `Result` and `Option`. Propagate errors with `?` operator
- **Concurrency:** Use `async` commands for Tauri IPC
- **Indentation:** 2 spaces

---

## 3. Response System - CRITICAL

All Tauri commands MUST return `Result<Response<T>, String>` where `Response<T>` is the standardized response wrapper.

### Return Type

```rust
Result<Response<T>, String>
```

### Response<T> Structure

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Response<T = Value> {
    pub status: Status,
    pub message: String,
    pub data: T,
}
```

### Response::success(message, data)

Used for successful operations that return data:

```rust
Response::success("Operation completed", data)
// Returns: { status: "success", message: "Operation completed", data: {...} }
```

### Response::error(status, message)

Used for error conditions:

```rust
Response::error(Status::NotFound, "User not found")
Response::error(Status::ValidationError, "Invalid input")
Response::error(Status::Error, "Something went wrong")
```

### Status Enum Variants

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Success,       // Generic success
    Info,          // Informational
    Warning,       // Warning condition
    Error,         // Generic error
    Created,       // Resource created successfully
    Updated,       // Resource updated successfully
    Deleted,       // Resource deleted successfully
    ValidationError, // Input validation failed
    NotFound,      // Resource not found
    Unauthorized,  // Authentication required
    Forbidden,     // Permission denied
}
```

### Convenience Methods on ResponseModel

```rust
ResponseModel::created(data)           // status: Created
ResponseModel::updated(data)           // status: Updated
ResponseModel::deleted(data)           // status: Deleted
ResponseModel::validation_error(msg)   // status: ValidationError
ResponseModel::not_found(entity)       // status: NotFound
ResponseModel::unauthorized()          // status: Unauthorized
ResponseModel::forbidden()             // status: Forbidden
```

### Example Command Implementation

```rust
#[tauri::command]
pub async fn get_command(
    id: String,
    state: tauri::State<'_, Arc<AppState>>,
) -> Result<Response<Command>, String> {
    let service = &state.command_service;
    match service.find_by_id(&id).await {
        Ok(Some(cmd)) => Ok(Response::success("Command found", cmd)),
        Ok(None) => Ok(Response::not_found("Command")),
        Err(e) => Err(e.to_string()),
    }
}
```

### Error Handling Pattern

VoiceAssistant uses `thiserror` for error handling with `AppError` enum:

```rust
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Cache error: {0}")]
    Cache(String),
    #[error("Lock error: {0}")]
    Lock(String),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Command error: {0}")]
    Command(String),
    #[error("Voice error: {0}")]
    Voice(String),
    // ... more variants
}
```

---

## 4. Command Structure

VoiceAssistant uses **manual command implementations** (no CRUD macros) for fine-grained control over command behavior.

### Manual Command Pattern

```rust
#[tauri::command(rename_all = "snake_case")]
pub async fn get_command(
    id: String,
    state: tauri::State<'_, Arc<AppState>>,
) -> Result<Response<serde_json::Value>, String> {
    let service = &state.command_service;
    let result = service
        .find_by_id(&id)
        .await
        .map_err(|e| e.to_string())?;
    match result {
        Some(data) => Ok(Response::success("Found", data)),
        None => Ok(Response::not_found("Command")),
    }
}
```

### Command Files

Located in `src-tauri/src/commands/`:
- `command.command.rs` - Voice command management
- `settings.command.rs` - Settings management
- `voice.command.rs` - Voice/TTS operations
- `vlm.command.rs` - Vision Language Model operations
- `log.command.rs` - Logging operations
- `character_window.command.rs` - Character window management
- `crud_command.rs` - Generic CRUD execution

### CRUD Command

```rust
// commands/crud_command.rs
#[tauri::command]
pub async fn crud_execute(
    operation: String,
    entity: String,
    id: Option<String>,
    data: Option<serde_json::Value>,
    filter: Option<serde_json::Value>,
    state: tauri::State<'_, Arc<AppState>>,
) -> Result<Response<serde_json::Value>, String> {
    // Handles: get, get_all, create, update, patch, delete, count, exists
}
```

---

## 5. Frontend (Angular) Standards

Located in `src/app/`.

### Directory Structure

```
src/app/
├── api/                    # API service wrappers (TauriApiService)
├── components/             # Reusable UI components
├── core/                  # Core services and guards
├── entities/              # TypeScript interfaces (Response, entities)
├── features/              # Feature modules
├── mixins/               # Angular mixins
├── pages/                 # Page-level components
├── services/              # Business logic services
│   ├── crud.service.ts           # CRUD operations
│   ├── base-crud.service.ts      # Base CRUD service
│   ├── command.service.ts        # Voice commands
│   ├── settings.service.ts        # Settings management
│   ├── vlm.service.ts            # Vision Language Model
│   └── voice.service.ts          # Voice/TTS operations
├── shared/               # Shared utilities
└── store/                # State management
```

### Naming Conventions

- **Files:** `<kebab-case-base-name>.<singular-folder-derivative>.ts`
- **Classes:** PascalCase with singular suffix (e.g., `UserComponent`, `AuthService`)

### Component Structure

- **Subfolders:** Every component SHOULD have its own subfolder: `components/<base-name>/`
- **Separation:** Logic in `<base-name>.component.ts`, template in `<base-name>.component.html`
- **Inline templates are prohibited**

### Coding Practices

- **Modern Angular:** Use Signals (`signal`, `computed`, `effect`) and new Control Flow (`@if`, `@for`, `@switch`)
- **Standalone:** All components should be standalone
- **Type Safety:** Avoid `any`. Use interfaces for all API responses
- **Reactivity:** Use RxJS operators for complex async logic, convert to Signals at component level

### TauriApiService

VoiceAssistant uses `TauriApiService` for direct Tauri invoke calls:

```typescript
// api/tauri-api.service.ts
@Injectable({ providedIn: 'root' })
export class TauriApiService {
  async invoke<T>(
    command: string,
    args?: Record<string, unknown>,
    options?: InvokeOptions
  ): Promise<T> { ... }
}

interface InvokeOptions {
  timeoutMs?: number;
  suppressError?: boolean;
}
```

### CrudService

High-level CRUD operations via `crud_execute` command:

```typescript
// services/crud.service.ts
@Injectable({ providedIn: 'root' })
export class CrudService {
  constructor(private api: TauriApiService) {}

  async execute<T>(operation: string, entity: string, params?: CrudParams): Promise<T>
  async get<T>(entity: string, id: string): Promise<T>
  async getAll<T>(entity: string, filter?: unknown): Promise<T[]>
  async create<T>(entity: string, data: unknown): Promise<T>
  async update<T>(entity: string, id: string, data: unknown): Promise<T>
  async patch<T>(entity: string, id: string, data: unknown): Promise<T>
  async delete(entity: string, id: string): Promise<void>
}

interface CrudParams {
  id?: string;
  data?: unknown;
  filter?: unknown;
}
```

### Response Model

```typescript
// entities/response.model.ts
export type ResponseStatus =
  | 'success' | 'info' | 'warning' | 'error'
  | 'created' | 'updated' | 'deleted'
  | 'validationError' | 'notFound' | 'unauthorized' | 'forbidden';

export interface Response<T = unknown> {
  status: ResponseStatus;
  message: string;
  data: T;
}

export function isSuccess<T>(r: Response<T>): boolean {
  return ['success', 'created', 'updated', 'deleted'].includes(r.status);
}

export function getData<T>(response: Response<unknown>): T | null {
  return response.data as T ?? null;
}
```

---

## 6. tauri-mcp Tool Usage (CRITICAL)

**CONNECTING TO RUNNING APPS ONLY**:
- `tauri-mcp_driver_session`: Connect to ALREADY RUNNING Tauri app
- **NEVER** kill a Tauri process with this tool
- **NEVER** try to start/run the app - frontend won't be running
- The app must be started separately (e.g., by user or another process)
- After connecting, you can use `tauri-mcp_webview_*` and `tauri-mcp_ipc_*` tools

**Workflow**:
1. User starts the Tauri app separately (`bun run tauri:dev` or similar)
2. Agent connects via `tauri-mcp_driver_session` with action: "start"
3. Agent uses webview/ipc tools to interact
4. **NEVER** use driver_session to stop/kill the app process

**Available Tools**:
- `tauri-mcp_driver_session` - Connect to running app (action: "start")
- `tauri-mcp_webview_dom_snapshot` - Get UI structure
- `tauri-mcp_webview_find_element` - Find elements
- `tauri-mcp_webview_interact` - Click, type, scroll
- `tauri-mcp_ipc_execute_command` - Call Rust backend commands
- `tauri-mcp_ipc_monitor` - Monitor IPC calls
- `tauri-mcp_manage_window` - Window management

VoiceAssistant uses the `tauri-plugin-mcp-bridge` for the Model Context Protocol (MCP). This enables AI agents to interact with the running Tauri application.

### Driver Session

Connect to a running Tauri app:

```json
{
  "action": "start",
  "host": "localhost",
  "port": 9223,
  "appIdentifier": "com.voiceassistant.app"
}
```

### Available Tools

#### webview_* Tools

- `tauri-mcp_webview_find_element`: Find DOM elements by CSS selector, XPath, or text
- `tauri-mcp_webview_interact`: Click, scroll, swipe, type in webview
- `tauri-mcp_webview_screenshot`: Capture screenshot of webview
- `tauri-mcp_webview_dom_snapshot`: Get accessibility or structure snapshot
- `tauri-mcp_webview_execute_js`: Execute JavaScript in webview context
- `tauri-mcp_webview_wait_for`: Wait for elements, text, or events

#### ipc_* Tools

- `tauri-mcp_ipc_execute_command`: Invoke Rust backend commands directly
- `tauri-mcp_ipc_monitor`: Monitor IPC invoke calls and responses
- `tauri-mcp_ipc_get_captured`: Get captured IPC traffic
- `tauri-mcp_ipc_emit_event`: Emit Tauri events to the backend

### Example Usage

```javascript
// Find element and interact
tauri_mcp_webview_find_element({ selector: '#command-input' })
tauri_mcp_webview_interact({ action: 'type', selector: '#command-input', text: 'hello' })

// Execute backend command
tauri_mcp_ipc_execute_command({
  command: 'crud_execute',
  args: { operation: 'get', entity: 'command', id: '123' }
})
```

---

## 7. Project-Specific Patterns

### State Management

`AppState` is managed via Tauri's State system:

```rust
pub struct AppState {
    pub data: Arc<AppData>,
    pub command_service: CommandService,
    pub settings_service: SettingsService,
    pub voice_service: VoiceService,
    // ... other services
}
```

### Speech-to-Text (STT)

VoiceAssistant uses `tauri-plugin-stt` for speech recognition. Commands like `tauri-stt.command.rs` handle STT operations.

### VLM (Vision Language Model)

VLM integration for image-based AI interactions via `vlm.service.ts` and `vlm.command.rs`.

### Thread-Safe Error Handling

Uses `MutexResult` trait for thread-safe lock handling:

```rust
pub trait MutexResult<T> {
    fn lock_result(&self) -> Result<MutexGuard<'_, T>, AppError>;
}

impl<T> MutexResult<T> for Arc<Mutex<T>> {
    fn lock_result(&self) -> Result<MutexGuard<'_, T>, AppError> {
        self.lock().map_err(|_| AppError::Lock("mutex lock failed".into()))
    }
}
```

### Platform-Specific

Linux audio dependencies:
```toml
[target.'cfg(target_os = "linux")'.dependencies]
libpulse-binding = "2.0"
libpulse-simple-binding = "2.0"
```

Windows audio dependencies:
```toml
[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.52", features = ["Win32_Media_Audio", "Win32_System_Com"] }
```

---

## 8. General Rules

- **Manual File Creation:** Do not use `ng generate`; create files manually
- **Path Aliases:** Use `@components/*`, `@services/*`, `@api/*`, `@entities/*`, etc. as configured
- **Indentation:** 2-space indent
- **No Test Files:** Do not create `.spec.ts` or `_test.rs` files unless requested
- **Direct Commands:** Unlike LumenCast/UniChat, VoiceAssistant uses manual command implementations for fine-grained control
