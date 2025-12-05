use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Project-wide configuration loaded from .autocorrect.yaml
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    /// Functions that are banned from use
    pub banned_functions: Vec<String>,
    
    /// Custom pattern matching rules
    pub custom_patterns: Vec<CustomPattern>,
    
    /// Severity overrides for specific rules
    pub severity_overrides: HashMap<String, Severity>,
    
    /// Auto-fix configuration
    pub auto_fix: AutoFixConfig,
    
    /// Tutor mode configuration
    pub tutor_mode: TutorModeConfig,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CustomPattern {
    pub pattern: String,
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Unsafe,
    Critical,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AutoFixConfig {
    pub enabled: bool,
    pub min_confidence: u8,
    pub categories: Vec<FixCategory>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
pub enum FixCategory {
    Syntax,
    Security,
    Memory,
    Style,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TutorModeConfig {
    pub enabled: bool,
    pub show_examples: bool,
    pub gamification: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            banned_functions: vec![
                "gets".to_string(),
                "strcpy".to_string(),
                "sprintf".to_string(),
            ],
            custom_patterns: vec![],
            severity_overrides: HashMap::new(),
            auto_fix: AutoFixConfig {
                enabled: true,
                min_confidence: 90,
                categories: vec![
                    FixCategory::Syntax,
                    FixCategory::Security,
                ],
            },
            tutor_mode: TutorModeConfig {
                enabled: true,
                show_examples: true,
                gamification: true,
            },
        }
    }
}

impl Config {
    /// Load configuration from a YAML file
    pub fn from_file(path: &std::path::Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }
    
    /// Save configuration to a YAML file
    pub fn to_file(&self, path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
        let yaml = serde_yaml::to_string(self)?;
        std::fs::write(path, yaml)?;
        Ok(())
    }
}
