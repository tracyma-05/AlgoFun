<#
.SYNOPSIS
    Uploads release packages to Next Hub as one version, a package per platform.

.DESCRIPTION
    PowerShell port of Lemon.Hub.Wpf's .github/scripts/publish-next-hub.sh, for projects that are
    built and released from this machine instead of CI. Copied from Next.Launcher's
    scripts\publish-next-hub.ps1; keep the copies in step.

    Each package's platform is read from its file name (app-1.2.0-win-x64.zip -> win-x64,
    app-1.2.0-win-x64-full.zip -> win-x64-full, app-1.2.0-osx-arm64.zip -> osx-arm64); a name
    without one is published as "any". Files go up in 2 MB chunks, so a proxy's request limit
    (Cloudflare: 100 MB) never matters, and a failed chunk is resent from the same offset.

    When the version is already the app's latest release (a Mac package added after the Windows
    ones, say), only the platforms it does not have yet are added; a platform that is already there
    with the same SHA-256 is skipped, and one with a different SHA-256 is an error.

    The publish token is the app's token from its page in Next Hub (Lemon Hub: Apps -> the app ->
    Publish tokens). It is read from, in order: $env:NEXT_HUB_TOKEN, the copy this script saved
    for the app (DPAPI-encrypted, only this Windows user can read it:
    %LOCALAPPDATA%\NextHub\publish-tokens\<app>.xml), or a prompt, which offers to save it.
    It is never printed and never written in plain text.

    ASCII only: Windows PowerShell 5.1 reads a .ps1 without a BOM in the ANSI code page.

.EXAMPLE
    ./scripts/publish-next-hub.ps1 -App algofun -Version 2.0.0 -NotesFile notes.md artifacts\algofun-2.0.0-win-x64.zip
#>
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory)] [string] $App,
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory, ValueFromRemainingArguments)] [string[]] $Packages,
    [string] $Notes,
    [string] $NotesFile,
    [string] $Url = 'https://www.lemontree.asia/hub-api/',
    # Forget the saved token for this app (after it was revoked, say) and ask again.
    [switch] $ResetToken
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Net.Http

$api = "$($Url.TrimEnd('/'))/api/app/desktop-apps/$App"
$chunkLimit = 2MB
$attempts = 6

# --- token -----------------------------------------------------------------------------------------

$tokenFile = Join-Path $env:LOCALAPPDATA "NextHub\publish-tokens\$App.xml"
if ($ResetToken -and (Test-Path $tokenFile)) { Remove-Item $tokenFile -Force }

function ConvertTo-Plain([securestring] $secure) {
    $ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
    try { [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr) }
    finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr) }
}

$token = $env:NEXT_HUB_TOKEN
if (-not $token -and (Test-Path $tokenFile)) {
    $token = ConvertTo-Plain (Import-Clixml $tokenFile)
}
if (-not $token) {
    $secure = Read-Host "Publish token for $App (Next Hub: the app's page -> Publish tokens)" -AsSecureString
    $token = ConvertTo-Plain $secure
    if (-not $token) { throw 'No publish token given.' }
    if ((Read-Host "Save it for $App, encrypted for this Windows user? [Y/n]") -notmatch '^[nN]') {
        New-Item -ItemType Directory -Force -Path (Split-Path $tokenFile) | Out-Null
        $secure | Export-Clixml $tokenFile
        Write-Host "Saved to $tokenFile (run with -ResetToken to replace it)."
    }
}

# --- http --------------------------------------------------------------------------------------------

$http = New-Object System.Net.Http.HttpClient
$http.Timeout = [TimeSpan]::FromSeconds(120)
$http.DefaultRequestHeaders.Add('X-Publish-Token', $token)

# Starting an upload and sending a chunk are safe to repeat, so they are retried; publishing is not.
# Returns the parsed JSON body of a 2xx response and throws otherwise.
function Invoke-Hub([string] $method, [string] $uri, [System.Net.Http.HttpContent] $content, [int] $tries = $attempts) {
    for ($attempt = 1; $attempt -le $tries; $attempt++) {
        $request = New-Object System.Net.Http.HttpRequestMessage ([System.Net.Http.HttpMethod]::new($method)), $uri
        if ($content) { $request.Content = $content }
        $status = 0
        $body = ''
        try {
            $response = $http.SendAsync($request).GetAwaiter().GetResult()
            $status = [int]$response.StatusCode
            $body = $response.Content.ReadAsStringAsync().GetAwaiter().GetResult()
            if ($response.IsSuccessStatusCode) {
                if ($body) { return $body | ConvertFrom-Json }
                return $null
            }
        }
        catch {
            $body = $_.Exception.GetBaseException().Message
        }

        $detail = $body
        try { $parsed = $body | ConvertFrom-Json; if ($parsed.error.message) { $detail = $parsed.error.message } } catch { }
        if ($detail.Length -gt 300) { $detail = $detail.Substring(0, 300) }
        if ($status -eq 401 -or $status -eq 403) {
            $detail = "$detail (publish token refused: wrong app, revoked or expired; run again with -ResetToken)"
        }
        # A refused token or a rejected request will not pass on a second try; timeouts and 5xx might.
        if (($status -ge 400 -and $status -lt 500 -and $status -ne 408 -and $status -ne 429) -or $attempt -eq $tries) {
            throw "HTTP $status from $method $uri : $detail"
        }
        Write-Host "  attempt $attempt/$tries : HTTP $status $detail" -ForegroundColor Yellow
        Start-Sleep -Seconds ($attempt * 5)
    }
}

function New-JsonContent($value) {
    $json = $value | ConvertTo-Json -Depth 5 -Compress
    New-Object System.Net.Http.StringContent $json, ([Text.Encoding]::UTF8), 'application/json'
}

# --- what is there already -----------------------------------------------------------------------------

# The latest manifest is anonymous and lists each platform's SHA-256; the release list needs a signed-in
# user, so a version older than the latest is only caught by the server when publishing.
$existing = $null
try {
    $latest = Invoke-Hub GET "$api/latest" $null 2
    if ($latest -and $latest.version -eq $Version) { $existing = $latest }
}
catch {
    if ($_.Exception.Message -notmatch 'HTTP 404') { throw }
}

$items = foreach ($path in $Packages) {
    $file = Get-Item $path
    $platform = if ($file.Name -match '[-_.]((win|osx|linux)-(x64|x86|arm64)(-full)?)\.[A-Za-z0-9.]+$') { $Matches[1] } else { 'any' }
    [pscustomobject]@{
        File     = $file
        Platform = $platform
        Sha256   = (Get-FileHash $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    }
}
$duplicates = $items | Group-Object Platform | Where-Object Count -gt 1
if ($duplicates) { throw "More than one package for platform $($duplicates[0].Name)." }

if ($existing) {
    $todo = @()
    foreach ($item in $items) {
        $published = $existing.checksums.PSObject.Properties[$item.Platform]
        if (-not $published) { $todo += $item; continue }
        if ($published.Value -eq $item.Sha256) {
            Write-Host "$App $Version already has $($item.Platform) with the same file; skipped."
        }
        else {
            throw "$App $Version already has a different $($item.Platform) package. Bump the version, or delete that package in Next Hub first."
        }
    }
    if (-not $todo) { Write-Host "Nothing to publish." -ForegroundColor Green; return }
    $items = $todo
}

# --- upload -------------------------------------------------------------------------------------------

foreach ($item in $items) {
    $started = Invoke-Hub POST "$api/uploads" $null
    $item | Add-Member NoteProperty UploadId $started.uploadId
    $chunk = [Math]::Min([long]$started.maxChunkSize, $chunkLimit)
    $size = $item.File.Length

    Write-Host "Uploading $($item.File.Name) ($($item.Platform), $([Math]::Round($size / 1MB, 1)) MB)"
    $stream = [IO.File]::OpenRead($item.File.FullName)
    try {
        $buffer = New-Object byte[] $chunk
        $offset = 0L
        while ($offset -lt $size) {
            $stream.Position = $offset
            $read = $stream.Read($buffer, 0, $buffer.Length)
            $content = New-Object System.Net.Http.ByteArrayContent $buffer, 0, $read
            $content.Headers.ContentType = 'application/octet-stream'
            $received = [long](Invoke-Hub PUT "$api/uploads/$($item.UploadId)?offset=$offset" $content).received
            if ($received -le $offset) { throw "Next Hub stopped accepting $($item.File.Name) at byte $offset." }
            $offset = $received
            Write-Progress -Activity "Uploading $($item.File.Name)" -PercentComplete ([int](100 * $offset / $size))
        }
        Write-Progress -Activity "Uploading $($item.File.Name)" -Completed
    }
    finally { $stream.Dispose() }
}

# --- publish ------------------------------------------------------------------------------------------

if ($NotesFile) { $Notes = Get-Content $NotesFile -Raw -Encoding UTF8 }
# Next Hub keeps up to 4000 characters of notes.
if ($Notes) { $Notes = $Notes.Trim(); if ($Notes.Length -gt 3900) { $Notes = $Notes.Substring(0, 3900) } }

if ($existing) {
    foreach ($item in $items) {
        Write-Host "Adding $($item.Platform) to $App $Version"
        $null = Invoke-Hub POST "$api/releases/$Version/packages" (New-JsonContent @{
                uploadId = $item.UploadId; platform = $item.Platform; fileName = $item.File.Name; sha256 = $item.Sha256
            }) 1
    }
}
else {
    Write-Host "Publishing $App $Version"
    $packageList = @($items | ForEach-Object {
            @{ uploadId = $_.UploadId; platform = $_.Platform; fileName = $_.File.Name; sha256 = $_.Sha256 }
        })
    $null = Invoke-Hub POST "$api/releases" (New-JsonContent @{
            version = $Version; releaseNotes = $(if ($Notes) { $Notes } else { $null }); packages = $packageList
        }) 1
}

$check = Invoke-Hub GET "$api/latest" $null 2
Write-Host "Done. Latest $App is $($check.version) with $(@($check.checksums.PSObject.Properties.Name) -join ', ')." -ForegroundColor Green
