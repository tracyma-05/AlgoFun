<#
.SYNOPSIS
    Publishes AlgoFun to a local folder (default: C:\Data\publishes\algofun).

.DESCRIPTION
    Release build (LTO, stripped, no console window) of the single exe; icons are
    embedded, so the exe is the whole app. Version comes from Cargo.toml. The Rust
    toolchain is pinned in rust-toolchain.toml and rustup installs it on first use.

    User data never lives in the output folder: settings are in
    %APPDATA%\AlgoFun, so publishing can never touch them. Files that an
    earlier run of this script installed (listed in .publish-files.txt in the
    output) and that the new build no longer ships are removed; anything else in
    the folder is left alone.

    If AlgoFun is running in this login session, from the output folder or
    anywhere else, it is ended after the build succeeds (so a failed build leaves it
    running) and the new copy is started once the files are copied.
    With -NoRestart a running copy stops the script before anything is built.

    ASCII only: Windows PowerShell 5.1 reads a .ps1 without a BOM in the ANSI code page.

.EXAMPLE
    ./scripts/publish-local.ps1

.EXAMPLE
    ./scripts/publish-local.ps1 -NoRestart

.EXAMPLE
    ./scripts/publish-local.ps1 -Output D:\Apps\algofun -Zip

.EXAMPLE
    ./scripts/publish-local.ps1 -Zip -PackageOnly -Output artifacts\release
#>
[CmdletBinding()]
param(
    # Default: C:\Data\publishes\algofun (set below with the other defaults).
    [string] $Output = '',
    [string] $Target = 'x86_64-pc-windows-msvc',
    # Also write artifacts\algofun-<version>-win-x64.zip.
    [switch] $Zip,
    # Leave a running copy alone: stop with an error instead of closing it.
    [switch] $NoRestart,
    # Build and package only, ignoring any running copy (use it with an
    # output folder of its own, so the installed copy is neither closed nor replaced).
    [switch] $PackageOnly
)

$ErrorActionPreference = 'Stop'

# Started from Explorer ("Run with PowerShell"): that console closes the moment the script ends,
# taking any error with it. Keep it open until Enter is pressed, on success and on failure.
$parentId = (Get-CimInstance Win32_Process -Filter "ProcessId = $PID" -ErrorAction SilentlyContinue).ParentProcessId
$fromExplorer = $parentId -and
    (Get-Process -Id $parentId -ErrorAction SilentlyContinue).ProcessName -eq 'explorer'
function Wait-ForEnter {
    if ($fromExplorer) { Read-Host 'Press Enter to close' | Out-Null }
}
trap {
    if (-not $fromExplorer) { break }
    Write-Host ($_ | Out-String) -ForegroundColor Red
    Wait-ForEnter
    exit 1
}

# $PSScriptRoot is empty in param() defaults of a [CmdletBinding()] script under Windows
# PowerShell 5.1 (what "Run with PowerShell" uses), so paths built from it are resolved here.
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Output) { $Output = 'C:\Data\publishes\algofun' }
$appName = 'algofun'
$exeName = 'algofun'
$manifestName = '.publish-files.txt'

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'cargo not found. Install Rust from https://rustup.rs (rustup picks the pinned toolchain).'
}

# First `version = "..."` in Cargo.toml is the [workspace.package] one.
$version = Select-String -Path (Join-Path $repo 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1 | ForEach-Object { $_.Matches[0].Groups[1].Value }
if (-not $version) { throw 'No version found in Cargo.toml.' }

# Not [IO.Path]::GetFullPath: it ignores Set-Location, so a relative path could land in another project.
$Output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
$targetExe = Join-Path $Output "$exeName.exe"

# Every copy in this login session, wherever it runs from: one in the output folder locks its exe,
# and one anywhere else would keep the restarted copy from starting (the app is single-instance
# per session). Other users' sessions are left alone.
$session = (Get-Process -Id $PID).SessionId
function Get-RunningCopy {
    Get-Process -Name $exeName -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $session }
}
function Format-Copies($processes) {
    ($processes | ForEach-Object { "PID $($_.Id)" + $(if ($_.Path) { " ($($_.Path))" } else { '' }) }) -join ', '
}
$running = if ($PackageOnly) { $null } else { Get-RunningCopy }
if ($running -and $NoRestart) {
    throw "$exeName is running: $(Format-Copies $running). Close it, or run again without -NoRestart."
}

Write-Host "Publishing AlgoFun $version ($Target, release) ..." -ForegroundColor Cyan

Push-Location $repo
try {
    cargo build --release --locked --target $Target -p $exeName
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit code $LASTEXITCODE)." }
} finally { Pop-Location }

$built = Join-Path $repo "target\$Target\release\$exeName.exe"
if (-not (Test-Path $built)) { throw "Build output not found: $built" }

# Staging holds exactly what ships, so the zip and the manifest come from one place.
$staging = Join-Path $repo 'artifacts\publish-local'
if (Test-Path $staging) { Remove-Item $staging -Recurse -Force }
New-Item -ItemType Directory -Force -Path $staging | Out-Null
Copy-Item $built $staging
Copy-Item (Join-Path $repo 'app\algofun\assets\icons\LICENSE') (Join-Path $staging 'LICENSE-LUCIDE.txt')

New-Item -ItemType Directory -Force -Path $Output | Out-Null

# Checked again: the app may have been started or closed during the build.
$stopped = $false
if (-not $NoRestart -and -not $PackageOnly -and ($running = Get-RunningCopy)) {
    Write-Host "Closing $exeName`: $(Format-Copies $running) ..."
    foreach ($process in $running) {
        Stop-Process -Id $process.Id -Force
        $process.WaitForExit(10000) | Out-Null
    }
    if ($left = Get-RunningCopy) { throw "$exeName is still running: $(Format-Copies $left); nothing was copied." }
    $stopped = $true
}

# /E copies over the output without deleting anything else in it.
robocopy $staging $Output /E /NFL /NDL /NJH /NJS /NP | Out-Null
# robocopy exit codes 0-7 are success; 8+ are failures.
if ($LASTEXITCODE -ge 8) {
    $note = if ($stopped) { " $exeName was closed and not started again: the folder may be half updated." } else { '' }
    throw "robocopy failed (exit code $LASTEXITCODE).$note"
}
$global:LASTEXITCODE = 0

# Remove what the previous publish installed and this one no longer ships.
Push-Location $staging
try { $newFiles = @(Get-ChildItem -Recurse -File -Force | Resolve-Path -Relative | ForEach-Object { $_ -replace '^\.\\', '' }) }
finally { Pop-Location }
$newSet = New-Object 'System.Collections.Generic.HashSet[string]' ([StringComparer]::OrdinalIgnoreCase)
foreach ($f in $newFiles) { [void]$newSet.Add($f) }
$manifest = Join-Path $Output $manifestName
if (Test-Path $manifest) {
    foreach ($old in Get-Content $manifest) {
        $old = $old.Trim()
        if (-not $old -or $newSet.Contains($old) -or $old.Contains('..')) { continue }
        $path = Join-Path $Output $old
        if (Test-Path $path -PathType Leaf) { Remove-Item $path -Force }
    }
}
Set-Content -Path $manifest -Value $newFiles -Encoding UTF8

if ($stopped) {
    Start-Process -FilePath $targetExe -WorkingDirectory $Output
    Write-Host "Started $exeName $version from $Output."
}

if ($Zip) {
    $zipPath = Join-Path $repo "artifacts\$appName-$version-win-x64.zip"
    if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
    Compress-Archive -Path (Join-Path $staging '*') -DestinationPath $zipPath
    Write-Host "Package: $zipPath"
}

$sizeMb = [math]::Round((Get-Item $targetExe).Length / 1MB, 1)
Write-Host "Done: $targetExe ($sizeMb MB)" -ForegroundColor Green
Wait-ForEnter
