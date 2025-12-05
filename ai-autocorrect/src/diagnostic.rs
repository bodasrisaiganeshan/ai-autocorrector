use anyhow::Result;
use crate::mcp::{RawDiagnostic, Severity};
use std::collections::HashMap;

/// Decoded diagnostic with human-readable information
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DecodedDiagnostic {
    pub line: usize,
    pub column: usize,
    pub severity: Severity,
    pub confidence: u8,
    pub message: String,
    pub rule_source: String,
    pub rule_id: String,
    pub fix_suggestion: Option<String>,
    pub explanation: Option<String>,
}

/// Local diagnostic decoder - maps error codes to messages
pub fn decode_diagnostics(
    raw_diagnostics: &[RawDiagnostic],
    _source_code: &str,
) -> Result<Vec<DecodedDiagnostic>> {
    let decoder = DiagnosticDecoder::new();
    
    let mut decoded = Vec::new();
    for raw in raw_diagnostics {
        // Handle cppcheck:RULEID format specially
        if raw.source.starts_with("cppcheck:") {
            let rule_id = raw.source.strip_prefix("cppcheck:").unwrap_or("unknown");
            let (message, suggestion) = get_cppcheck_message(rule_id);
            decoded.push(DecodedDiagnostic {
                line: raw.line as usize,
                column: raw.column as usize,
                severity: raw.severity,
                confidence: raw.confidence,
                message,
                rule_source: "cppcheck".to_string(),
                rule_id: rule_id.to_string(),
                fix_suggestion: Some(suggestion),
                explanation: None,
            });
            continue;
        }
        
        // Handle mcp-cppcheck:RULEID format specially
        if raw.source.starts_with("mcp-cppcheck:") {
            let rule_id = raw.source.strip_prefix("mcp-cppcheck:").unwrap_or("unknown");
            let (message, suggestion) = get_cppcheck_message(rule_id);
            decoded.push(DecodedDiagnostic {
                line: raw.line as usize,
                column: raw.column as usize,
                severity: raw.severity,
                confidence: raw.confidence,
                message,
                rule_source: "cppcheck".to_string(),
                rule_id: rule_id.to_string(),
                fix_suggestion: raw.suggestion.clone().or(Some(suggestion)),
                explanation: None,
            });
            continue;
        }
        
        if let Some(template) = decoder.get_template(raw.error_code, &raw.source) {
            decoded.push(DecodedDiagnostic {
                line: raw.line as usize,
                column: raw.column as usize,
                severity: raw.severity,
                confidence: raw.confidence,
                message: template.message.clone(),
                rule_source: template.rule_source.clone(),
                rule_id: template.rule_id.clone(),
                fix_suggestion: template.fix_suggestion.clone(),
                explanation: template.explanation.clone(),
            });
        }
    }
    
    // Sort by severity (critical first) and then by line number
    decoded.sort_by(|a, b| {
        b.severity.cmp(&a.severity)
            .then_with(|| a.line.cmp(&b.line))
    });
    
    Ok(decoded)
}

/// Get message and suggestion for cppcheck rule ID
fn get_cppcheck_message(rule_id: &str) -> (String, String) {
    match rule_id {
        "nullPointer" => (
            "Null pointer dereference".to_string(),
            "Check if pointer is NULL before dereferencing.".to_string(),
        ),
        "uninitvar" | "uninitdata" => (
            "Uninitialized variable".to_string(),
            "Initialize the variable before use.".to_string(),
        ),
        "memleak" | "memleakOnRealloc" => (
            "Memory leak detected".to_string(),
            "Free the allocated memory using free().".to_string(),
        ),
        "bufferAccessOutOfBounds" | "arrayIndexOutOfBounds" => (
            "Buffer/array access out of bounds".to_string(),
            "Ensure index is within array bounds.".to_string(),
        ),
        "useAfterFree" => (
            "Use after free".to_string(),
            "Don't use memory after freeing it.".to_string(),
        ),
        "resourceLeak" => (
            "Resource leak detected".to_string(),
            "Close the resource/file handle.".to_string(),
        ),
        "unreadVariable" => (
            "Variable assigned but never read".to_string(),
            "Remove the unused assignment.".to_string(),
        ),
        "unusedVariable" => (
            "Unused variable".to_string(),
            "Remove the unused variable.".to_string(),
        ),
        "variableScope" => (
            "Variable scope can be reduced".to_string(),
            "Limit variable scope to where it is used.".to_string(),
        ),
        "duplicateBreak" => (
            "Duplicate break statement".to_string(),
            "Remove the redundant break.".to_string(),
        ),
        _ => (
            format!("cppcheck: {}", rule_id),
            "Review this issue.".to_string(),
        ),
    }
}

#[derive(Debug, Clone)]
struct DiagnosticTemplate {
    pub message: String,
    pub rule_source: String,
    pub rule_id: String,
    pub fix_suggestion: Option<String>,
    pub explanation: Option<String>,
}

/// Local decoder that maps error codes to templates
struct DiagnosticDecoder {
    templates: HashMap<(u16, String), DiagnosticTemplate>,
}

impl DiagnosticDecoder {
    fn new() -> Self {
        let mut decoder = Self {
            templates: HashMap::new(),
        };
        
        // Load diagnostic templates
        decoder.load_cert_c_templates();
        decoder.load_misra_c_templates();
        
        decoder
    }
    
    fn load_cert_c_templates(&mut self) {
        // Error code 21: Null pointer dereference
        self.templates.insert(
            (21, "cert-c".to_string()),
            DiagnosticTemplate {
                message: "Null pointer may be dereferenced".to_string(),
                rule_source: "CERT-C".to_string(),
                rule_id: "EXP34-C".to_string(),
                fix_suggestion: Some("Validate pointer before usage: if (ptr != NULL) { ... }".to_string()),
                explanation: Some("Dereferencing a null pointer causes undefined behavior (ISO/IEC 9899:2011, §6.5.3.2)".to_string()),
            },
        );
        
        // Also register for clang-tidy and cppcheck sources
        for source in ["clang-tidy", "cppcheck"] {
            self.templates.insert(
                (21, source.to_string()),
                DiagnosticTemplate {
                    message: "Null pointer may be dereferenced".to_string(),
                    rule_source: "CERT-C".to_string(),
                    rule_id: "EXP34-C".to_string(),
                    fix_suggestion: Some("Validate pointer before usage: if (ptr != NULL) { ... }".to_string()),
                    explanation: Some("Dereferencing a null pointer causes undefined behavior".to_string()),
                },
            );
        }
        
        // Error code 105: Buffer overflow / gets() usage
        for source in ["cert-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (105, source.to_string()),
                DiagnosticTemplate {
                    message: "Buffer overflow or unsafe function detected".to_string(),
                    rule_source: "CERT-C".to_string(),
                    rule_id: "STR31-C".to_string(),
                    fix_suggestion: Some("Use bounds-checked functions: fgets(), strncpy(), snprintf()".to_string()),
                    explanation: Some("Buffer overflows can lead to arbitrary code execution".to_string()),
                },
            );
        }
        
        // Error code 42: Memory management issues
        for source in ["cert-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (42, source.to_string()),
                DiagnosticTemplate {
                    message: "Memory management issue: leak or use-after-free".to_string(),
                    rule_source: "CERT-C".to_string(),
                    rule_id: "MEM31-C".to_string(),
                    fix_suggestion: Some("Ensure all malloc() calls have corresponding free()".to_string()),
                    explanation: Some("Memory leaks and use-after-free can cause crashes and security issues".to_string()),
                },
            );
        }
        
        // Error code 73: Format specifier mismatch
        for source in ["cert-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (73, source.to_string()),
                DiagnosticTemplate {
                    message: "Format specifier mismatch in printf/scanf".to_string(),
                    rule_source: "CERT-C".to_string(),
                    rule_id: "FIO47-C".to_string(),
                    fix_suggestion: Some("Ensure format specifiers match argument types".to_string()),
                    explanation: Some("Type mismatches can cause undefined behavior and security issues".to_string()),
                },
            );
        }
        
        // Error code 100: Generic CERT-C violation
        for source in ["cert-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (100, source.to_string()),
                DiagnosticTemplate {
                    message: "CERT-C coding standard violation".to_string(),
                    rule_source: "CERT-C".to_string(),
                    rule_id: "Various".to_string(),
                    fix_suggestion: Some("Review CERT-C guidelines for this issue".to_string()),
                    explanation: Some("Violates SEI CERT C Coding Standard".to_string()),
                },
            );
        }
        
        // Error code 999: Unknown issue
        for source in ["cert-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (999, source.to_string()),
                DiagnosticTemplate {
                    message: "Potential code quality or safety issue detected".to_string(),
                    rule_source: "Static Analysis".to_string(),
                    rule_id: "Unknown".to_string(),
                    fix_suggestion: Some("Review the code for potential issues".to_string()),
                    explanation: Some("Static analyzer detected a potential issue".to_string()),
                },
            );
        }
    }
    
    fn load_misra_c_templates(&mut self) {
        // Error code 301: Uninitialized variable
        for source in ["misra-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (301, source.to_string()),
                DiagnosticTemplate {
                    message: "Variable used before initialization".to_string(),
                    rule_source: "MISRA-C".to_string(),
                    rule_id: "Rule 9.1".to_string(),
                    fix_suggestion: Some("Initialize variable at declaration".to_string()),
                    explanation: Some("Using uninitialized variables leads to undefined behavior".to_string()),
                },
            );
        }
        
        // Error code 302: Missing return statement
        for source in ["misra-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (302, source.to_string()),
                DiagnosticTemplate {
                    message: "Non-void function missing return statement".to_string(),
                    rule_source: "MISRA-C".to_string(),
                    rule_id: "Rule 17.4".to_string(),
                    fix_suggestion: Some("Add explicit return statement".to_string()),
                    explanation: Some("All non-void functions must return a value".to_string()),
                },
            );
        }
        
        // Error code 305: Implicit type conversion
        for source in ["misra-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (305, source.to_string()),
                DiagnosticTemplate {
                    message: "Implicit type conversion detected".to_string(),
                    rule_source: "MISRA-C".to_string(),
                    rule_id: "Rule 10.3".to_string(),
                    fix_suggestion: Some("Use explicit cast for type conversion".to_string()),
                    explanation: Some("Implicit conversions can lead to unexpected behavior".to_string()),
                },
            );
        }
        
        // Error code 300: Generic MISRA-C violation
        for source in ["misra-c", "clang-tidy", "cppcheck"] {
            self.templates.insert(
                (300, source.to_string()),
                DiagnosticTemplate {
                    message: "MISRA-C coding standard violation".to_string(),
                    rule_source: "MISRA-C".to_string(),
                    rule_id: "Various".to_string(),
                    fix_suggestion: Some("Review MISRA-C guidelines for this issue".to_string()),
                    explanation: Some("Violates MISRA-C coding standards for safety-critical systems".to_string()),
                },
            );
        }
    }
    
    fn get_template(&self, error_code: u16, source: &str) -> Option<&DiagnosticTemplate> {
        self.templates.get(&(error_code, source.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::RawDiagnostic;

    #[test]
    fn test_decode_diagnostics() {
        let raw = vec![
            RawDiagnostic {
                line: 10,
                column: 5,
                error_code: 21,
                severity: Severity::Critical,
                confidence: 92,
                source: "cert-c".to_string(),
                suggestion: None,
            },
        ];
        
        let decoded = decode_diagnostics(&raw, "").unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].rule_id, "EXP34-C");
    }
    
    #[test]
    fn test_severity_sorting() {
        let raw = vec![
            RawDiagnostic {
                line: 10,
                column: 5,
                error_code: 301,
                severity: Severity::Warning,
                confidence: 85,
                source: "misra-c".to_string(),
                suggestion: None,
            },
            RawDiagnostic {
                line: 5,
                column: 10,
                error_code: 21,
                severity: Severity::Critical,
                confidence: 92,
                source: "cert-c".to_string(),
                suggestion: None,
            },
        ];
        
        let decoded = decode_diagnostics(&raw, "").unwrap();
        // Critical should come first
        assert_eq!(decoded[0].severity, Severity::Critical);
        assert_eq!(decoded[1].severity, Severity::Warning);
    }
}
