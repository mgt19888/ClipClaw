param(
  [string]$Root = "",
  [switch]$NoLocked
)

$cmd = @("install", "--path", ".")
if (-not $NoLocked) {
  $cmd += "--locked"
}
if ($Root -ne "") {
  $cmd += @("--root", $Root)
}

cargo @cmd
Write-Host "ClipClaw CLI installed successfully."
Write-Host "Verify with: clipclaw --version"
