$ErrorActionPreference = "Stop"

$buildRoot = Join-Path $PSScriptRoot "target\release"
$source = Join-Path $buildRoot "cal.exe"

if (-not (Test-Path $source)) {
    cargo build --release
}

$installDir = Join-Path $env:LOCALAPPDATA "Programs\cal"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item -Force $source (Join-Path $installDir "cal.exe")

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$pathEntries = @($userPath -split ";" | Where-Object { $_ })

if ($pathEntries -notcontains $installDir) {
    $newUserPath = (($pathEntries + $installDir) -join ";")
    [Environment]::SetEnvironmentVariable("Path", $newUserPath, "User")
}

$env:Path = "$installDir;$env:Path"
Write-Host "Installed cal.exe to $installDir"
