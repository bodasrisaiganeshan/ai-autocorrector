use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// System configuration loaded from .autocorrect.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Config {
    /// Banned function names (e.g., gets, strcpy)
    #[serde(default)]
    pub banned_functions: Vec<String>,

    /// Custom pattern rules
    #[serde(default)]
    pub custom_patterns: Vec<CustomPattern>,

    /// Severity overrides for specific rules
    #[serde(default)]
    pub severity_overrides: Vec<SeverityOverride>,

    /// MCP server configuration
    pub mcp_servers: Vec<McpServerConfig>,

    /// Auto-fix settings
    #[serde(default)]
    pub auto_fix: AutoFixConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomPattern {
    pub pattern: String,
    pub severity: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeverityOverride {
    pub rule: String,
    pub severity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub name: String,
    pub endpoint: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutoFixConfig {
    #[serde(default = "default_false")]
    pub enabled: bool,
    #[serde(default = "default_confidence")]
    pub min_confidence: u8,
    #[serde(default)]
    pub categories: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

fn default_confidence() -> u8 {
    90
}

impl Default for Config {
    fn default() -> Self {
        Self {
            banned_functions: vec![
                "gets".to_string(),
                "strcpy".to_string(),
                "sprintf".to_string(),
            ],
            custom_patterns: vec![],
            severity_overrides: vec![],
            mcp_servers: vec![
                McpServerConfig {
                    name: "cert-c".to_string(),
                    endpoint: "unix:///tmp/mcp-cert.sock".to_string(),
                    enabled: true,
                },
                McpServerConfig {
                    name: "misra-c".to_string(),
                    endpoint: "unix:///tmp/mcp-misra.sock".to_string(),
                    enabled: true,
                },
            ],
            auto_fix: AutoFixConfig {
                enabled: false,
                min_confidence: 90,
                categories: vec!["syntax".to_string(), "security".to_string()],
            },
        }
    }
}

impl Config {
    /// Load configuration from a YAML file
    #[allow(dead_code)]
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    /// Load configuration or return default
    #[allow(dead_code)]
    pub fn load_or_default(path: Option<&Path>) -> Self {
        match path {
            Some(p) => Self::load(p).unwrap_or_default(),
            None => Self::default(),
        }
    }
}
