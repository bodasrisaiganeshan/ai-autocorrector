#!/usr/bin/env pwsh
# Quick Test Script - Fast validation of core functionality
# Use this for rapid testing during development

Write-Host "🚀 Quick Test - AI Autocorrector" -ForegroundColor Cyan
Write-Host ""

# Quick build check
Write-Host "1️⃣  Building..." -NoNewline
$buildResult = cargo build --quiet 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host " ✅" -ForegroundColor Green
} else {
    Write-Host " ❌" -ForegroundColor Red
    exit 1
}

# Quick unit test
Write-Host "2️⃣  Unit tests..." -NoNewline
$testResult = cargo test --quiet 2>&1 | Out-String
if ($testResult -match "test result: ok") {
    Write-Host " ✅" -ForegroundColor Green
} else {
    Write-Host " ❌" -ForegroundColor Red
    Write-Host $testResult
    exit 1
}

# Quick analysis test
Write-Host "3️⃣  Analysis..." -NoNewline
if (Test-Path "examples/test_sample.c") {
    $analysisResult = cargo run --quiet -- analyze examples/test_sample.c 2>&1 | Out-String
    if ($analysisResult -match "Total issues found:") {
        Write-Host " ✅" -ForegroundColor Green
    } else {
        Write-Host " ❌" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host " ⏭️  (skipped)" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "✨ All quick tests passed!" -ForegroundColor Green
Write-Host ""
Write-Host "Run './run-all-tests.ps1' for comprehensive testing."
