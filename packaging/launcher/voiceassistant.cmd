@echo off
rem voiceassistant.cmd - the Windows entry point of the VoiceAssistant zip.
rem
rem Seeds the packaged content into %LOCALAPPDATA%\com.tcs.voiceassistant once per
rem packaged version, then runs the thin shell. Collected user data is never
rem overwritten: definitions are refreshed, seed rows are copied only when
rem the user has no file yet.
setlocal EnableExtensions

set "APP_DATA=%LOCALAPPDATA%\com.tcs.voiceassistant"
set "SHARE=%~dp0share\voiceassistant"

rem The deployment hub is deployment-owned: replace it when the package
rem carries one, remove a stale credential otherwise. hub.json is untouched.
if exist "%SHARE%\hub.env" (
  if not exist "%APP_DATA%" mkdir "%APP_DATA%"
  copy /Y "%SHARE%\hub.env" "%APP_DATA%\hub.env" >nul
) else (
  if exist "%APP_DATA%\hub.env" del /Q "%APP_DATA%\hub.env"
)

rem A content-free package (content_mode: hub) pulls its tree on first run.
if not exist "%SHARE%\schemas_db\voiceassistant\manifest.json" (
  "%~dp0voiceassistant.exe" %*
  exit /b %errorlevel%
)

set "VERSION=unknown"
if exist "%SHARE%\content-version" set /p VERSION=<"%SHARE%\content-version"
set "CURRENT="
if exist "%APP_DATA%\content-version" set /p CURRENT=<"%APP_DATA%\content-version"

if not "%VERSION%"=="%CURRENT%" call :seed

"%~dp0voiceassistant.exe" %*
exit /b %errorlevel%

:seed
if not exist "%APP_DATA%\schemas_db\voiceassistant" mkdir "%APP_DATA%\schemas_db\voiceassistant"
for /d %%D in ("%SHARE%\schemas_db\voiceassistant\*") do (
  if /I not "%%~nxD"=="data" (
    robocopy "%SHARE%\schemas_db\voiceassistant\%%~nxD" "%APP_DATA%\schemas_db\voiceassistant\%%~nxD" /E /NFL /NDL /NJH /NJS /NP >nul
  )
)
if exist "%SHARE%\schemas_db\voiceassistant\manifest.json" (
  copy /Y "%SHARE%\schemas_db\voiceassistant\manifest.json" "%APP_DATA%\schemas_db\voiceassistant\manifest.json" >nul
)
if exist "%SHARE%\schemas_db\forge" (
  robocopy "%SHARE%\schemas_db\forge" "%APP_DATA%\schemas_db\forge" /E /NFL /NDL /NJH /NJS /NP >nul
)
if not exist "%APP_DATA%\schemas_db\voiceassistant\data" (
  if exist "%SHARE%\schemas_db\voiceassistant\data" (
    xcopy /E /I /Y /Q "%SHARE%\schemas_db\voiceassistant\data" "%APP_DATA%\schemas_db\voiceassistant\data" >nul
  )
)
>"%APP_DATA%\content-version" echo %VERSION%
exit /b 0
