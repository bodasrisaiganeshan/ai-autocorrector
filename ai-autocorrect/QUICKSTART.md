# Quick Start - 5 Minutes to Running

## Step 1: Install Rust (if not installed)

### Windows
```powershell
# Open PowerShell and run:
winget install Rustlang.Rustup
# OR download from: https://rustup.rs/
```

### macOS/Linux
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:
```bash
cargo --version
```

## Step 2: Build the Project

```bash
cd ai-autocorrect
cargo build
```

First build will take 2-3 minutes (downloads dependencies).

## Step 3: Run Your First Analysis

```bash
cargo run -- analyze examples/test_sample.c
```

You should see colorful output with detected issues!

## Step 4: Try Other Examples

```bash
# Test null pointer detection
cargo run -- analyze examples/test_null_pointer.c

# Test unsafe function detection
cargo run -- analyze examples/test_unsafe_functions.c

# Test clean code (should pass)
cargo run -- analyze examples/test_clean_code.c
```

## Step 5: Create Your Own Test File

Create `mytest.c`:
```c
#include <stdio.h>

int main() {
    char buf[10];
    gets(buf);  // This will be flagged as unsafe!
    return 0;
}
```

Analyze it:
```bash
cargo run -- analyze mytest.c
```

## Next Steps

- Read `docs/GETTING_STARTED.md` for detailed guide
- Check `TODO.md` to see what features are coming
- Customize `.autocorrect.yaml` for your project
- Run `cargo run -- --help` for all options

## Troubleshooting

**Error: "cargo: command not found"**
- Restart your terminal after installing Rust
- Or manually add to PATH: `~/.cargo/bin`

**Compilation errors**
- Ensure you have a C compiler installed (gcc, clang, or MSVC)
- Windows: Install Visual Studio Build Tools

**Need help?**
- Check `INSTALL.md` for detailed instructions
- Check `TODO.md` for known issues

---

**That's it! You're ready to start analyzing C code! 🚀**
