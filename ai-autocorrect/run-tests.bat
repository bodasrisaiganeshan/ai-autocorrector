# Automated Test Runner - AI Autocorrector
# Simple batch file for comprehensive testing

@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   AI AUTOCORRECTOR - AUTOMATED TEST SUITE
echo ============================================
echo.

set TESTS_PASSED=0
set TESTS_FAILED=0
set TOTAL_TESTS=0

echo [1/6] Checking Environment...
where cargo >nul 2>&1
if errorlevel 1 (
    echo [FAIL] Cargo not found
    set /a TESTS_FAILED+=1
) else (
    echo [PASS] Cargo found
    set /a TESTS_PASSED+=1
)
set /a TOTAL_TESTS+=1

echo.
echo [2/6] Building Project...
cargo build --quiet 2>nul
if errorlevel 1 (
    echo [FAIL] Build failed
    set /a TESTS_FAILED+=1
) else (
    echo [PASS] Build successful
    set /a TESTS_PASSED+=1
)
set /a TOTAL_TESTS+=1

echo.
echo [3/6] Running Unit Tests...
cargo test --quiet 2>nul | find "test result: ok" >nul
if errorlevel 1 (
    echo [FAIL] Some unit tests failed
    set /a TESTS_FAILED+=1
    cargo test 2>&1
) else (
    echo [PASS] All unit tests passed
    set /a TESTS_PASSED+=1
)
set /a TOTAL_TESTS+=1

echo.
echo [4/6] Testing CLI Commands...
cargo run --quiet -- --version 2>nul | find "autocorrect" >nul
if errorlevel 1 (
    echo [FAIL] Version command failed
    set /a TESTS_FAILED+=1
) else (
    echo [PASS] Version command works
    set /a TESTS_PASSED+=1
)
set /a TOTAL_TESTS+=1

echo.
echo [5/6] Testing Analysis (Sample File)...
if exist examples\test_sample.c (
    cargo run --quiet -- analyze examples\test_sample.c 2>nul | find "Total issues found" >nul
    if errorlevel 1 (
        echo [FAIL] Analysis failed
        set /a TESTS_FAILED+=1
    ) else (
        echo [PASS] Analysis working
        set /a TESTS_PASSED+=1
    )
) else (
    echo [SKIP] Test file not found
)
set /a TOTAL_TESTS+=1

echo.
echo [6/6] Testing Analysis (Clean Code)...
if exist examples\test_clean_code.c (
    cargo run --quiet -- analyze examples\test_clean_code.c 2>nul | find "Total issues found" >nul
    if errorlevel 1 (
        echo [FAIL] Analysis failed
        set /a TESTS_FAILED+=1
    ) else (
        echo [PASS] Analysis working
        set /a TESTS_PASSED+=1
    )
) else (
    echo [SKIP] Test file not found
)
set /a TOTAL_TESTS+=1

echo.
echo ============================================
echo                TEST SUMMARY
echo ============================================
echo   Total Tests:  %TOTAL_TESTS%
echo   Passed:       %TESTS_PASSED%
echo   Failed:       %TESTS_FAILED%
echo ============================================
echo.

if %TESTS_FAILED% equ 0 (
    echo [SUCCESS] All tests passed! ✓
    exit /b 0
) else (
    echo [FAILURE] Some tests failed!
    exit /b 1
)
