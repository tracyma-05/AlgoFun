<#
.SYNOPSIS
    Builds AlgoFun and publishes it to Next Hub (app algofun), where the app's
    self-update finds it.

.DESCRIPTION
    Local release, adapted from Next.Launcher's release.ps1:

      1. reads the version from the root Cargo.toml ([workspace.package]) and stops early if Next Hub already has it
      2. runs scripts\publish-local.ps1 -Zip -PackageOnly -Output artifacts\release:
         artifacts\algofun-<version>-win-x64.zip
      3. uploads it as that version (scripts\publish-next-hub.ps1 has the details and where
         the publish token comes from)

    Running copies of AlgoFun see the release at their next update check (20 s after
    start, then every 12 hours) or from the update button in the appearance menu.

    Release notes: -Notes or -NotesFile; without either, a draft made from the commit subjects
    since the last "Release x" commit opens in Notepad. Only commits that touch the Rust version
    count: the WPF one is in this repository too. Save and close it to go on; an empty file
    publishes without notes.

    Before the first release, create the desktop app "algofun" in Next Hub and make a
    publish token for it (Next Hub: Apps -> the app -> Publish tokens).

    ASCII only: Windows PowerShell 5.1 reads a .ps1 without a BOM in the ANSI code page.

.EXAMPLE
    ./scripts/release.ps1

.EXAMPLE
    ./scripts/release.ps1 -SkipBuild -NotesFile notes.md
#>
[CmdletBinding()]
param(
    [string] $Notes,
    [string] $NotesFile,
    # Upload the zip already in artifacts\ instead of building it again.
    [switch] $SkipBuild,
    [string] $Url = 'https://www.lemontree.asia/hub-api/'
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

$appKey = 'algofun'
$version = Select-String -Path (Join-Path $repo 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1 | ForEach-Object { $_.Matches[0].Groups[1].Value }
if (-not $version) { throw 'No version found in Cargo.toml.' }
Write-Host "$appKey $version" -ForegroundColor Cyan

# Nothing when this is not a git repository. Windows PowerShell turns redirected git errors into
# exceptions while ErrorActionPreference is Stop.
function Invoke-Git {
    $ErrorActionPreference = 'Continue'
    git @args 2>$null
}

if (Invoke-Git status --porcelain) {
    Write-Host 'Note: the working tree has uncommitted changes; they go into this build.' -ForegroundColor Yellow
}

# Stop before building when this version is already out: running copies would never see a
# second build under the same number.
$latest = $null
try { $latest = Invoke-RestMethod "$($Url.TrimEnd('/'))/api/app/desktop-apps/$appKey/latest" } catch { } # none yet, or offline
if (-not $SkipBuild -and $latest -and $latest.version -eq $version) {
    throw "Next Hub already has $appKey $version. Raise version in Cargo.toml first."
}

if (-not $SkipBuild) {
    # A separate output folder: the release build must not restart or replace the published copy in C:\Data\publishes\algofun.
    & (Join-Path $PSScriptRoot 'publish-local.ps1') -Zip -PackageOnly -Output (Join-Path $repo 'artifacts\release')
}

$package = Join-Path $repo "artifacts\$appKey-$version-win-x64.zip"
if (-not (Test-Path $package)) { throw "$package is missing." }

if (-not $Notes -and -not $NotesFile) {
    # Commits since the last release commit, as a starting point. git writes UTF-8; without this
    # Windows PowerShell decodes Chinese subjects in the console code page.
    [Console]::OutputEncoding = [Text.Encoding]::UTF8
    $since = Invoke-Git log "--grep=^Release " --format=%H -1
    $range = if ($since) { "$since..HEAD" } else { 'HEAD' }
    $draft = @(Invoke-Git log $range "--format=- %s" --no-merges '--' app crates Cargo.toml | Where-Object { $_ -notmatch '^- Release ' })
    $NotesFile = Join-Path $env:TEMP "$appKey-$version-notes.md"
    [IO.File]::WriteAllLines($NotesFile, [string[]]$draft, (New-Object Text.UTF8Encoding $false))
    Write-Host "Edit the release notes in Notepad, save and close it to publish..."
    Start-Process notepad.exe $NotesFile -Wait
}

& (Join-Path $PSScriptRoot 'publish-next-hub.ps1') -App $appKey -Version $version -Url $Url `
    -Notes $Notes -NotesFile $NotesFile -Packages $package
