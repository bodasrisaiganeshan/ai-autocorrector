# Testing Guide - AI Autocorrector

This directory contains automated test scripts to validate the AI autocorrector system.

## Available Test Scripts

### 1. `run-all-tests.ps1` - Comprehensive Test Suite

**Purpose**: Complete system validation  
**Duration**: ~30-60 seconds  
**Use When**: Before commits, before demos, before submission

**What it tests:**
- ✅ Environment (Rust, Cargo, analyzers)
- ✅ Project structure
- ✅ Build compilation
- ✅ All 30 unit tests
- ✅ Integration tests (4 C files)
- ✅ CLI commands (--version, --help, analyze)
- ✅ Performance metrics

**Run:**
```powershell
./run-all-tests.ps1
```

**Expected Output:**
```
━━━ PHASE 1: Environment Validation ━━━
✅ Rust Compiler
✅ Cargo Package Manager
✅ clang-tidy Analyzer
✅ cppcheck Analyzer
...

═══════════════════════════════════════
        TEST SUMMARY REPORT
═══════════════════════════════════════
  Total Tests:    40+
  ✅ Passed:      40+
  ❌ Failed:      0
  📊 Pass Rate:   100%

✅ ALL TESTS PASSED! System is fully functional. ✨
```

---

### 2. `quick-test.ps1` - Fast Validation

**Purpose**: Quick smoke test  
**Duration**: ~5-10 seconds  
**Use When**: During development, rapid iteration

**What it tests:**
- ✅ Build compiles
- ✅ Unit tests pass
- ✅ Basic analysis works

**Run:**
```powershell
./quick-test.ps1
```

**Expected Output:**
```
🚀 Quick Test - AI Autocorrector

1️⃣  Building... ✅
2️⃣  Unit tests... ✅
3️⃣  Analysis... ✅

✨ All quick tests passed!
```

---

## Manual Testing Commands

### Unit Tests Only
```powershell
cargo test
```

### Build Only
```powershell
cargo build
```

### Specific File Analysis
```powershell
cargo run -- analyze examples/test_sample.c
cargo run -- analyze examples/test_null_pointer.c
cargo run -- analyze examples/test_clean_code.c
```

### Performance Measurement
```powershell
Measure-Command { cargo run --quiet -- analyze examples/test_sample.c }
```

---

## Test Files

Located in `examples/`:

| File | Purpose | Expected Issues |
|------|---------|-----------------|
| `test_sample.c` | Multiple error types | 10-15 issues |
| `test_null_pointer.c` | Pointer safety | 10-15 issues |
| `test_unsafe_functions.c` | Deprecated functions | 5-10 issues |
| `test_memory_leak.c` | Memory management | 5-10 issues |
| `test_format_mismatch.c` | Format specifiers | 5-10 issues |
| `test_clean_code.c` | Control (clean) | 0-5 issues |

---

## Continuous Integration

### For GitHub Actions (future)
```yaml
- name: Run Tests
  run: pwsh ./run-all-tests.ps1
```

### For Local CI/CD
```powershell
# Add to your pre-commit hook:
./quick-test.ps1
```

---

## Troubleshooting

### "Tests failed during build"
```powershell
# Clean and rebuild
cargo clean
cargo build
./run-all-tests.ps1
```

### "clang-tidy or cppcheck not found"
These are optional. Tests will mark them as skipped but won't fail.

To install:
```powershell
winget install LLVM.LLVM        # For clang-tidy
winget install Cppcheck.Cppcheck
```

### "Permission denied" on scripts
```powershell
# Enable script execution (run as Administrator)
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

---

## Test Success Criteria

### For University Submission
- ✅ All unit tests passing (30/30)
- ✅ All integration tests passing
- ✅ Build successful
- ✅ CLI commands working
- ✅ Performance < 5 seconds

### For Demonstration
- ✅ Quick test passes
- ✅ Analysis shows expected output
- ✅ Reports are color-coded and readable

---

## Adding New Tests

### Add a new C test file:
1. Create `examples/test_newfeature.c`
2. Add to `$testFiles` in `run-all-tests.ps1`
3. Specify expected issue count
4. Run full test suite

### Add a new unit test:
1. Add test function in appropriate `src/*.rs` file
2. Use `#[test]` attribute
3. Run `cargo test` to verify

---

## Expected Test Results (as of Dec 2025)

### Unit Tests
```
running 30 tests
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured
```

### Integration Tests
- `test_sample.c`: 15 issues (3 critical, 5 warnings, 7 info)
- `test_null_pointer.c`: 15 issues (3 critical, 4 warnings, 8 info)
- `test_clean_code.c`: 9 issues (0 critical, 2 warnings, 7 info)

### Performance
- Analysis time: < 1 second per file
- Binary size: ~4 MB
- Compression: 95% (verified)

---

## Quick Reference

| Command | Purpose |
|---------|---------|
| `./run-all-tests.ps1` | Full test suite |
| `./quick-test.ps1` | Fast validation |
| `cargo test` | Unit tests only |
| `cargo build` | Build only |
| `cargo run -- analyze FILE` | Analyze specific file |

---

**Status**: ✅ All automated tests implemented and working  
**Last Updated**: December 2025  
**Test Coverage**: Comprehensive (40+ tests)
