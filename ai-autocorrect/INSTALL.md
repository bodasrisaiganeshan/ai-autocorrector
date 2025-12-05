# Installation Guide

## Prerequisites

### Install Rust

This project requires Rust 1.70 or later.

#### Windows
```powershell
# Download and run rustup-init.exe from https://rustup.rs/
# Or use winget:
winget install Rustlang.Rustup
```

#### macOS/Linux
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Verify Installation
```bash
rustc --version
cargo --version
```

## Building the Project

### 1. Clone the repository
```bash
git clone https://github.com/yourusername/ai-autocorrect.git
cd ai-autocorrect
```

### 2. Build the project
```bash
# Debug build (faster compilation, slower runtime)
cargo build

# Release build (slower compilation, optimized runtime)
cargo build --release
```

### 3. Run tests
```bash
cargo test
```

### 4. Run the analyzer
```bash
# Using cargo run (debug mode)
cargo run -- analyze examples/test_sample.c

# Using the compiled binary (release mode)
./target/release/autocorrect analyze examples/test_sample.c
```

## Quick Start

### Analyze a single file
```bash
cargo run -- analyze mycode.c
```

### Save report to file
```bash
cargo run -- analyze mycode.c --output report.txt
```

### Enable verbose logging
```bash
cargo run -- -v analyze mycode.c
```

### Use custom configuration
```bash
cargo run -- --config .autocorrect.yaml analyze mycode.c
```

## Development Setup

### IDE Support

#### Visual Studio Code
1. Install "rust-analyzer" extension
2. Open the `ai-autocorrect` folder
3. Press F5 to debug

#### JetBrains IDEs (CLion, IntelliJ IDEA)
1. Install "Rust" plugin
2. Open the project
3. Wait for indexing to complete

### Running in Development Mode
```bash
# Watch mode (auto-rebuild on changes)
cargo install cargo-watch
cargo watch -x 'run -- analyze examples/test_sample.c'
```

## Troubleshooting

### Issue: "cargo: command not found"
**Solution**: Add Rust to your PATH. On Windows, restart your terminal after installing Rust.

### Issue: Compilation errors about tree-sitter
**Solution**: Ensure you have a C compiler installed:
- Windows: Install Visual Studio Build Tools
- macOS: Install Xcode Command Line Tools (`xcode-select --install`)
- Linux: Install gcc/g++ (`sudo apt install build-essential`)

### Issue: "Permission denied" on Linux/macOS
**Solution**: 
```bash
chmod +x target/release/autocorrect
```

## System Requirements

- **OS**: Windows 10+, macOS 10.15+, Linux (any modern distro)
- **RAM**: 2GB minimum, 4GB recommended
- **Disk**: 500MB for project + dependencies
- **CPU**: Any modern x86_64 or ARM64 processor

## Next Steps

After installation:
1. Read `README.md` for usage examples
2. Check `ARCHITECTURE.md` for system design
3. Explore `examples/` folder for sample C files
4. Customize `.autocorrect.yaml` for your project

## Getting Help

- Check documentation in `/docs` folder
- Run `cargo run -- --help` for CLI options
- Report issues on GitHub
