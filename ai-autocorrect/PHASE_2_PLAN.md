# Phase 2: Real MCP Integration

## Overview
Move from mock MCP servers to real socket-based communication with actual static analysis tools.

## Goals
1. Implement real MCP protocol communication
2. Integrate with existing tools (clang-tidy, cppcheck)
3. Add 40+ more diagnostic rules
4. Implement connection pooling
5. Add performance benchmarking

## Timeline: 2-3 weeks

---

## Step 1: MCP Protocol Research (Day 1-2)

### What is MCP?
- Model Context Protocol by Anthropic
- JSON-RPC based communication
- Supports stdio, SSE, and socket transports
- Current focus: stdio (pipe-based) communication

### MCP Message Format
```json
{
  "jsonrpc": "2.0",
  "method": "analyze",
  "params": {
    "code": "...",
    "language": "c",
    "rules": ["cert-c", "misra-c"]
  },
  "id": 1
}
```

---

## Step 2: Create MCP Server Wrapper (Day 3-5)

We'll create a wrapper that:
1. Takes existing tools (clang-tidy, cppcheck)
2. Exposes them via MCP protocol
3. Communicates via stdio pipes

### Architecture
```
Your Tool → Stdio Pipes → MCP Wrapper → clang-tidy/cppcheck
                ↓
         JSON-RPC Messages
                ↓
         Standardized Diagnostics
```

---

## Step 3: Implementation Tasks

### Task 1: Update Dependencies
Add to `Cargo.toml`:
- `serde_json` - JSON handling
- `tokio::process` - Process spawning
- `tokio::io` - Async I/O
- `uuid` - Request IDs

### Task 2: Real MCP Client
Replace mock implementation in `mcp.rs` with:
- Process spawning
- Stdio communication
- JSON-RPC message handling
- Error handling

### Task 3: MCP Server Implementations
Create simple MCP wrappers for:
- clang-tidy (CERT-C rules)
- cppcheck (general static analysis)
- Custom taint analysis

### Task 4: Rule Expansion
Add 40+ more diagnostic templates:
- CERT-C: 30 more rules
- MISRA-C: 10 more rules
- Custom security patterns

### Task 5: Connection Management
- Connection pooling
- Health checks
- Timeout handling
- Retry logic

---

## Step 4: Quick Win - Use Existing Tools

Before building full MCP wrappers, let's integrate existing tools directly:

### Option A: Direct Integration (Faster)
1. Call clang-tidy directly
2. Parse its JSON output
3. Convert to our diagnostic format

### Option B: MCP Wrapper (Proper)
1. Create Python/Node.js MCP servers
2. Wrap clang-tidy/cppcheck
3. Communicate via JSON-RPC

**Decision: Start with Option A, migrate to Option B**

---

## Implementation Plan

### Week 1: Direct Tool Integration
- Day 1-2: Add clang-tidy integration
- Day 3-4: Add cppcheck integration  
- Day 5: Parse and convert outputs
- Weekend: Testing

### Week 2: MCP Protocol
- Day 1-2: Implement JSON-RPC client
- Day 3-4: Create Python MCP wrappers
- Day 5: Integrate with Rust client
- Weekend: Testing

### Week 3: Enhancement
- Day 1-2: Add 40+ diagnostic rules
- Day 3-4: Connection pooling
- Day 5: Performance optimization
- Weekend: Benchmarking

---

## Current Status

✅ Phase 1 Complete:
- Mock MCP implementation
- Binary encoding
- Report generation

🚧 Phase 2 Starting:
- Real tool integration
- MCP protocol
- Rule expansion

---

## Success Criteria

- [ ] clang-tidy integration working
- [ ] cppcheck integration working
- [ ] JSON-RPC communication functional
- [ ] 50+ diagnostic rules total
- [ ] Connection pooling working
- [ ] Performance benchmarks complete
- [ ] Sub-10ms latency achieved

---

## Let's Start!

We'll begin with the easiest path:
1. Add clang-tidy as a dependency
2. Call it directly from Rust
3. Parse its output
4. Convert to our format

Ready to implement?
