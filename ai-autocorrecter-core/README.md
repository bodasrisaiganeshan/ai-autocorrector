# AI Autocorrector - Core Engine

MCP-powered static analysis and auto-correction engine for C language.

## Architecture

```
src/
├── main.rs              # CLI entry point
├── lib.rs               # Module declarations
├── config.rs            # Configuration management (✅ Implemented)
├── validator.rs         # Pre-validation layer (TODO)
├── ast_builder.rs       # Incremental AST construction (TODO)
├── binary_encoder.rs    # Binary delta encoder (TODO)
├── mcp_connector.rs     # MCP communication (TODO)
├── diagnostic_decoder.rs # Error code to message mapping (TODO)
├── auto_fixer.rs        # Auto-fix engine (TODO)
├── reporter.rs          # Report generation (TODO)
└── error.rs             # Error types (TODO)
```

## Quick Start

```bash
# Build the project
cargo build

# Run with example
cargo run -- examples/test.c

# Auto-fix mode
cargo run -- examples/test.c --fix

# Tutor mode
cargo run -- examples/test.c --tutor

# Start dashboard
cargo run -- --dashboard
```

## Configuration

Create `.autocorrect.yaml` in your project root:

```yaml
banned_functions:
  - gets
  - strcpy
  - sprintf

custom_patterns:
  - pattern: "goto"
    severity: warning
    message: "Avoid goto statements per team guidelines"
  
severity_overrides:
  CERT-C-EXP34: critical

auto_fix:
  enabled: true
  min_confidence: 90
  categories:
    - syntax
    - security
  
tutor_mode:
  enabled: true
  show_examples: true
  gamification: true
```

## Development Phases

- [x] Phase 1.1: CLI interface
- [x] Phase 1.2: Configuration system
- [ ] Phase 1.3: AST builder
- [ ] Phase 1.4: Binary protocol
- [ ] Phase 2: MCP integration
- [ ] Phase 3: Auto-fix engine
- [ ] Phase 4: Dashboard backend
- [ ] Phase 5: Educational features

## Testing

```bash
# Run tests
cargo test

# Run benchmarks
cargo bench
```
