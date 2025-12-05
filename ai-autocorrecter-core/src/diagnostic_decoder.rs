use std::collections::HashMap;

/// Diagnostic decoder that maps error codes to messages
pub struct DiagnosticDecoder {
    mappings: HashMap<u16, DiagnosticInfo>,
}

#[derive(Debug, Clone)]
pub struct DiagnosticInfo {
    pub text: String,
    pub category: String,
    pub rule_src: String,
    pub fix: String,
}

impl DiagnosticDecoder {
    pub fn new() -> Self {
        let mut mappings = HashMap::new();
        
        // Example mapping
        mappings.insert(21, DiagnosticInfo {
            text: "Null pointer may be dereferenced".to_string(),
            category: "Safety Rule".to_string(),
            rule_src: "CERT-C (EXP34-C)".to_string(),
            fix: "Validate pointer before usage".to_string(),
        });
        
        DiagnosticDecoder { mappings }
    }

    /// Decode binary diagnostic to human-readable message
    pub fn decode(&self, code: u16) -> Option<&DiagnosticInfo> {
        self.mappings.get(&code)
    }
}
