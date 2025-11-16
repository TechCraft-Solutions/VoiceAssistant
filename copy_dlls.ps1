# PowerShell script to copy required DLLs to the output directory
# This helps resolve STATUS_DLL_NOT_FOUND error (0xc0000135)

param(
    [string]$SourceDir = ".\src-tauri\libs\",
    [string]$TargetDir = ".\src-tauri\target\debug\"
)

Write-Host "Copying required DLLs for Vosk integration..."
Write-Host "Source directory: $SourceDir"
Write-Host "Target directory: $TargetDir"

# List of DLLs to copy for Vosk to work properly
$DllsToCopy = @(
    "libvosk.dll",
    "libgcc_s_seh-1.dll", 
    "libwinpthread-1.dll",
    "libstdc++-6.dll"
)

foreach ($dll in $DllsToCopy) {
    $sourcePath = Join-Path $SourceDir $dll
    $targetPath = Join-Path $TargetDir $dll
    
    if (Test-Path $sourcePath) {
        Write-Host "Copying $dll to $TargetDir"
        Copy-Item -Path $sourcePath -Destination $targetPath -Force
    } else {
        Write-Warning "Required DLL $dll not found in $SourceDir"
    }
}

Write-Host "DLL copying completed. Try running the application again."
Write-Host "If you still get errors, make sure all required DLLs are in the same directory as your executable."