<#
.SYNOPSIS
Downloads and installs the latest Lemon-VI GitHub release.
.DESCRIPTION
Uses the GitHub Releases latest API for Johan/Lemon-VI. By default, existing
configuration files are backed up and left unchanged. Use -OverwriteConfig to
replace them with files from the release package.
.PARAMETER InstallDir
Target directory. Defaults to %LOCALAPPDATA%\Lemon-VI.
.PARAMETER AssetName
Optional exact release asset name. The installer otherwise prefers a Lemon-VI
or VODKA zip asset.
.PARAMETER OverwriteConfig
Replace existing known configuration files after creating backups.
.PARAMETER Help
Show help and exit.
#>
[CmdletBinding()]
param(
    [string]$InstallDir,
    [string]$AssetName,
    [switch]$OverwriteConfig,
    [switch]$Help
)

$ErrorActionPreference = 'Stop'

# Single source of truth for Lemon-VI GitHub downloads.
$GitHubOwner = 'Johan'
$GitHubRepo = 'Lemon-VI'
$ApiBase = "https://api.github.com/repos/$GitHubOwner/$GitHubRepo"

if ($Help) {
    Get-Help $PSCommandPath -Detailed
    return
}

if (-not $InstallDir) {
    $InstallDir = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Lemon-VI'
}
$InstallDir = [IO.Path]::GetFullPath($InstallDir)

Write-Host "Lemon-VI installer"
Write-Host "Release repository: https://github.com/$GitHubOwner/$GitHubRepo"
Write-Host "Install directory: $InstallDir"

foreach ($processName in 'vodka', 'vodka-launcher') {
    $running = Get-Process -Name $processName -ErrorAction SilentlyContinue
    if ($running) {
        throw "Close $processName.exe before installing Lemon-VI."
    }
}

function Invoke-SafeDownload([string]$Url, [string]$Destination) {
    Write-Host "Downloading $Url"
    try {
        Invoke-WebRequest -Uri $Url -OutFile $Destination -UseBasicParsing
    } catch {
        throw "Download failed for '$Url': $($_.Exception.Message)"
    }
    if (-not (Test-Path -LiteralPath $Destination -PathType Leaf) -or (Get-Item -LiteralPath $Destination).Length -eq 0) {
        throw "Downloaded file is missing or empty: $Destination"
    }
}

try {
    Write-Host "Checking latest GitHub release..."
    $release = Invoke-RestMethod -Uri "$ApiBase/releases/latest" -Headers @{ 'User-Agent' = 'Lemon-VI-Installer' }
} catch {
    throw "Could not reach the Lemon-VI GitHub Releases API: $($_.Exception.Message)"
}

if (-not $release.assets -or $release.assets.Count -eq 0) {
    throw "The latest Lemon-VI release has no downloadable assets."
}

$asset = $null
if ($AssetName) {
    $asset = @($release.assets | Where-Object { $_.name -ieq $AssetName } | Select-Object -First 1)[0]
    if (-not $asset) { throw "Release asset '$AssetName' was not found." }
} else {
    $preferredNames = @(
        'lemon-vi-win64.zip',
        'lemon-vi-win64.zip'
    )
    foreach ($name in $preferredNames) {
        $asset = @($release.assets | Where-Object { $_.name -ieq $name } | Select-Object -First 1)[0]
        if ($asset) { break }
    }
    if (-not $asset) {
        $asset = @($release.assets | Where-Object {
            $_.name -match '\.(zip|7z)$' -and $_.name -notmatch 'linux|source'
        } | Select-Object -First 1)[0]
    }
}

if (-not $asset) {
    throw "No Windows zip asset was found in the latest Lemon-VI release."
}
if ($asset.name -notmatch '\.zip$') {
    throw "The selected asset '$($asset.name)' is not a zip archive."
}

$temp = Join-Path ([IO.Path]::GetTempPath()) ('lemon-vi-install-' + [guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($temp)
$archive = Join-Path $temp $asset.name

try {
    Invoke-SafeDownload $asset.browser_download_url $archive

    $sumsAsset = @($release.assets | Where-Object { $_.name -ieq 'SHA256SUMS.txt' } | Select-Object -First 1)[0]
    if ($sumsAsset) {
        $sums = Join-Path $temp 'SHA256SUMS.txt'
        Invoke-SafeDownload $sumsAsset.browser_download_url $sums
        $expected = Get-Content -LiteralPath $sums -ErrorAction Stop |
            Where-Object { $_ -match '\b' + [regex]::Escape($asset.name) + '$' } |
            Select-Object -First 1
        if ($expected) {
            $expectedHash = ($expected -split '\s+', 2)[0].Trim().ToLowerInvariant()
            $actualHash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($expectedHash -notmatch '^[0-9a-f]{64}$' -or $actualHash -ne $expectedHash) {
                throw "SHA-256 verification failed for '$($asset.name)'."
            }
            Write-Host "SHA-256 verified: $actualHash"
        } else {
            Write-Warning "SHA256SUMS.txt does not list $($asset.name); archive was not hash-verified."
        }
    } else {
        Write-Warning "SHA256SUMS.txt was not published; archive was not hash-verified."
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $extract = Join-Path $temp 'payload'
    [void][IO.Directory]::CreateDirectory($extract)

    $archiveFull = [IO.Path]::GetFullPath($archive)
    $extractFull = [IO.Path]::GetFullPath($extract).TrimEnd('\', '/')
    $zip = [IO.Compression.ZipFile]::OpenRead($archiveFull)
    try {
        foreach ($entry in $zip.Entries) {
            if (-not $entry.FullName) { continue }
            $relative = $entry.FullName.Replace('/', '\')
            if ($relative.StartsWith('\') -or $relative.Contains('..') -or [IO.Path]::IsPathRooted($relative)) {
                throw "Unsafe path in release archive: $($entry.FullName)"
            }
            $target = [IO.Path]::GetFullPath((Join-Path $extractFull $relative))
            if (-not ($target.StartsWith($extractFull + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase))) {
                throw "Archive entry escapes the extraction directory: $($entry.FullName)"
            }
        }
    } finally {
        $zip.Dispose()
    }
    [IO.Compression.ZipFile]::ExtractToDirectory($archiveFull, $extractFull)

    $runtime = Get-ChildItem -LiteralPath $extractFull -Filter 'vodka.exe' -File -Recurse -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if (-not $runtime) {
        throw "The downloaded archive does not contain vodka.exe."
    }
    $payload = $runtime.Directory.FullName

    [void][IO.Directory]::CreateDirectory($InstallDir)
    $backupNames = @(
        'settings.ini',
        'bindings.ini',
        'launcher-config.json',
        'mod-profiles.json',
        'vodka.json',
        'vodka-portable.txt'
    )
    $existingConfigs = foreach ($name in $backupNames) {
        $path = Join-Path $InstallDir $name
        if (Test-Path -LiteralPath $path -PathType Leaf) { Get-Item -LiteralPath $path }
    }
    if ($existingConfigs) {
        $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
        $backupDir = Join-Path $InstallDir ".lemon-vi-backups\$stamp"
        [void][IO.Directory]::CreateDirectory($backupDir)
        foreach ($config in $existingConfigs) {
            Copy-Item -LiteralPath $config.FullName -Destination (Join-Path $backupDir $config.Name) -Force
            Write-Host "Backed up $($config.Name) to $backupDir"
        }
    }

    Write-Host "Installing Lemon-VI..."
    Get-ChildItem -LiteralPath $payload -Recurse -Force | ForEach-Object {
        $relative = $_.FullName.Substring($payload.Length).TrimStart('\', '/')
        if (-not $relative) { return }
        $destination = Join-Path $InstallDir $relative
        if ($_.PSIsContainer) {
            [void][IO.Directory]::CreateDirectory($destination)
            return
        }
        $isConfig = $backupNames -contains $_.Name
        if ($isConfig -and (Test-Path -LiteralPath $destination -PathType Leaf) -and -not $OverwriteConfig) {
            Write-Host "Preserved existing config: $relative"
            return
        }
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($destination))
        Copy-Item -LiteralPath $_.FullName -Destination $destination -Force
    }

    Write-Host "Lemon-VI installed successfully."
    Write-Host "Launcher: $(Join-Path $InstallDir 'vodka-launcher.exe')"
} catch {
    Write-Error "Lemon-VI installation failed: $($_.Exception.Message)"
    exit 1
} finally {
    if (Test-Path -LiteralPath $temp) {
        Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue
    }
}
