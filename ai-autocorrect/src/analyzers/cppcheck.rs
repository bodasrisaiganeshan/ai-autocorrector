use anyhow::Result;
use std::process::Command;
use crate::analyzers::Analyzer;
use crate::mcp::{RawDiagnostic, Severity};

/// Cppcheck analyzer integration
pub struct Cppcheck {
    pub enable: String,
}

impl Cppcheck {
    pub fn new() -> Self {
        Self {
            // Enable all checks
            enable: "all".to_string(),
        }
    }
    
    #[allow(dead_code)]
    pub fn with_enable(enable: String) -> Self {
        Self { enable }
    }
}

impl Default for Cppcheck {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer for Cppcheck {
    fn name(&self) -> &str {
        "cppcheck"
    }
    
    async fn analyze(&self, source_code: &str, file_path: &str) -> Result<Vec<RawDiagnostic>> {
        // Write source to temp file if needed
        let temp_file = if file_path.is_empty() {
            let temp_path = std::env::temp_dir().join("ai_autocorrect_temp.c");
            std::fs::write(&temp_path, source_code)?;
            Some(temp_path)
        } else {
            None
        };
        
        let target_file = temp_file.as_ref()
            .map(|p| p.to_str().unwrap())
            .unwrap_or(file_path);
        
        // Run cppcheck with XML output
        let output = Command::new("cppcheck")
            .arg(format!("--enable={}", self.enable))
            .arg("--xml")
            .arg("--xml-version=2")
            .arg("--quiet")
            .arg(target_file)
            .output();
        
        // Clean up temp file
        if let Some(temp) = temp_file {
            let _ = std::fs::remove_file(temp);
        }
        
        match output {
            Ok(result) => {
                // cppcheck writes to stderr
                let stderr = String::from_utf8_lossy(&result.stderr);
                Ok(parse_cppcheck_xml(&stderr))
            }
            Err(e) => {
                if e.kind() == std::io::ErrorKind::NotFound {
                    anyhow::bail!("cppcheck not installed. Install with: apt install cppcheck (Linux) or brew install cppcheck (macOS)")
                }
                Err(e.into())
            }
        }
    }
    
    fn is_available(&self) -> bool {
        Command::new("cppcheck")
            .arg("--version")
            .output()
            .is_ok()
    }
}

/// Parse cppcheck XML output
fn parse_cppcheck_xml(xml: &str) -> Vec<RawDiagnostic> {
    let mut diagnostics = Vec::new();
    
    // Simple XML parsing (for production, use a proper XML parser)
    for line in xml.lines() {
        if line.contains("<error ") {
            // Extract attributes
            let line_num = extract_xml_attr(line, "line")
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(0);
            
            let col_num = extract_xml_attr(line, "column")
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(0);
            
            let severity_str = extract_xml_attr(line, "severity")
                .unwrap_or("warning");
            
            let msg_id = extract_xml_attr(line, "id")
                .unwrap_or("unknown");
            
            // Skip informational messages like missingIncludeSystem and checkersReport
            if msg_id == "missingIncludeSystem" || msg_id == "checkersReport" {
                continue;
            }
            
            // Map severity
            let severity = match severity_str {
                "error" => Severity::Critical,
                "warning" => Severity::Warning,
                "style" | "performance" | "portability" => Severity::Info,
                "information" => Severity::Info,
                _ => Severity::Warning,
            };
            
            // Map message ID to error code
            let error_code = map_cppcheck_id_to_code(msg_id);
            
            diagnostics.push(RawDiagnostic {
                line: line_num,
                column: col_num,
                error_code,
                severity,
                confidence: if severity == Severity::Critical { 90 } else { 80 },
                source: format!("cppcheck:{}", msg_id),
                suggestion: None,
            });
        }
    }
    
    diagnostics
}

/// Extract XML attribute value
fn extract_xml_attr<'a>(line: &'a str, attr: &str) -> Option<&'a str> {
    let pattern = format!("{}=\"", attr);
    line.find(&pattern).and_then(|start| {
        let start = start + pattern.len();
        line[start..].find('"').map(|end| &line[start..start + end])
    })
}

/// Map cppcheck message IDs to our error codes
fn map_cppcheck_id_to_code(msg_id: &str) -> u16 {
    match msg_id {
        "nullPointer" | "nullPointerRedundantCheck" => 21,
        "bufferAccessOutOfBounds" | "arrayIndexOutOfBounds" => 105,
        "memleak" | "memleakOnRealloc" => 42,
        "uninitvar" | "uninitdata" => 301,
        "useAfterFree" => 42,
        "invalidPrintfArgType_sint" | "invalidPrintfArgType_float" => 73,
        s if s.starts_with("cert") => 100,
        s if s.starts_with("misra") => 300,
        _ => 999,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_xml_attr() {
        let line = r#"<error id="nullPointer" severity="error" line="10" column="5"/>"#;
        assert_eq!(extract_xml_attr(line, "id"), Some("nullPointer"));
        assert_eq!(extract_xml_attr(line, "line"), Some("10"));
        assert_eq!(extract_xml_attr(line, "severity"), Some("error"));
    }
    
    #[test]
    fn test_parse_cppcheck_xml_line() {
        let xml = r#"<error id="nullPointer" severity="error" line="10" column="5" msg="Null pointer dereference"/>"#;
        let diagnostics = parse_cppcheck_xml(xml);
        
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].line, 10);
        assert_eq!(diagnostics[0].column, 5);
        assert_eq!(diagnostics[0].error_code, 21); // null pointer
    }
    
    #[tokio::test]
    async fn test_cppcheck_availability() {
        let analyzer = Cppcheck::new();
        let _ = analyzer.is_available();
    }
}
