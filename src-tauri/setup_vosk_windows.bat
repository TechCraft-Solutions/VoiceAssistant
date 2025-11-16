@echo off
REM Batch script to set up vosk library for Windows development

echo Setting up Vosk library for Windows development
echo ==============================================

echo Note: Before running this script, ensure you have:
echo 1. Downloaded vosk Windows binaries from: https://github.com/alphacep/vosk-api/releases
echo 2. Extracted the appropriate Windows binaries (e.g., vosk-win64-xxx.zip)
echo 3. Copied vosk.dll and vosk.lib to the root of your project directory
echo.

echo Checking for vosk.lib file...
if exist "vosk.lib" (
    echo Found vosk.lib in current directory.
) else (
    echo ERROR: vosk.lib not found in current directory.
    echo Please download and extract the Windows binaries from the Vosk releases page,
    echo then copy vosk.lib to this directory before continuing.
    pause
    exit /b 1
)

echo.
echo Setting up the build environment...
set VOSK_DLL_PATH=%~dp0
echo VOSK_DLL_PATH set to: %VOSK_DLL_PATH%

echo.
echo You can now build the project with:
echo cargo build --features vosk
echo.
echo Or if you want to skip building the vosk library:
echo cargo build --no-default-features
echo.

pause