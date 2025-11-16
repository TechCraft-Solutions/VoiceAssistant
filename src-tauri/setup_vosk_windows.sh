#!/bin/bash

# Script to help set up vosk library for Windows development
# This script provides instructions and can help automate the process

echo "Setting up Vosk library for Windows development"
echo "==============================================="

echo "Note: This script explains the process for Windows. Since you're on Linux, you'll need to follow these steps on Windows:"
echo
echo "1. Download pre-built vosk Windows binaries from:"
echo "   https://github.com/alphacep/vosk-api/releases"
echo
echo "2. Extract the appropriate Windows binaries (e.g., vosk-win64-xxx.zip)"
echo
echo "3. Copy the following files to your project root (VoiceAssistant/ folder on Windows):"
echo "   - vosk.dll (for runtime)"
echo "   - vosk.lib (for linking) - this is the one you need for the linker error"
echo
echo "4. On Windows, ensure your build environment has:"
echo "   - Visual Studio Build Tools (with C++ support)"
echo "   - Windows SDK"
echo "   - Rust toolchain (with stable-x86_64-pc-windows-msvc target)"
echo
echo "Alternative approach (on Windows):"
echo "1. Install MSYS2 from https://www.msys2.org/"
echo "2. Open MSYS2 terminal and install build tools:"
echo "   pacman -S mingw-w64-x86_64-gcc mingw-w64-x86_64-make mingw-w64-x86_64-cmake git"
echo "3. Follow the build instructions in instruction_about_build.md to build vosk from source"
echo
echo "For environment variables on Windows (if needed):"
echo "set VOSK_DLL_PATH=.\\"
echo "cargo build --features vosk"
echo
echo "If you don't need offline speech recognition, you can disable the vosk feature:"
echo "cargo build --no-default-features"