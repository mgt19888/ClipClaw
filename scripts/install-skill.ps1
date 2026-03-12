param(
  [Parameter(Position=0)]
  [string]$Target = "codex",
  [Parameter(Position=1)]
  [string]$Path = ""
)

$source = "skills/clipclaw-harness"

switch ($Target) {
  "codex" {
    $base = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME ".codex" }
    $targetDir = Join-Path $base "skills/clipclaw-harness"
  }
  "agents" {
    $base = if ($env:AGENTS_HOME) { $env:AGENTS_HOME } else { Join-Path $HOME ".agents" }
    $targetDir = Join-Path $base "skills/clipclaw-harness"
  }
  "path" {
    if ($Path -eq "") {
      throw "Usage: ./scripts/install-skill.ps1 path C:\path\to\skills"
    }
    $targetDir = Join-Path $Path "clipclaw-harness"
  }
  default {
    throw "Unknown target: $Target"
  }
}

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $targetDir) | Out-Null
if (Test-Path $targetDir) {
  Remove-Item -Recurse -Force $targetDir
}
Copy-Item -Recurse $source $targetDir
Write-Host "Installed ClipClaw skill to: $targetDir"
