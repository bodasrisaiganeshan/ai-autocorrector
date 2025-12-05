// External static analyzer integrations
pub mod clang_tidy;
pub mod cppcheck;

use anyhow::Result;
use crate::mcp::RawDiagnostic;

/// Trait for external analyzer integrations
pub trait Analyzer {
    /// Name of the analyzer
    #[allow(dead_code)]
    fn name(&self) -> &str;
    
    /// Analyze C code and return diagnostics
    async fn analyze(&self, source_code: &str, file_path: &str) -> Result<Vec<RawDiagnostic>>;
    
    /// Check if analyzer is available on the system
    fn is_available(&self) -> bool;
}
