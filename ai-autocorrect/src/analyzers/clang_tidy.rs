use anyhow::Result;
use std::process::Command;
use crate::analyzers::Analyzer;
use crate::mcp::{RawDiagnostic, Severity};

/// Clang-tidy analyzer integration
pub struct ClangTidy {
    pub checks: String,
}

impl ClangTidy {
    pub fn new() -> Self {
        Self {
            // CERT-C and common checks
            checks: "cert-*,clang-analyzer-*,bugprone-*".to_string(),
        }
    }
    
    #[allow(dead_code)]
    pub fn with_checks(checks: String) -> Self {
        Self { checks }
    }
}

impl Default for ClangTidy {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer for ClangTidy {
    fn name(&self) -> &str {
        "clang-tidy"
    }
    
    async fn analyze(&self, source_code: &str, file_path: &str) -> Result<Vec<RawDiagnostic>> {
        // Write source to temp file if needed
        let temp_file = if file_path.is_empty() {
            // Create temp file
            let temp_path = std::env::temp_dir().join("ai_autocorrect_temp.c");
            std::fs::write(&temp_path, source_code)?;
            Some(temp_path)
        } else {
            None
        };
        
        let target_file: String = temp_file.as_ref()
            .map(|p| p.to_str().unwrap().to_string())
            .unwrap_or_else(|| file_path.to_string());
        
        // Run clang-tidy
        let output = Command::new("clang-tidy")
            .arg(format!("--checks={}", self.checks))
            .arg("--export-fixes=-")
            .arg("--format-style=file")
            .arg(&target_file)
            .arg("--")
            .output();
        
        // Clean up temp file
        if let Some(temp) = temp_file {
            let _ = std::fs::remove_file(temp);
        }
        
        match output {
            Ok(result) if result.status.success() || !result.stdout.is_empty() => {
                let output_str = String::from_utf8_lossy(&result.stdout);
                Ok(parse_clang_tidy_output(&output_str, &target_file))
            }
            Ok(result) => {
                let stderr = String::from_utf8_lossy(&result.stderr);
                if stderr.contains("not found") || stderr.contains("No such file") {
                    anyhow::bail!("clang-tidy not found. Install with: apt install clang-tidy")
                }
                // Still try to parse output
                let output_str = String::from_utf8_lossy(&result.stdout);
                Ok(parse_clang_tidy_output(&output_str, &target_file))
            }
            Err(e) => {
                if e.kind() == std::io::ErrorKind::NotFound {
                    anyhow::bail!("clang-tidy not installed. Install with: apt install clang-tidy (Linux) or brew install llvm (macOS)")
                }
                Err(e.into())
            }
        }
    }
    
    fn is_available(&self) -> bool {
        Command::new("clang-tidy")
            .arg("--version")
            .output()
            .is_ok()
    }
}

/// Parse clang-tidy output format
fn parse_clang_tidy_output(output: &str, _target_file: &str) -> Vec<RawDiagnostic> {
    let mut diagnostics = Vec::new();
    
    for line in output.lines() {
        // Format: filename:line:col: severity: message [check-name]
        if let Some((location, rest)) = line.split_once(": ") {
            if let Some((severity_str, message)) = rest.split_once(": ") {
                // Parse location
                let parts: Vec<&str> = location.split(':').collect();
                if parts.len() >= 3 {
                    if let (Ok(line_num), Ok(col_num)) = (
                        parts[parts.len() - 2].parse::<u16>(),
                        parts[parts.len() - 1].parse::<u16>(),
                    ) {
                        // Determine severity
                        let severity = match severity_str.trim().to_lowercase().as_str() {
                            "error" => Severity::Critical,
                            "warning" => Severity::Warning,
                            "note" => Severity::Info,
                            _ => Severity::Warning,
                        };
                        
                        // Extract check name if present
                        let check = if let Some(bracket_pos) = message.rfind('[') {
                            message[bracket_pos+1..].trim_end_matches(']')
                        } else {
                            "unknown"
                        };
                        
                        // Map check name to error code
                        let error_code = map_check_to_code(check);
                        
                        diagnostics.push(RawDiagnostic {
                            line: line_num,
                            column: col_num,
                            error_code,
                            severity,
                            confidence: if severity == Severity::Critical { 95 } else { 85 },
                            source: "clang-tidy".to_string(),
                            suggestion: None,
                        });
                    }
                }
            }
        }
    }
    
    diagnostics
}

/// Map clang-tidy check names to our error codes
fn map_check_to_code(check_name: &str) -> u16 {
    match check_name {
        s if s.contains("null-dereference") => 21,
        s if s.contains("buffer-overflow") => 105,
        s if s.contains("use-after-free") => 42,
        s if s.contains("uninitialized") => 301,
        s if s.contains("memory-leak") => 42,
        s if s.contains("cert-") => 100, // Generic CERT
        _ => 999, // Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_clang_tidy_line() {
        let output = "test.c:10:5: warning: some warning message [cert-check]";
        let diagnostics = parse_clang_tidy_output(output);
        
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].line, 10);
        assert_eq!(diagnostics[0].column, 5);
    }
    
    #[tokio::test]
    async fn test_clang_tidy_availability() {
        let analyzer = ClangTidy::new();
        // Just check if the method works
        let _ = analyzer.is_available();
    }
}
