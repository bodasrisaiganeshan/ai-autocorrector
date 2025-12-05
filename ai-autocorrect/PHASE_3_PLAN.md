# Phase 3: Auto-Fix Engine

## Overview
Add automatic code correction capabilities with confidence-based filtering and safety mechanisms.

## Goals
1. Implement AST-level code transformations
2. Add confidence-based filtering (≥90%)
3. Create backup files before modifications
4. Add `--fix` command flag
5. Support dry-run mode (`--fix-preview`)
6. Implement 10+ common fixes

## Timeline: 1-2 weeks

---

## Step 1: Auto-Fix Architecture (Day 1-2)

### Core Components

```
User runs: cargo run -- analyze file.c --fix
    ↓
Analyze & Detect Issues (existing)
    ↓
Filter by Confidence (≥90%)
    ↓
Group by Fix Type
    ↓
Create Backup (file.c.backup)
    ↓
Apply Fixes (AST transformations)
    ↓
Write Fixed Code
    ↓
Generate Fix Report
```

### Key Principles
1. **Safety First**: Always backup before modifying
2. **Conservative**: Only high-confidence (≥90%) fixes
3. **Reversible**: Keep backups, allow undo
4. **Transparent**: Show what was changed
5. **Testable**: Verify fixes don't break code

---

## Step 2: Fixable Issue Categories

### Category 1: Syntax Fixes (Confidence: 100%)
- Missing semicolons
- Unmatched braces
- Missing return statements

### Category 2: Security Fixes (Confidence: 95%)
- Replace `gets()` with `fgets()`
- Replace `strcpy()` with `strncpy()`
- Replace `sprintf()` with `snprintf()`
- Add null pointer checks

### Category 3: Memory Safety (Confidence: 90%)
- Add `free()` calls for malloc
- Initialize variables
- Add bounds checks

### Category 4: Format Fixes (Confidence: 95%)
- Fix printf format specifiers
- Match types to formats

---

## Step 3: Implementation Tasks

### Task 1: Create Fix Module
```rust
// src/fixer/mod.rs
pub struct AutoFixer {
    min_confidence: u8,
    enabled_categories: Vec<FixCategory>,
    dry_run: bool,
}

pub enum FixCategory {
    Syntax,
    Security,
    MemorySafety,
    Formatting,
}

pub struct Fix {
    location: Location,
    original: String,
    replacement: String,
    confidence: u8,
    category: FixCategory,
    description: String,
}
```

### Task 2: Fix Templates
```rust
// src/fixer/templates.rs
impl FixTemplate {
    fn replace_gets() -> Self {
        // gets(buffer) → fgets(buffer, sizeof(buffer), stdin)
    }
    
    fn replace_strcpy() -> Self {
        // strcpy(dest, src) → strncpy(dest, src, sizeof(dest))
    }
    
    fn add_null_check() -> Self {
        // *ptr = x → if (ptr != NULL) { *ptr = x; }
    }
    
    fn initialize_variable() -> Self {
        // int x; → int x = 0;
    }
}
```

### Task 3: Backup Manager
```rust
// src/fixer/backup.rs
pub fn create_backup(file_path: &Path) -> Result<PathBuf> {
    let backup_path = file_path.with_extension("c.backup");
    fs::copy(file_path, &backup_path)?;
    Ok(backup_path)
}

pub fn restore_backup(backup_path: &Path, original_path: &Path) -> Result<()> {
    fs::copy(backup_path, original_path)?;
    fs::remove_file(backup_path)?;
    Ok(())
}
```

### Task 4: CLI Integration
```bash
# Apply fixes
cargo run -- analyze file.c --fix

# Preview fixes without applying
cargo run -- analyze file.c --fix-preview

# Fix only specific categories
cargo run -- analyze file.c --fix --category security

# Set minimum confidence
cargo run -- analyze file.c --fix --min-confidence 95

# Auto-fix with interactive confirmation
cargo run -- analyze file.c --fix --interactive
```

---

## Step 4: Fix Patterns

### Pattern 1: String Replacement
```c
// Before
gets(buffer);

// After
fgets(buffer, sizeof(buffer), stdin);
```

### Pattern 2: Function Wrapping
```c
// Before
*ptr = 10;

// After
if (ptr != NULL) {
    *ptr = 10;
}
```

### Pattern 3: Initialization
```c
// Before
int x;
printf("%d", x);

// After
int x = 0;
printf("%d", x);
```

### Pattern 4: Memory Management
```c
// Before
int *data = malloc(100 * sizeof(int));
// ... use data ...
return 0;

// After
int *data = malloc(100 * sizeof(int));
// ... use data ...
free(data);
return 0;
```

---

## Step 5: Implementation Strategy

### Week 1: Core Infrastructure
- Day 1: Create fixer module structure
- Day 2: Implement backup system
- Day 3: Add CLI flags (--fix, --fix-preview)
- Day 4: Build fix template system
- Day 5: Implement string replacement engine

### Week 2: Fix Patterns
- Day 1: Implement gets/strcpy/sprintf replacements
- Day 2: Add null pointer check insertion
- Day 3: Add variable initialization
- Day 4: Add memory management fixes
- Day 5: Testing and refinement

---

## Success Criteria

### Must Have
- [ ] `--fix` flag working
- [ ] Backup system working
- [ ] 5+ fix patterns implemented
- [ ] Confidence filtering (≥90%)
- [ ] Fix report generation
- [ ] Zero regressions (all tests pass)

### Nice to Have
- [ ] `--fix-preview` (dry-run mode)
- [ ] `--interactive` mode
- [ ] Category filtering
- [ ] Undo command
- [ ] 10+ fix patterns

---

## Safety Mechanisms

### 1. Backup Before Modify
```rust
// Always create backup first
let backup = create_backup(&file_path)?;

// Try to apply fixes
match apply_fixes(&file_path, &fixes) {
    Ok(_) => println!("✓ Fixes applied, backup at: {}", backup.display()),
    Err(e) => {
        restore_backup(&backup, &file_path)?;
        bail!("Fix failed, restored from backup: {}", e);
    }
}
```

### 2. Confidence Threshold
```rust
let fixable = diagnostics
    .iter()
    .filter(|d| d.confidence >= 90)  // Only high confidence
    .filter(|d| has_fix_template(d))  // Only if we know how to fix
    .collect();
```

### 3. Dry-Run Mode
```rust
if dry_run {
    println!("Would apply {} fixes:", fixes.len());
    for fix in fixes {
        println!("  {} → {}", fix.original, fix.replacement);
    }
    return Ok(());
}
```

---

## Example Output

### With --fix-preview
```
Analyzing: test.c
✓ Pre-validation passed
✓ AST constructed
✓ Analysis complete: 5 issues found

Auto-fix available for 3 issues (confidence ≥90%):

[FIX #1] Line 12: Replace unsafe gets()
  - Original: gets(buffer);
  - Fixed:    fgets(buffer, sizeof(buffer), stdin);
  - Confidence: 100%
  - Category: Security

[FIX #2] Line 15: Add null pointer check
  - Original: *ptr = 10;
  - Fixed:    if (ptr != NULL) { *ptr = 10; }
  - Confidence: 92%
  - Category: Memory Safety

[FIX #3] Line 8: Initialize variable
  - Original: int x;
  - Fixed:    int x = 0;
  - Confidence: 95%
  - Category: Memory Safety

Run with --fix to apply these changes.
```

### With --fix
```
Analyzing: test.c
✓ Pre-validation passed
✓ AST constructed
✓ Analysis complete: 5 issues found

Creating backup: test.c.backup
✓ Backup created

Applying 3 fixes:
  ✓ Fixed unsafe gets() at line 12
  ✓ Added null check at line 15
  ✓ Initialized variable at line 8

✓ All fixes applied successfully!
✓ Backup saved: test.c.backup
✓ 2 issues remain (confidence <90%)

Run analysis again to verify fixes.
```

---

## Let's Start Implementation!

We'll build this incrementally:
1. First: Basic fix infrastructure
2. Then: Simple string replacements
3. Then: More complex AST transformations
4. Finally: Interactive mode and advanced features

Ready to implement?
