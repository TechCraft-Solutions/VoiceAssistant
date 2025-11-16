# Windows Build Instructions

If you're building this project on Windows and encountering errors, this guide will help you resolve them.

## Common Build Errors and Solutions

### Linker Error: `LNK1181: cannot open input file 'vosk.lib'`

This error occurs because the Rust compiler can't find the Vosk library file (`vosk.lib`) needed for linking on Windows. This is a native library that must be downloaded or built separately.

### Runtime Error: `STATUS_DLL_NOT_FOUND` (0xc0000135)

This error occurs when the application builds successfully but can't find the required DLLs at runtime.

## Solution for Both Issues

### Step 1: Download Pre-built Binaries (Recommended)

1. Go to the [Vosk API releases page](https://github.com/alphacep/vosk-api/releases)
2. Download the Windows binaries appropriate for your architecture (e.g., `vosk-win64-0.3.45.zip`)
3. Extract the archive
4. Create a `libs` folder in your `src-tauri` directory
5. Copy all DLL files from the extracted folder to `src-tauri\libs\`
6. Make sure you have both static library (`.lib`) and dynamic library (`.dll`) files

### Step 2: Setup Required DLLs for Runtime

To fix the `STATUS_DLL_NOT_FOUND` error:

1. Before running the application, copy the required DLLs to the output directory:
   ```powershell
   # In your project root directory
   powershell -ExecutionPolicy Bypass -File .\copy_dlls.ps1
   ```

   Or manually copy these files from `src-tauri\libs\` to `src-tauri\target\debug\`:
   - `libvosk.dll`
   - `libgcc_s_seh-1.dll`
   - `libwinpthread-1.dll`
   - `libstdc++-6.dll` (if present)

2. Alternatively, you can place all necessary DLLs in the same directory as your executable (`src-tauri\target\debug\voice-assistant.exe`)

### Step 3: Environment Variables (Optional, for Runtime only)

Do NOT set the VOSK_DLL_PATH environment variable during the build process for development.
The build script already searches in common locations. Only use environment variables for standalone applications if needed.

For runtime (if needed), you can set:
```
set PATH=%PATH%;C:\path\to\your\vosk\files
```

## Alternative: Disable Vosk Feature

If you don't need offline speech recognition, you can build without the vosk feature:

```
cargo build --no-default-features
```

## Verification

After setting up the library files:

1. Build the project: `cargo build`
2. Run the PowerShell script to copy DLLs: `powershell -ExecutionPolicy Bypass -File .\copy_dlls.ps1`
3. Run the application: `cargo run` or `pnpm tauri dev`

If you still encounter issues, the build script will provide additional warnings pointing to the expected locations for the vosk library files.