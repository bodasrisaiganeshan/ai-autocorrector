// Auto-fix engine for automatic code corrections
pub mod backup;
pub mod templates;

use anyhow::Result;
use colored::Colorize;
use std::path::{Path, PathBuf};
use crate::diagnostic::DecodedDiagnostic;

/// Auto-fix configuration
#[derive(Debug, Clone)]
pub struct AutoFixer {
    pub min_confidence: u8,
    pub enabled_categories: Vec<FixCategory>,
    pub dry_run: bool,
    pub interactive: bool,
}

/// Categories of fixes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixCategory {
    Syntax,
    Security,
    MemorySafety,
    Formatting,
}

/// Represents a single fix to be applied
#[derive(Debug, Clone)]
pub struct Fix {
    pub line: usize,
    pub column: usize,
    pub original: String,
    pub replacement: String,
    pub confidence: u8,
    pub category: FixCategory,
    pub description: String,
}

impl AutoFixer {
    pub fn new() -> Self {
        Self {
            min_confidence: 90,
            enabled_categories: vec![
                FixCategory::Syntax,
                FixCategory::Security,
                FixCategory::MemorySafety,
                FixCategory::Formatting,
            ],
            dry_run: false,
            interactive: false,
        }
    }
    
    pub fn with_min_confidence(mut self, confidence: u8) -> Self {
        self.min_confidence = confidence;
        self
    }
    
    pub fn with_categories(mut self, categories: Vec<FixCategory>) -> Self {
        self.enabled_categories = categories;
        self
    }
    
    pub fn dry_run(mut self) -> Self {
        self.dry_run = true;
        self
    }
    
    pub fn interactive(mut self) -> Self {
        self.interactive = true;
        self
    }
    
    /// Generate fixes from diagnostics
    pub fn generate_fixes(
        &self,
        diagnostics: &[DecodedDiagnostic],
        source_code: &str,
    ) -> Vec<Fix> {
        let mut fixes = Vec::new();
        
        for diagnostic in diagnostics {
            // Filter by confidence
            if diagnostic.confidence < self.min_confidence {
                continue;
            }
            
            // Try to generate fix based on rule
            if let Some(fix) = templates::get_fix_for_diagnostic(diagnostic, source_code) {
                // Check if category is enabled
                if self.enabled_categories.contains(&fix.category) {
                    fixes.push(fix);
                }
            }
        }
        
        // Sort by line number (apply from bottom to top to preserve line numbers)
        fixes.sort_by(|a, b| b.line.cmp(&a.line));
        
        fixes
    }
    
    /// Apply fixes to a file
    pub fn apply_fixes(
        &self,
        file_path: &Path,
        fixes: &[Fix],
    ) -> Result<FixReport> {
        let mut report = FixReport {
            file: file_path.to_path_buf(),
            fixes_applied: 0,
            fixes_skipped: 0,
            backup_path: None,
        };
        
        if fixes.is_empty() {
            return Ok(report);
        }
        
        // Read original content
        let original_content = std::fs::read_to_string(file_path)?;
        
        // Dry run mode - just preview
        if self.dry_run {
            println!("\n{} {}", "Preview mode:".cyan(), "No changes will be made");
            self.preview_fixes(fixes);
            report.fixes_skipped = fixes.len();
            return Ok(report);
        }
        
        // Create backup
        let backup_path = backup::create_backup(file_path)?;
        report.backup_path = Some(backup_path.clone());
        println!("✓ Backup created: {}", backup_path.display());
        
        // Apply fixes
        let mut modified_content = original_content.clone();
        
        for fix in fixes {
            // Interactive mode - ask user
            if self.interactive {
                if !self.prompt_fix(fix) {
                    report.fixes_skipped += 1;
                    continue;
                }
            }
            
            // Apply the fix
            if let Ok(new_content) = apply_single_fix(&modified_content, fix) {
                modified_content = new_content;
                report.fixes_applied += 1;
                println!("  ✓ {}", fix.description);
            } else {
                report.fixes_skipped += 1;
                println!("  ⚠ Skipped: {}", fix.description);
            }
        }
        
        // Write modified content
        std::fs::write(file_path, modified_content)?;
        
        Ok(report)
    }
    
    fn preview_fixes(&self, fixes: &[Fix]) {
        
        println!("\n{} for {} issues:\n", 
            "Auto-fix available".green().bold(), 
            fixes.len()
        );
        
        for (idx, fix) in fixes.iter().enumerate() {
            println!("{} {} Line {}:{}", 
                "[FIX".cyan(),
                format!("#{}]", idx + 1).cyan(),
                fix.line,
                fix.column
            );
            println!("  {}", fix.description);
            println!("  {} {}", "Original:".dimmed(), fix.original);
            println!("  {} {}", "Fixed:   ".green(), fix.replacement);
            println!("  {} {}%", "Confidence:".dimmed(), fix.confidence);
            println!("  {} {:?}", "Category:".dimmed(), fix.category);
            println!();
        }
        
        println!("{}", "Run with --fix to apply these changes.".yellow());
    }
    
    fn prompt_fix(&self, fix: &Fix) -> bool {
        use std::io::{self, Write};
        
        println!("\n{}", fix.description);
        println!("  {} {}", "Original:".dimmed(), fix.original);
        println!("  {} {}", "Fixed:   ".green(), fix.replacement);
        print!("Apply this fix? [y/N]: ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
    }
}

impl Default for AutoFixer {
    fn default() -> Self {
        Self::new()
    }
}

/// Apply a single fix to source code
fn apply_single_fix(content: &str, fix: &Fix) -> Result<String> {
    let lines: Vec<&str> = content.lines().collect();
    
    if fix.line == 0 || fix.line > lines.len() {
        anyhow::bail!("Invalid line number: {}", fix.line);
    }
    
    let mut result = Vec::new();
    
    for (idx, line) in lines.iter().enumerate() {
        if idx + 1 == fix.line {
            // Replace the line
            let modified = line.replace(&fix.original, &fix.replacement);
            result.push(modified);
        } else {
            result.push(line.to_string());
        }
    }
    
    Ok(result.join("\n"))
}

/// Report of fixes applied
#[derive(Debug, Clone)]
pub struct FixReport {
    pub file: PathBuf,
    pub fixes_applied: usize,
    pub fixes_skipped: usize,
    pub backup_path: Option<PathBuf>,
}

impl FixReport {
    pub fn print_summary(&self) {
        
        println!("\n{}", "Fix Summary:".bold());
        println!("  {} {}", "File:".dimmed(), self.file.display());
        println!("  {} {}", "Fixes applied:".green(), self.fixes_applied);
        
        if self.fixes_skipped > 0 {
            println!("  {} {}", "Fixes skipped:".yellow(), self.fixes_skipped);
        }
        
        if let Some(backup) = &self.backup_path {
            println!("  {} {}", "Backup:".dimmed(), backup.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_autofixer_creation() {
        let fixer = AutoFixer::new();
        assert_eq!(fixer.min_confidence, 90);
        assert_eq!(fixer.dry_run, false);
    }
    
    #[test]
    fn test_autofixer_builder() {
        let fixer = AutoFixer::new()
            .with_min_confidence(95)
            .dry_run();
        
        assert_eq!(fixer.min_confidence, 95);
        assert_eq!(fixer.dry_run, true);
    }
}
