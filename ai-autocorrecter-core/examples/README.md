# Test Examples

This directory contains C code examples designed to test various error detection capabilities.

## Test Files

| File | Error Type | Description |
|------|------------|-------------|
| `01_syntax_errors.c` | Syntax | Missing semicolons |
| `02_null_pointer.c` | Memory Safety | Null pointer dereference, use-after-free |
| `03_memory_leak.c` | Memory Management | Memory leaks (malloc without free) |
| `04_unsafe_functions.c` | Security | Deprecated/unsafe functions (CERT-C) |
| `05_format_errors.c` | Type Safety | Printf format specifier mismatches |
| `06_buffer_overflow.c` | Security | Buffer overflow, array bounds violations |
| `07_clean_code.c` | None | Clean code following best practices |

## Expected Detections

### 01_syntax_errors.c
- ❌ Line 6: Missing semicolon
- ❌ Line 9: Missing semicolon  
- ❌ Line 11: Missing semicolon

### 02_null_pointer.c
- ❌ Line 9: Null pointer dereference (CERT-C EXP34-C)
- ❌ Line 18: Use-after-free vulnerability

### 03_memory_leak.c
- ❌ Line 9: Memory leak (malloc without free)
- ❌ Line 19: Memory leak (malloc without free)

### 04_unsafe_functions.c
- ❌ Line 11: `gets()` is deprecated (CERT-C FIO34-C)
- ❌ Line 17: `strcpy()` without bounds check
- ❌ Line 21: `sprintf()` without bounds check (buffer overflow)

### 05_format_errors.c
- ❌ Line 12: Format mismatch (%d for float)
- ❌ Line 15: Format mismatch (%f for int)
- ❌ Line 18: Format mismatch (%c for int)
- ❌ Line 21: Format mismatch (%s for double)

### 06_buffer_overflow.c
- ❌ Line 9: Array index out of bounds (i <= 5 instead of i < 5)
- ❌ Line 16: Buffer overflow (strcpy)
- ❌ Line 20: Array index out of bounds (15 iterations for size 10)

### 07_clean_code.c
- ✅ No errors expected (this is the control test)

## Running Tests

```bash
# Test individual file
cargo run -- examples/01_syntax_errors.c

# Test with auto-fix
cargo run -- examples/01_syntax_errors.c --fix

# Test with tutor mode
cargo run -- examples/04_unsafe_functions.c --tutor

# Test all files
cargo run -- examples/*.c
```

## Benchmark Comparison

Compare our tool against industry standards:

```bash
# cppcheck
cppcheck examples/04_unsafe_functions.c

# clang-tidy (requires compile_commands.json)
clang-tidy examples/04_unsafe_functions.c --

# Our tool
cargo run -- examples/04_unsafe_functions.c
```

## Expected Performance Targets

Based on our project plan:

| Metric | Target | Notes |
|--------|--------|-------|
| Latency | < 10ms | For incremental scans |
| Payload Size | ~0.6 KB | vs. 8-12 KB for competitors |
| Accuracy | > 92% | Matching clang-tidy |
| False Positives | < 8% | Lower than cppcheck |

## Contributing New Tests

When adding new test files:

1. Follow naming: `XX_error_type.c`
2. Add comments explaining each error
3. Update this README
4. Add expected detections above
