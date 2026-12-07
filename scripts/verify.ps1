param(
    [switch]$Slow,
    [switch]$Soak,
    [switch]$Audit
)

# Windows PowerShell 5.1 turns native-command stderr into a terminating error
# when ErrorActionPreference is Stop, even with 2>&1. Cargo writes progress to
# stderr, so that combination aborted this script mid-run. Keep Continue and
# check each step's exit code explicitly instead.
$ErrorActionPreference = 'Continue'
$env:PATH = 'C:\Program Files\NASM;' + $env:PATH

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'cargo was not found on PATH'
}
if ($Audit -and -not (Get-Command cargo-audit -ErrorAction SilentlyContinue)) {
    throw 'cargo-audit is not installed; run: cargo install cargo-audit --locked'
}

function Find-CrateDir {
    param(
        [string]$RootDir,
        [string]$PackageName
    )
    foreach ($dir in Get-ChildItem -LiteralPath $RootDir -Directory) {
        $manifest = Join-Path $dir.FullName 'Cargo.toml'
        if (Test-Path -LiteralPath $manifest) {
            $match = Select-String -LiteralPath $manifest -Pattern "^\s*name\s*=\s*`"$PackageName`"" -Quiet -ErrorAction SilentlyContinue
            if ($match) {
                return $dir.FullName
            }
        }
    }
    return $null
}

$master = (Resolve-Path (Join-Path $PSScriptRoot '..') -ErrorAction Stop).Path
$root = Split-Path -Parent $master
$signer = Find-CrateDir -RootDir $root -PackageName 'pqc-dkg-signer'
$proxy = Find-CrateDir -RootDir $root -PackageName 'pqc-tls-proxy-connector'
if (-not $signer -or -not $proxy) {
    throw "Could not locate pqc-dkg-signer and pqc-tls-proxy-connector sibling repositories under $root"
}

function Invoke-Step {
    param(
        [string]$Directory,
        [string]$Label,
        [scriptblock]$Block
    )
    Write-Host ""
    Write-Host "== $Label ==" -ForegroundColor Cyan
    Push-Location $Directory -ErrorAction Stop
    try {
        $output = & $Block 2>&1
        $code = $LASTEXITCODE
        foreach ($line in @($output)) {
            if ($null -eq $line) { continue }
            if ($line -is [System.Management.Automation.ErrorRecord]) {
                Write-Host $line.Exception.Message
            }
            else {
                Write-Host $line
            }
        }
        if ($code -ne 0) {
            throw "$Label failed with exit code $code"
        }
    }
    finally {
        Pop-Location -ErrorAction Stop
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
if ($Soak) {
    Invoke-Step $proxy 'proxy soak' { cargo test --locked soak_proxy_requests -- --ignored --nocapture }
}
if ($Audit) {
    Invoke-Step $signer 'signer audit' { cargo audit --file Cargo.lock }
    Invoke-Step $proxy 'proxy audit' { cargo audit --file Cargo.lock }
}

Invoke-Step $master 'master fmt' { cargo fmt --all -- --check }
Invoke-Step $master 'master clippy' { cargo clippy --locked --all-targets -- -D warnings }
Invoke-Step $master 'master tests' { cargo test --locked }
Invoke-Step $master 'master doctor' { cargo run --locked -- --root .. --run-tests }

Write-Host ""
Write-Host "All checks passed." -ForegroundColor Green
