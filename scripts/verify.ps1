param(
    [switch]$Slow
)

$ErrorActionPreference = 'Stop'
$env:PATH = 'C:\Program Files\NASM;' + $env:PATH

$master = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$root = Split-Path -Parent $master
$signer = (Get-ChildItem $root -Directory | Where-Object { $_.Name -like 'SPEC pqc-dkg-signer*' } | Select-Object -First 1).FullName
$proxy = (Get-ChildItem $root -Directory | Where-Object { $_.Name -like 'SPEC pqc-tls-proxy-connector*' } | Select-Object -First 1).FullName
if (-not $signer -or -not $proxy) {
    throw "Could not locate the signer and proxy directories under $root"
}

function Invoke-Step {
    param(
        [string]$Directory,
        [string]$Label,
        [scriptblock]$Block
    )
    Write-Host ""
    Write-Host "== $Label ==" -ForegroundColor Cyan
    Push-Location $Directory
    try {
        & $Block
        if ($LASTEXITCODE -ne 0) {
            throw "$Label failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}

Invoke-Step $signer 'signer fmt' { cargo fmt --all -- --check }
Invoke-Step $signer 'signer clippy' { cargo clippy --locked --all-targets -- -D warnings }
Invoke-Step $signer 'signer tests' { cargo test --locked }
if ($Slow) {
    Invoke-Step $signer 'signer SLH-DSA tests' { cargo test --locked --features slh-dsa-128s }
}

Invoke-Step $proxy 'proxy fmt' { cargo fmt --all -- --check }
Invoke-Step $proxy 'proxy clippy' { cargo clippy --locked --all-targets -- -D warnings }
Invoke-Step $proxy 'proxy tests' { cargo test --locked }

Invoke-Step $master 'master fmt' { cargo fmt --all -- --check }
Invoke-Step $master 'master clippy' { cargo clippy --locked --all-targets -- -D warnings }
Invoke-Step $master 'master tests' { cargo test --locked }
Invoke-Step $master 'master doctor' { cargo run --locked -- --root .. --run-tests }

Write-Host ""
Write-Host "All checks passed." -ForegroundColor Green
