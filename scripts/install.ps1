param(
  [string]$Version = "latest"
)

$Repo = if ($env:CLIPCLAW_REPOSITORY) { $env:CLIPCLAW_REPOSITORY } else { "mgt19888/ClipClaw" }
$InstallDir = if ($env:CLIPCLAW_INSTALL_DIR) { $env:CLIPCLAW_INSTALL_DIR } else { Join-Path $HOME ".local\bin" }
$Arch = if ([Environment]::Is64BitOperatingSystem) { "x86_64" } else { throw "Unsupported architecture" }
$OsTag = "pc-windows-msvc"
$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("clipclaw-" + [guid]::NewGuid().ToString())

try {
  if ($Version -eq "latest") {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest"
    $Version = $release.tag_name
  }

  $Asset = "clipclaw-$Arch-$OsTag.zip"
  $Url = "https://github.com/$Repo/releases/download/$Version/$Asset"
  New-Item -ItemType Directory -Force -Path $Tmp | Out-Null
  New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

  $Zip = Join-Path $Tmp $Asset
  Invoke-WebRequest -Uri $Url -OutFile $Zip
  Expand-Archive -Path $Zip -DestinationPath $Tmp -Force
  Copy-Item (Join-Path $Tmp "clipclaw.exe") (Join-Path $InstallDir "clipclaw.exe") -Force

  Write-Host "Installed clipclaw to $(Join-Path $InstallDir 'clipclaw.exe')"

  $normalizedInstallDir = ([System.IO.Path]::GetFullPath($InstallDir)).TrimEnd('\\')
  $pathEntries = ($env:Path -split ';' | Where-Object { $_ }) | ForEach-Object {
    try {
      ([System.IO.Path]::GetFullPath($_)).TrimEnd('\\')
    } catch {
      $_.TrimEnd('\\')
    }
  }

  if ($pathEntries -contains $normalizedInstallDir) {
    Write-Host "Verify with: clipclaw --version"
  } else {
    Write-Host "Add this directory to your User PATH: $InstallDir"
    Write-Host 'Current session example:'
    Write-Host "`$env:Path = \"$InstallDir;`$env:Path\""
    Write-Host "Then verify with: clipclaw --version"
  }
}
finally {
  if (Test-Path $Tmp) {
    Remove-Item -Recurse -Force $Tmp
  }
}
