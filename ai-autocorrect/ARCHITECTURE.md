# Architecture Documentation

## System Overview

The AI-Autocorrect system is built with a modular architecture following the MCP (Model Context Protocol) paradigm for static analysis.

## Core Components

### 1. Pre-Validation Layer (`prevalidation.rs`)
- **Purpose**: Quick syntax validation before expensive AST parsing
- **Checks**:
  - Unmatched quotes (string/char literals)
  - Balanced braces, brackets, parentheses
  - Basic structural integrity
- **Benefit**: Fail-fast for malformed input

### 2. AST Builder (`ast.rs`)
- **Purpose**: Incremental Abstract Syntax Tree construction
- **Technology**: tree-sitter (incremental parsing library)
- **Features**:
  - Full AST on first parse
  - Delta updates on subsequent changes
  - Extracts functions, variables, types
- **Output**: Structured tree representation

### 3. Binary Delta Encoder (`encoder.rs`)
- **Purpose**: Efficient AST transmission to MCP servers
- **Format**:
  ```
  [start_line: 2 bytes]
  [end_line: 2 bytes]
  [payload_len: 2 bytes]
  [payload: N bytes]
  ```
- **Advantages**:
  - ~95% smaller than JSON
  - Fixed-width packets
  - Machine-friendly parsing

### 4. MCP Connector (`mcp.rs`)
- **Purpose**: Interface with static analysis servers
- **Design**: 
  - Persistent socket connections
  - Multi-server querying (CERT-C, MISRA-C, etc.)
  - Async/parallel requests
- **Current State**: Mock implementation for testing
- **Future**: Real MCP server integration

### 5. Diagnostic Decoder (`diagnostic.rs`)
- **Purpose**: Local error code → human message mapping
- **Design**:
  - Template-based expansion
  - Severity ranking
  - Confidence scoring
- **Storage**: In-memory HashMap (future: load from files)

### 6. Report Generator (`report.rs`)
- **Purpose**: Format diagnostics for human consumption
- **Features**:
  - Color-coded console output
  - Source code context (±2 lines)
  - Severity summaries
  - Fix suggestions
- **Output Formats**: Console, Markdown, plain text

## Data Flow

```
User C Code
    ↓
[Pre-Validation]
    ↓
[Incremental AST Builder]
    ↓
[Binary Delta Encoder]
    ↓
[Persistent MCP Connector] ←→ Multiple MCP Servers
    ↓                          (CERT-C, MISRA-C, Taint)
[Binary Diagnostic Stream]
    ↓
[Local Diagnostic Decoder]
    ↓
[Severity Ranking]
    ↓
[Report Generator]
    ↓
Console / File Output
```

## Design Principles

### 1. **Separation of Concerns**
- Analysis logic in MCP servers (external)
- Only UI/formatting in local tool

### 2. **Performance First**
- Binary protocols (no JSON overhead)
- Incremental parsing (no full re-parse)
- Persistent connections (no handshake delay)

### 3. **Deterministic Results**
- No LLM involvement in detection
- Formal rule engines only
- Reproducible diagnostics

### 4. **Modular Extensibility**
- Add new MCP servers without code changes
- Swap parsers for different languages
- Plug-in architecture

## Technology Stack

- **Language**: Rust (memory safety, performance)
- **Parser**: tree-sitter (incremental C parsing)
- **Async**: tokio (async MCP connections)
- **CLI**: clap (command-line interface)
- **Config**: serde + YAML (configuration files)

## Future Enhancements

### Phase 2: Real MCP Integration
- Socket/pipe communication
- Authentication & encryption
- Connection pooling
- Load balancing

### Phase 3: Auto-Fix Engine
- Confidence-based filtering (≥90%)
- AST-level transformations
- Backup file creation
- Dry-run mode

### Phase 4: Visual Dashboard
- React + Vite frontend
- WebSocket real-time updates
- Code health metrics
- Hotspot visualization

### Phase 5: Educational Features
- Tutor mode explanations
- Standards documentation links
- Interactive learning
- Gamification

## Testing Strategy

- **Unit Tests**: Each module independently
- **Integration Tests**: Full pipeline tests
- **Performance Tests**: Latency benchmarks
- **Accuracy Tests**: Known-bad code samples

## Deployment

### Development
```bash
cargo run -- analyze examples/test_sample.c
```

### Production
```bash
cargo build --release
./target/release/autocorrect analyze file.c
```

### CI/CD
```bash
autocorrect analyze src/ --ci --fail-on=critical
```

## Configuration

Configuration via `.autocorrect.yaml`:
- Custom banned functions
- Severity overrides
- MCP server endpoints
- Auto-fix settings

## Contributing

See module-level documentation in each `.rs` file for implementation details.
