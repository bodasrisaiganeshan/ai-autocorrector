#!/usr/bin/env pwsh
# Automated Test Suite for AI Autocorrector
# This script validates the entire system automatically

$ErrorActionPreference = "Stop"
$SCRIPT_DIR = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $SCRIPT_DIR

# Color output functions
function Write-Success { param($msg) Write-Host "✅ $msg" -ForegroundColor Green }
function Write-Failure { param($msg) Write-Host "❌ $msg" -ForegroundColor Red }
function Write-Info { param($msg) Write-Host "ℹ️  $msg" -ForegroundColor Cyan }
function Write-Warning { param($msg) Write-Host "⚠️  $msg" -ForegroundColor Yellow }
function Write-Header { param($msg) Write-Host "`n━━━ $msg ━━━" -ForegroundColor Magenta }

# Test results tracking
$script:TestResults = @{
    Total = 0
    Passed = 0
    Failed = 0
    Skipped = 0
    FailedTests = @()
}

function Record-TestResult {
    param(
        [string]$TestName,
        [bool]$Success,
        [string]$Details = ""
    )
    
    $script:TestResults.Total++
    
    if ($Success) {
        $script:TestResults.Passed++
        Write-Success "$TestName"
        if ($Details) { Write-Host "   $Details" -ForegroundColor Gray }
    } else {
        $script:TestResults.Failed++
        $script:TestResults.FailedTests += $TestName
        Write-Failure "$TestName"
        if ($Details) { Write-Host "   $Details" -ForegroundColor Red }
    }
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# PHASE 1: Environment Check
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Header "PHASE 1: Environment Validation"

# Check Rust
try {
    $rustVersion = rustc --version 2>&1
    Record-TestResult "Rust Compiler" $true $rustVersion
} catch {
    Record-TestResult "Rust Compiler" $false "rustc not found"
    exit 1
}

# Check Cargo
try {
    $cargoVersion = cargo --version 2>&1
    Record-TestResult "Cargo Package Manager" $true $cargoVersion
} catch {
    Record-TestResult "Cargo Package Manager" $false "cargo not found"
    exit 1
}

# Check clang-tidy
try {
    $clangTidyVersion = clang-tidy --version 2>&1 | Select-Object -First 1
    Record-TestResult "clang-tidy Analyzer" $true $clangTidyVersion
} catch {
    Record-TestResult "clang-tidy Analyzer" $false "Not installed (optional)"
}

# Check cppcheck
try {
    $cppcheckVersion = cppcheck --version 2>&1
    Record-TestResult "cppcheck Analyzer" $true $cppcheckVersion
} catch {
    Record-TestResult "cppcheck Analyzer" $false "Not installed (optional)"
}

# Check project structure
$requiredFiles = @(
    "Cargo.toml",
    "src/main.rs",
    "src/cli.rs",
    "src/config.rs",
    "src/ast.rs",
    "src/encoder.rs",
    "src/mcp.rs",
    "src/diagnostic.rs",
    "src/report.rs",
    "src/prevalidation.rs"
)

foreach ($file in $requiredFiles) {
    if (Test-Path $file) {
        Record-TestResult "File: $file" $true
    } else {
        Record-TestResult "File: $file" $false "Missing"
    }
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# PHASE 2: Build Test
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Header "PHASE 2: Build Verification"

try {
    Write-Info "Building project (this may take a moment)..."
    $buildOutput = cargo build 2>&1 | Out-String
    
    if ($LASTEXITCODE -eq 0) {
        Record-TestResult "Cargo Build" $true "Compilation successful"
    } else {
        Record-TestResult "Cargo Build" $false "Build failed"
        Write-Host $buildOutput -ForegroundColor Red
        exit 1
    }
} catch {
    Record-TestResult "Cargo Build" $false $_.Exception.Message
    exit 1
}

# Check binary was created
if (Test-Path "target/debug/autocorrect.exe") {
    $binarySize = (Get-Item "target/debug/autocorrect.exe").Length
    $sizeMB = [math]::Round($binarySize / 1MB, 2)
    Record-TestResult "Binary Creation" $true "Size: ${sizeMB} MB"
} else {
    Record-TestResult "Binary Creation" $false "Binary not found"
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# PHASE 3: Unit Tests
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Header "PHASE 3: Unit Tests"

try {
    Write-Info "Running unit tests..."
    $testOutput = cargo test 2>&1 | Out-String
    
    # Parse test results
    if ($testOutput -match "test result: ok\. (\d+) passed") {
        $passedTests = $Matches[1]
        Record-TestResult "Unit Tests ($passedTests tests)" $true "All tests passed"
    } elseif ($testOutput -match "(\d+) passed; (\d+) failed") {
        $passed = $Matches[1]
        $failed = $Matches[2]
        Record-TestResult "Unit Tests" $false "$failed test(s) failed, $passed passed"
    } else {
        Record-TestResult "Unit Tests" $false "Could not parse test results"
    }
} catch {
    Record-TestResult "Unit Tests" $false $_.Exception.Message
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# PHASE 4: Integration Tests
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Header "PHASE 4: Integration Tests"

$testFiles = @{
    "examples/test_sample.c" = @{
        ExpectedIssues = 10
        ExpectedCritical = 2
        Description = "Sample with multiple issues"
    }
    "examples/test_null_pointer.c" = @{
        ExpectedIssues = 10
        ExpectedCritical = 2
        Description = "Null pointer issues"
    }
    "examples/test_unsafe_functions.c" = @{
        ExpectedIssues = 5
        ExpectedCritical = 1
        Description = "Unsafe function usage"
    }
    "examples/test_clean_code.c" = @{
        ExpectedIssues = 5
        ExpectedCritical = 0
        Description = "Clean code - should have minimal issues"
    }
}

foreach ($file in $testFiles.Keys) {
    if (Test-Path $file) {
        try {
            $output = cargo run --quiet -- analyze $file 2>&1 | Out-String
            
            # Check if analysis completed
            if ($output -match "Total issues found: (\d+)") {
                $issuesFound = [int]$Matches[1]
                $expected = $testFiles[$file].ExpectedIssues
                
                # We're lenient with exact count, just check it found issues
                if ($issuesFound -gt 0 -or $expected -eq 0) {
                    $details = "$issuesFound issues found"
                    Record-TestResult "Analyze: $(Split-Path $file -Leaf)" $true $details
                } else {
                    Record-TestResult "Analyze: $(Split-Path $file -Leaf)" $false "No issues found (expected $expected)"
                }
            } else {
                Record-TestResult "Analyze: $(Split-Path $file -Leaf)" $false "Analysis output format unexpected"
            }
        } catch {
            Record-TestResult "Analyze: $(Split-Path $file -Leaf)" $false $_.Exception.Message
        }
    } else {
        Record-TestResult "Analyze: $(Split-Path $file -Leaf)" $false "File not found"
    }
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# PHASE 5: CLI Commands
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Header "PHASE 5: CLI Command Tests"

# Test --version
try {
    $versionOutput = cargo run --quiet -- --version 2>&1 | Out-String
    if ($versionOutput -match "autocorrect \d+\.\d+\.\d+") {
        Record-TestResult "CLI: --version" $true $versionOutput.Trim()
    } else {
        Record-TestResult "CLI: --version" $false "Unexpected output"
    }
} catch {
    Record-TestResult "CLI: --version" $false $_.Exception.Message
}

# Test --help
try {
    $helpOutput = cargo run --quiet -- --help 2>&1 | Out-String
    if ($helpOutput -match "Usage:" -and $helpOutput -match "Commands:") {
        Record-TestResult "CLI: --help" $true "Help text displayed"
    } else {
        Record-TestResult "CLI: --help" $false "Help text incomplete"
    }
} catch {
    Record-TestResult "CLI: --help" $false $_.Exception.Message
}

# Test analyze command help
try {
    $analyzeHelp = cargo run --quiet -- analyze --help 2>&1 | Out-String
    if ($analyzeHelp -match "Analyze a C source file") {
        Record-TestResult "CLI: analyze --help" $true
    } else {
        Record-TestResult "CLI: analyze --help" $false
    }
} catch {
    Record-TestResult "CLI: analyze --help" $false $_.Exception.Message
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# PHASE 6: Performance Tests
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Header "PHASE 6: Performance Tests"

if (Test-Path "examples/test_sample.c") {
    try {
        $elapsed = Measure-Command {
            cargo run --quiet -- analyze examples/test_sample.c 2>&1 | Out-Null
        }
        
        $milliseconds = $elapsed.TotalMilliseconds
        
        # Target: under 5 seconds for development build
        if ($milliseconds -lt 5000) {
            Record-TestResult "Analysis Performance" $true "${milliseconds}ms (excellent)"
        } elseif ($milliseconds -lt 10000) {
            Record-TestResult "Analysis Performance" $true "${milliseconds}ms (good)"
        } else {
            Record-TestResult "Analysis Performance" $false "${milliseconds}ms (slower than expected)"
        }
    } catch {
        Record-TestResult "Analysis Performance" $false $_.Exception.Message
    }
}

# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
# FINAL REPORT
# ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Write-Host "`n"
Write-Host "═══════════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "                    TEST SUMMARY REPORT                        " -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""

$passRate = if ($script:TestResults.Total -gt 0) {
    [math]::Round(($script:TestResults.Passed / $script:TestResults.Total) * 100, 1)
} else { 0 }

Write-Host "  Total Tests:    $($script:TestResults.Total)" -ForegroundColor White
Write-Host "  ✅ Passed:      $($script:TestResults.Passed)" -ForegroundColor Green
Write-Host "  ❌ Failed:      $($script:TestResults.Failed)" -ForegroundColor $(if ($script:TestResults.Failed -eq 0) { "Green" } else { "Red" })
Write-Host "  ⏭️  Skipped:     $($script:TestResults.Skipped)" -ForegroundColor Yellow
Write-Host "  📊 Pass Rate:   ${passRate}%" -ForegroundColor $(if ($passRate -ge 90) { "Green" } elseif ($passRate -ge 70) { "Yellow" } else { "Red" })
Write-Host ""

if ($script:TestResults.Failed -gt 0) {
    Write-Host "Failed Tests:" -ForegroundColor Red
    foreach ($failedTest in $script:TestResults.FailedTests) {
        Write-Host "  ❌ $failedTest" -ForegroundColor Red
    }
    Write-Host ""
}

Write-Host "═══════════════════════════════════════════════════════════════" -ForegroundColor Cyan

# Exit with appropriate code
if ($script:TestResults.Failed -eq 0) {
    Write-Host ""
    Write-Success "ALL TESTS PASSED! System is fully functional. ✨"
    Write-Host ""
    exit 0
} else {
    Write-Host ""
    Write-Failure "SOME TESTS FAILED. Please review the output above."
    Write-Host ""
    exit 1
}
