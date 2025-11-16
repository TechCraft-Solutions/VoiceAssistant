# Windows Build Instructions

If you're building this project on Windows and encountering the error:
```
LINK : fatal error LNK1181: cannot open input file 'vosk.lib'
```

This guide will help you resolve this issue.

## The Problem

The error occurs because the Rust compiler can't find the Vosk library file (`vosk.lib`) needed for linking on Windows. This is a native library that must be downloaded or built separately.

## Solution Options

### Option 1: Download Pre-built Binaries (Recommended)

1. Go to the [Vosk API releases page](https://github.com/alphacep/vosk-api/releases)
2. Download the Windows binaries appropriate for your architecture (e.g., `vosk-win64-0.3.45.zip`)
3. Extract the archive
4. Copy `vosk.lib` and `vosk.dll` from the extracted folder to your project root directory
5. Ensure both files are in the same directory as your `Cargo.toml`

### Option 2: Build from Source

If you prefer to build Vosk from source:

1. Install MSYS2 from [msys2.org](https://www.msys2.org/)
2. Open MSYS2 terminal and install build tools:
   ```bash
   pacman -S mingw-w64-x86_64-gcc mingw-w64-x86_64-make mingw-w64-x86_64-cmake git
   ```
3. Follow the build instructions in `instruction_about_build.md`

## Environment Variables (Optional)

If you place the vosk files in a different location, you can set the environment variable:

```
set VOSK_DLL_PATH=C:\path\to\your\vosk\files
```

## Alternative: Disable Vosk Feature

If you don't need offline speech recognition, you can build without the vosk feature:

```
cargo build --no-default-features
```

## Verification

After setting up the library files, you should be able to build the project normally:

```
cargo build
```

If you still encounter issues, the build script will provide additional warnings pointing to the expected locations for the vosk library files.