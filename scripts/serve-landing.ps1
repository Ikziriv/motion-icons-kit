param(
    [int]$Port = 4173,
    [switch]$NoOpen
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot
try {
    Write-Host "Generating landing page and assets..." -ForegroundColor Cyan
    cargo xtask generate
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    if (-not $NoOpen) {
        Start-Process "http://127.0.0.1:$Port"
    }

    cargo xtask serve $Port
} finally {
    Pop-Location
}
