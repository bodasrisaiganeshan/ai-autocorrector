# Getting Started Guide

## Introduction

Welcome to AI-Autocorrect! This guide will help you get up and running quickly.

## Your First Analysis

### Step 1: Create a test C file

Create a file named `hello.c`:

```c
#include <stdio.h>

int main() {
    int x;  // Uninitialized variable
    printf("x = %d\n", x);
    return 0;
}
```

### Step 2: Run the analyzer

```bash
cargo run -- analyze hello.c
```

### Step 3: Review the output

You should see something like:

```
✓ Pre-validation passed
✓ AST constructed
✓ Binary delta encoded: 245 bytes
✓ MCP analysis complete: 3 issues found

=== Analysis Report ===
  Critical: 2
  Unsafe: 0
  Warnings: 1
  Info: 0

[CRITICAL] Issue #1 Line 5:10
  Null pointer may be dereferenced
  Rule: CERT-C (EXP34-C)
  Confidence: 92%
  
  Code:
       3 |
       4 | int main() {
    →  5 |     int x;
       6 |     printf("x = %d\n", x);
       7 | }
  
  Why: Dereferencing a null pointer causes undefined behavior
  Fix: Validate pointer before usage: if (ptr != NULL) { ... }
```

## Understanding the Output

### Severity Levels

- **Critical** 🔴: Must fix immediately (security issues, crashes)
- **Unsafe** 🟡: Potentially dangerous (memory issues)
- **Warning** 🟠: Should fix (correctness issues)
- **Info** 🔵: Style suggestions

### Confidence Scores

- **90-100%**: High confidence, safe to auto-fix
- **70-89%**: Medium confidence, review before fixing
- **Below 70%**: Low confidence, manual review required

### Rule Sources

- **CERT-C**: SEI CERT C Coding Standard (security-focused)
- **MISRA-C**: Safety-critical embedded systems rules
- **Compiler**: Standard compiler warnings/errors

## Configuration

### Create `.autocorrect.yaml`

Customize the analyzer for your project:

```yaml
banned_functions:
  - gets
  - strcpy
  - sprintf

custom_patterns:
  - pattern: "goto"
    severity: warning
    message: "Avoid goto statements"

mcp_servers:
  - name: cert-c
    endpoint: unix:///tmp/mcp-cert.sock
    enabled: true
```

### Load your configuration

```bash
cargo run -- --config .autocorrect.yaml analyze hello.c
```

## Common Use Cases

### 1. Check a single file

```bash
cargo run -- analyze src/main.c
```

### 2. Generate a report file

```bash
cargo run -- analyze src/main.c --output report.txt
```

### 3. Analyze with verbose output

```bash
cargo run -- -v analyze src/main.c
```

### 4. Check version

```bash
cargo run -- version
```

## Example: Fixing Common Issues

### Issue: Uninitialized Variable

**Before:**
```c
int x;
printf("%d\n", x);
```

**After:**
```c
int x = 0;  // Initialize to zero
printf("%d\n", x);
```

### Issue: Unsafe gets()

**Before:**
```c
char buffer[10];
gets(buffer);
```

**After:**
```c
char buffer[10];
fgets(buffer, sizeof(buffer), stdin);
```

### Issue: Null Pointer Dereference

**Before:**
```c
int *ptr = NULL;
*ptr = 10;
```

**After:**
```c
int *ptr = malloc(sizeof(int));
if (ptr != NULL) {
    *ptr = 10;
}
```

## Best Practices

### 1. Run analysis frequently
- Before commits
- After major changes
- In CI/CD pipeline

### 2. Fix critical issues first
- Security vulnerabilities
- Memory safety issues
- Then warnings and style

### 3. Use custom rules
- Enforce team coding standards
- Ban problematic functions
- Override severity as needed

### 4. Understand the rules
- Read linked standards (CERT-C, MISRA-C)
- Learn why issues are flagged
- Don't just silence warnings

## Next Steps

1. **Explore Examples**: Check `examples/` folder for more test cases
2. **Read Architecture**: See `ARCHITECTURE.md` for system design
3. **Contribute**: Add more diagnostic templates in `diagnostic.rs`
4. **Advanced Features**: Coming soon (auto-fix, dashboard, tutor mode)

## Getting Help

### Documentation
- `README.md`: Project overview
- `ARCHITECTURE.md`: Technical design
- `INSTALL.md`: Installation guide

### Command Help
```bash
cargo run -- --help
cargo run -- analyze --help
```

### Troubleshooting
See `INSTALL.md` for common issues and solutions.

## Example Workflow

```bash
# 1. Write code
vim myprogram.c

# 2. Analyze
cargo run -- analyze myprogram.c

# 3. Fix issues
vim myprogram.c

# 4. Re-analyze
cargo run -- analyze myprogram.c

# 5. Generate final report
cargo run -- analyze myprogram.c --output final-report.txt
```

Happy coding! 🚀
