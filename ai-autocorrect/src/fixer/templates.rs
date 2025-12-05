use crate::diagnostic::DecodedDiagnostic;
use crate::fixer::{Fix, FixCategory};

/// Get a fix template for a diagnostic
pub fn get_fix_for_diagnostic(diagnostic: &DecodedDiagnostic, source_code: &str) -> Option<Fix> {
    // Match based on rule ID or message
    match diagnostic.rule_id.as_str() {
        "STR31-C" => fix_unsafe_gets(diagnostic, source_code),
        "EXP34-C" => fix_null_pointer(diagnostic, source_code),
        "MEM31-C" => fix_memory_leak(diagnostic, source_code),
        "Rule 9.1" => fix_uninitialized_var(diagnostic, source_code),
        "FIO47-C" => fix_format_specifier(diagnostic, source_code),
        _ => {
            // Try to match by message content
            if diagnostic.message.contains("gets()") {
                fix_unsafe_gets(diagnostic, source_code)
            } else if diagnostic.message.contains("strcpy") {
                fix_unsafe_strcpy(diagnostic, source_code)
            } else if diagnostic.message.contains("sprintf") {
                fix_unsafe_sprintf(diagnostic, source_code)
            } else if diagnostic.message.contains("uninitialized") {
                fix_uninitialized_var(diagnostic, source_code)
            } else {
                None
            }
        }
    }
}

/// Fix unsafe gets() usage
fn fix_unsafe_gets(diagnostic: &DecodedDiagnostic, source_code: &str) -> Option<Fix> {
    let lines: Vec<&str> = source_code.lines().collect();
    
    if diagnostic.line == 0 || diagnostic.line > lines.len() {
        return None;
    }
    
    let line = lines[diagnostic.line - 1];
    
    // Find gets(buffer) pattern
    if let Some(start) = line.find("gets(") {
        if let Some(end) = line[start..].find(");") {
            let gets_call = &line[start..start + end + 2];
            
            // Extract buffer name
            let buffer_start = start + 5; // "gets(".len()
            let buffer_end = start + end;
            let buffer = line[buffer_start..buffer_end].trim();
            
            // Generate fix
            let replacement = format!("fgets({}, sizeof({}), stdin);", buffer, buffer);
            
            return Some(Fix {
                line: diagnostic.line,
                column: diagnostic.column,
                original: gets_call.to_string(),
                replacement,
                confidence: 100,
                category: FixCategory::Security,
                description: format!("Replace unsafe gets() with fgets() at line {}", diagnostic.line),
            });
        }
    }
    
    None
}

/// Fix unsafe strcpy() usage
fn fix_unsafe_strcpy(diagnostic: &DecodedDiagnostic, source_code: &str) -> Option<Fix> {
    let lines: Vec<&str> = source_code.lines().collect();
    
    if diagnostic.line == 0 || diagnostic.line > lines.len() {
        return None;
    }
    
    let line = lines[diagnostic.line - 1];
    
    // Find strcpy(dest, src) pattern
    if let Some(start) = line.find("strcpy(") {
        if let Some(end) = line[start..].find(");") {
            let strcpy_call = &line[start..start + end + 2];
            
            // Extract dest and src
            let args_start = start + 7; // "strcpy(".len()
            let args_end = start + end;
            let args = &line[args_start..args_end];
            
            if let Some((dest, src)) = args.split_once(',') {
                let dest = dest.trim();
                let src = src.trim();
                
                // Generate fix
                let replacement = format!("strncpy({}, {}, sizeof({}));", dest, src, dest);
                
                return Some(Fix {
                    line: diagnostic.line,
                    column: diagnostic.column,
                    original: strcpy_call.to_string(),
                    replacement,
                    confidence: 95,
                    category: FixCategory::Security,
                    description: format!("Replace unsafe strcpy() with strncpy() at line {}", diagnostic.line),
                });
            }
        }
    }
    
    None
}

/// Fix unsafe sprintf() usage
fn fix_unsafe_sprintf(diagnostic: &DecodedDiagnostic, source_code: &str) -> Option<Fix> {
    let lines: Vec<&str> = source_code.lines().collect();
    
    if diagnostic.line == 0 || diagnostic.line > lines.len() {
        return None;
    }
    
    let line = lines[diagnostic.line - 1];
    
    // Find sprintf(buffer, ...) pattern
    if let Some(start) = line.find("sprintf(") {
        if let Some(end) = line[start..].find(");") {
            let sprintf_call = &line[start..start + end + 2];
            
            // Extract buffer and rest of args
            let args_start = start + 8; // "sprintf(".len()
            let args_end = start + end;
            let args = &line[args_start..args_end];
            
            if let Some((buffer, rest)) = args.split_once(',') {
                let buffer = buffer.trim();
                
                // Generate fix
                let replacement = format!("snprintf({}, sizeof({}), {});", buffer, buffer, rest);
                
                return Some(Fix {
                    line: diagnostic.line,
                    column: diagnostic.column,
                    original: sprintf_call.to_string(),
                    replacement,
                    confidence: 95,
                    category: FixCategory::Security,
                    description: format!("Replace unsafe sprintf() with snprintf() at line {}", diagnostic.line),
                });
            }
        }
    }
    
    None
}

/// Fix null pointer dereference
fn fix_null_pointer(diagnostic: &DecodedDiagnostic, source_code: &str) -> Option<Fix> {
    let lines: Vec<&str> = source_code.lines().collect();
    
    if diagnostic.line == 0 || diagnostic.line > lines.len() {
        return None;
    }
    
    let line = lines[diagnostic.line - 1].trim();
    
    // Simple case: *ptr = value;
    if line.starts_with('*') && line.contains('=') {
        let ptr_end = line.find('=').unwrap();
        let ptr_name = line[1..ptr_end].trim();
        
        let wrapped = format!("if ({} != NULL) {{ {} }}", ptr_name, line);
        
        return Some(Fix {
            line: diagnostic.line,
            column: diagnostic.column,
            original: line.to_string(),
            replacement: wrapped,
            confidence: 90,
            category: FixCategory::MemorySafety,
            description: format!("Add null pointer check at line {}", diagnostic.line),
        });
    }
    
    None
}

/// Fix uninitialized variable
fn fix_uninitialized_var(diagnostic: &DecodedDiagnostic, source_code: &str) -> Option<Fix> {
    let lines: Vec<&str> = source_code.lines().collect();
    
    if diagnostic.line == 0 || diagnostic.line > lines.len() {
        return None;
    }
    
    let line = lines[diagnostic.line - 1].trim();
    
    // Pattern: type var;
    if line.ends_with(';') && !line.contains('=') {
        let parts: Vec<&str> = line.split_whitespace().collect();
        
        if parts.len() >= 2 {
            let var_type = parts[0];
            let var_name = parts[1].trim_end_matches(';');
            
            // Determine default value based on type
            let default_value = match var_type {
                "int" | "long" | "short" | "char" => "0",
                "float" | "double" => "0.0",
                "bool" => "false",
                t if t.contains('*') => "NULL",
                _ => "0",
            };
            
            let replacement = format!("{} {} = {};", var_type, var_name, default_value);
            
            return Some(Fix {
                line: diagnostic.line,
                column: diagnostic.column,
                original: line.to_string(),
                replacement,
                confidence: 95,
                category: FixCategory::MemorySafety,
                description: format!("Initialize variable '{}' at line {}", var_name, diagnostic.line),
            });
        }
    }
    
    None
}

/// Fix format specifier mismatch
fn fix_format_specifier(_diagnostic: &DecodedDiagnostic, _source_code: &str) -> Option<Fix> {
    // This is complex - would need type inference
    // For now, return None (manual fix needed)
    None
}

/// Fix memory leak (add free())
fn fix_memory_leak(_diagnostic: &DecodedDiagnostic, _source_code: &str) -> Option<Fix> {
    // This requires flow analysis to find where to insert free()
    // For now, return None (manual fix needed)
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::Severity;

    #[test]
    fn test_fix_unsafe_gets() {
        let source = "    gets(buffer);\n";
        let diagnostic = DecodedDiagnostic {
            line: 1,
            column: 5,
            severity: Severity::Critical,
            confidence: 100,
            message: "Unsafe gets()".to_string(),
            rule_source: "CERT-C".to_string(),
            rule_id: "STR31-C".to_string(),
            fix_suggestion: None,
            explanation: None,
        };
        
        let fix = get_fix_for_diagnostic(&diagnostic, source);
        assert!(fix.is_some());
        
        let fix = fix.unwrap();
        assert!(fix.replacement.contains("fgets"));
        assert_eq!(fix.confidence, 100);
    }
    
    #[test]
    fn test_fix_uninitialized_int() {
        let source = "    int x;\n";
        let diagnostic = DecodedDiagnostic {
            line: 1,
            column: 5,
            severity: Severity::Warning,
            confidence: 95,
            message: "Uninitialized variable".to_string(),
            rule_source: "MISRA-C".to_string(),
            rule_id: "Rule 9.1".to_string(),
            fix_suggestion: None,
            explanation: None,
        };
        
        let fix = get_fix_for_diagnostic(&diagnostic, source);
        assert!(fix.is_some());
        
        let fix = fix.unwrap();
        assert!(fix.replacement.contains("= 0"));
    }
}
