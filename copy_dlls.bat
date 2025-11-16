@echo off
REM Batch script to copy required DLLs to the output directory
REM This helps resolve STATUS_DLL_NOT_FOUND error (0xc0000135)

echo Copying required DLLs for Vosk integration...
echo Source directory: src-tauri\libs\
echo Target directory: src-tauri\target\debug\

REM Create target directory if it doesn't exist
if not exist "src-tauri\target\debug\" mkdir "src-tauri\target\debug\" 2>nul

REM List of DLLs to copy for Vosk to work properly
copy "src-tauri\libs\libvosk.dll" "src-tauri\target\debug\" 2>nul
if %errorlevel% neq 0 (echo Warning: libvosk.dll not found in src-tauri\libs\) else (echo Copied libvosk.dll)

copy "src-tauri\libs\libgcc_s_seh-1.dll" "src-tauri\target\debug\" 2>nul
if %errorlevel% neq 0 (echo Warning: libgcc_s_seh-1.dll not found in src-tauri\libs\) else (echo Copied libgcc_s_seh-1.dll)

copy "src-tauri\libs\libwinpthread-1.dll" "src-tauri\target\debug\" 2>nul
if %errorlevel% neq 0 (echo Warning: libwinpthread-1.dll not found in src-tauri\libs\) else (echo Copied libwinpthread-1.dll)

copy "src-tauri\libs\libstdc++-6.dll" "src-tauri\target\debug\" 2>nul
if %errorlevel% neq 0 (echo Warning: libstdc++-6.dll not found in src-tauri\libs\) else (echo Copied libstdc++-6.dll)

echo.
echo DLL copying completed. Try running the application again.
echo If you still get errors, make sure all required DLLs are in the same directory as your executable.
echo.
pause