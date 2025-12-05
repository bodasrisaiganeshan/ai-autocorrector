use anyhow::Result;
use colored::*;
use std::path::Path;
use crate::diagnostic::DecodedDiagnostic;
use crate::mcp::Severity;

/// Generate human-readable report from diagnostics
pub fn generate_report(
    diagnostics: &[DecodedDiagnostic],
    file_path: &Path,
    source_code: &str,
) -> Result<String> {
    let mut report = String::new();
    
    // Header
    report.push_str(&format!("\n{}\n", "═".repeat(80)));
    report.push_str(&format!("  Analysis Report: {}\n", file_path.display()));
    report.push_str(&format!("{}\n\n", "═".repeat(80)));
    
    // Summary
    let critical_count = diagnostics.iter().filter(|d| d.severity == Severity::Critical).count();
    let unsafe_count = diagnostics.iter().filter(|d| d.severity == Severity::Unsafe).count();
    let warning_count = diagnostics.iter().filter(|d| d.severity == Severity::Warning).count();
    let info_count = diagnostics.iter().filter(|d| d.severity == Severity::Info).count();
    
    report.push_str(&format!("  {} {}\n", "Critical:".red().bold(), critical_count));
    report.push_str(&format!("  {} {}\n", "Unsafe:".yellow().bold(), unsafe_count));
    report.push_str(&format!("  {} {}\n", "Warnings:".bright_yellow(), warning_count));
    report.push_str(&format!("  {} {}\n\n", "Info:", info_count));
    
    if diagnostics.is_empty() {
        report.push_str(&format!("  {} No issues found!\n\n", "✓".green().bold()));
        return Ok(report);
    }
    
    report.push_str(&format!("{}\n\n", "─".repeat(80)));
    
    // Detailed diagnostics
    let source_lines: Vec<&str> = source_code.lines().collect();
    
    for (idx, diag) in diagnostics.iter().enumerate() {
        // Issue number and severity
        let severity_badge = match diag.severity {
            Severity::Critical => "[CRITICAL]".red().bold(),
            Severity::Unsafe => "[UNSAFE]".yellow().bold(),
            Severity::Warning => "[WARNING]".bright_yellow(),
            Severity::Info => "[INFO]".blue(),
        };
        
        report.push_str(&format!("{} {} Line {}:{}\n",
            severity_badge,
            format!("Issue #{}", idx + 1).bold(),
            diag.line,
            diag.column
        ));
        
        // Message
        report.push_str(&format!("  {}\n", diag.message.bold()));
        
        // Rule source
        report.push_str(&format!("  {} {} ({})\n",
            "Rule:".dimmed(),
            diag.rule_source,
            diag.rule_id
        ));
        
        // Confidence
        let confidence_str = format!("{}%", diag.confidence);
        let confidence_colored = if diag.confidence >= 90 {
            confidence_str.green()
        } else if diag.confidence >= 70 {
            confidence_str.yellow()
        } else {
            confidence_str.red()
        };
        report.push_str(&format!("  {} {}\n", "Confidence:".dimmed(), confidence_colored));
        
        // Source code context
        if diag.line > 0 && diag.line <= source_lines.len() {
            report.push_str(&format!("\n  {} \n", "Code:".cyan().bold()));
            
            // Show 2 lines before and after
            let start = diag.line.saturating_sub(2);
            let end = (diag.line + 2).min(source_lines.len());
            
            for line_num in start..end {
                let line_content = source_lines.get(line_num).unwrap_or(&"");
                let line_marker = if line_num == diag.line - 1 {
                    "→".red().bold()
                } else {
                    " ".normal()
                };
                
                report.push_str(&format!("  {} {:4} | {}\n",
                    line_marker,
                    line_num + 1,
                    line_content
                ));
            }
            report.push_str("\n");
        }
        
        // Explanation
        if let Some(explanation) = &diag.explanation {
            report.push_str(&format!("  {} {}\n", "Why:".cyan(), explanation));
        }
        
        // Fix suggestion
        if let Some(fix) = &diag.fix_suggestion {
            report.push_str(&format!("  {} {}\n", "Fix:".green().bold(), fix));
        }
        
        report.push_str(&format!("\n{}\n\n", "─".repeat(80)));
    }
    
    // Footer
    report.push_str(&format!("  Total issues found: {}\n", diagnostics.len()));
    report.push_str(&format!("{}\n", "═".repeat(80)));
    
    Ok(report)
}

/// Write report to file
pub fn write_report(report: &str, output_path: &Path) -> Result<()> {
    // Strip ANSI color codes for file output
    let clean_report = strip_ansi_codes(report);
    std::fs::write(output_path, clean_report)?;
    Ok(())
}

/// Remove ANSI color codes from string
fn strip_ansi_codes(s: &str) -> String {
    // Simple regex-free approach
    let mut result = String::new();
    let mut in_escape = false;
    
    for ch in s.chars() {
        if ch == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if ch == 'm' {
                in_escape = false;
            }
        } else {
            result.push(ch);
        }
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_strip_ansi_codes() {
        let colored = "\x1b[31mRed Text\x1b[0m Normal";
        let stripped = strip_ansi_codes(colored);
        assert_eq!(stripped, "Red Text Normal");
    }
    
    #[test]
    fn test_generate_empty_report() {
        let diagnostics = vec![];
        let path = PathBuf::from("test.c");
        let report = generate_report(&diagnostics, &path, "").unwrap();
        
        assert!(report.contains("No issues found"));
    }
}
