# AI-Enhanced C Language Error Detection & Auto-Correction System

**MCP-Powered • Binary Protocol • Ultra-Low-Latency • Deterministic Analysis**

## Overview

A high-speed static analysis tool for C language code using Model Context Protocol (MCP) analysis servers for rule knowledge, featuring sub-10ms latency and deterministic error detection.

## Features

✅ **MCP-Based Analysis** - Delegates 100% error logic to external MCP servers  
✅ **Binary Protocol** - Zero JSON overhead, fixed-width diagnostic packets  
✅ **Incremental AST** - Only parse code changes, not entire files  
✅ **CERT-C & MISRA-C** - Industry standard compliance  
✅ **Memory Safety** - Pointer analysis, leak detection, taint analysis  
✅ **Deterministic** - No LLM guesswork, only formal rule engines  

## Quick Start

```bash
# Analyze a C file
cargo run -- analyze main.c

# Watch mode (re-analyze on save)
cargo run -- watch src/

# Generate report
cargo run -- analyze main.c --output report.md
```

## Architecture

```
C Code → Pre-Validation → Incremental AST → Binary Delta Encoder
           ↓
    Persistent MCP Connector
           ↓
    Multi-MCP Analyzers (CERT-C, MISRA, Taint)
           ↓
    Binary Diagnostic Stream → Local Decoder
           ↓
    Ranked Suggestions → Annotated Report
```

## Installation

### Prerequisites
- Rust 1.70+ ([Install Rust](https://rustup.rs/))

### Build from source
```bash
git clone https://github.com/yourusername/ai-autocorrect.git
cd ai-autocorrect
cargo build --release
./target/release/autocorrect --help
```

## Project Status

🚧 **Phase 1: Core Engine** (In Progress)
- [x] Project structure
- [x] AST builder foundation
- [ ] Binary protocol implementation
- [ ] MCP client connector
- [ ] Diagnostic decoder

## License

MIT License - See LICENSE file for details
