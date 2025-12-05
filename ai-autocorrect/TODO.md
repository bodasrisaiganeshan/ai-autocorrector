# TODO List - Implementation Roadmap

## Phase 1: Core Engine ✅ (Current - Weeks 1-4)

### Completed ✅
- [x] Project structure and Cargo.toml
- [x] CLI interface with clap
- [x] Configuration system (.autocorrect.yaml)
- [x] Pre-validation layer
- [x] AST builder with tree-sitter
- [x] Binary delta encoder
- [x] Mock MCP connector
- [x] Diagnostic decoder with templates
- [x] Report generator with color output
- [x] Basic documentation

### In Progress 🚧
- [ ] Compile and test the core engine
- [ ] Add more diagnostic templates
- [ ] Improve AST information extraction
- [ ] Test with real C code samples

### Remaining
- [ ] Incremental AST updates (delta detection)
- [ ] File watching functionality
- [ ] Error handling improvements
- [ ] Performance profiling

---

## Phase 2: Real MCP Integration (Weeks 5-6)

### Backend
- [ ] Real socket/pipe communication
- [ ] MCP protocol implementation
- [ ] Connection pooling
- [ ] Async parallel querying
- [ ] Timeout and retry logic
- [ ] Authentication support

### MCP Servers
- [ ] Create wrapper for clang-tidy
- [ ] Create wrapper for cppcheck
- [ ] CERT-C rule server (research existing tools)
- [ ] MISRA-C rule server (research existing tools)
- [ ] Custom taint analysis server

### Testing
- [ ] Integration tests with real MCP servers
- [ ] Benchmark latency targets (<10ms)
- [ ] Load testing

---

## Phase 3: Auto-Fix Engine (Weeks 7-8)

### Core Features
- [ ] Fix template system
- [ ] AST transformation engine
- [ ] Confidence filtering (≥90%)
- [ ] Backup file creation
- [ ] Undo/rollback support

### CLI Flags
- [ ] `--fix` flag implementation
- [ ] `--fix-preview` (dry-run mode)
- [ ] `--fix-category` (selective fixing)
- [ ] Interactive fix mode

### Fix Categories
- [ ] Syntax fixes (semicolons, braces)
- [ ] Memory safety (null checks, initialization)
- [ ] API replacements (gets→fgets)
- [ ] Format specifier corrections

### Testing
- [ ] Before/after comparison tests
- [ ] Ensure no code breakage
- [ ] Edge case handling

---

## Phase 4: Visual Dashboard (Weeks 9-10)

### Frontend Setup
- [ ] React + Vite project initialization
- [ ] Component structure
- [ ] WebSocket server in Rust
- [ ] Real-time data streaming

### Dashboard Components
- [ ] Code health score calculation
- [ ] Error distribution charts (Chart.js)
- [ ] File hotspot heatmap
- [ ] Trend analysis graphs
- [ ] Fix history timeline

### UI/UX
- [ ] Glassmorphism design
- [ ] Dark/light theme toggle
- [ ] Responsive layout
- [ ] Interactive code diff viewer

---

## Phase 5: Educational Features (Weeks 11-12)

### Tutor Mode
- [ ] `--tutor` flag
- [ ] Extended explanations
- [ ] Links to C standards
- [ ] Visual examples (good vs bad code)
- [ ] Mini-tutorials for common mistakes

### Gamification
- [ ] Clean code streak counter
- [ ] Achievement system
- [ ] Progress tracking
- [ ] Leaderboard (team mode)

### Content
- [ ] Write educational content for each rule
- [ ] Create mini-tutorials
- [ ] Link to external resources (CERT-C, MISRA-C docs)

---

## Phase 6: Testing & Benchmarking (Weeks 13-14)

### Test Suite
- [ ] Unit tests for all modules
- [ ] Integration tests (end-to-end)
- [ ] Regression tests
- [ ] Edge case tests

### Performance Benchmarks
- [ ] Latency measurements
- [ ] Memory usage profiling
- [ ] Comparison with cppcheck
- [ ] Comparison with clang-tidy
- [ ] Large project tests (SQLite, Linux kernel modules)

### Accuracy Validation
- [ ] Known-bad code samples
- [ ] False positive analysis
- [ ] False negative analysis
- [ ] Precision/recall metrics

---

## Phase 7: Polish & Presentation (Weeks 15-16)

### Documentation
- [ ] Complete README with examples
- [ ] API documentation
- [ ] User manual (PDF)
- [ ] Architecture diagrams
- [ ] Video tutorial

### Deployment
- [ ] CI/CD setup (GitHub Actions)
- [ ] Binary releases (Windows, macOS, Linux)
- [ ] Docker image
- [ ] Installation script

### Academic Deliverables
- [ ] Project report (IEEE format)
- [ ] Presentation slides
- [ ] Demo video (5-10 min)
- [ ] Benchmarking report
- [ ] Viva preparation notes

---

## Future Enhancements (Post-Submission)

### Language Support
- [ ] C++ support (swap parser)
- [ ] C23 standard features
- [ ] Preprocessor handling

### IDE Integration
- [ ] VS Code extension
- [ ] JetBrains plugin
- [ ] Vim/Neovim integration
- [ ] Language Server Protocol (LSP)

### CI/CD Integration
- [ ] GitHub Actions integration
- [ ] GitLab CI integration
- [ ] Jenkins plugin
- [ ] Pre-commit hooks

### Advanced Features
- [ ] Machine learning for confidence scoring
- [ ] Team analytics dashboard
- [ ] Code review integration
- [ ] Custom rule DSL

---

## Immediate Next Steps (This Week)

1. **Install Rust** (if not already installed)
2. **Compile the project**: `cargo build`
3. **Run tests**: `cargo test`
4. **Test with sample file**: `cargo run -- analyze examples/test_sample.c`
5. **Fix any compilation errors**
6. **Add more diagnostic templates** in `diagnostic.rs`
7. **Create more test C files** in `examples/`

---

## Known Issues / Blockers

- [ ] Rust not installed on development machine → See INSTALL.md
- [ ] Need more CERT-C and MISRA-C rule mappings
- [ ] Tree-sitter C grammar might need updates for C23
- [ ] MCP servers need to be researched/implemented

---

## Questions to Address

- What MCP servers are available for C analysis?
- Should we build custom MCP servers or wrap existing tools?
- What's the best way to handle incremental parsing?
- How to test without real MCP infrastructure initially?

---

**Last Updated**: December 2024  
**Current Phase**: Phase 1 (Core Engine - 90% complete)
