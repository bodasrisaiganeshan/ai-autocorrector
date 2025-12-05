use thiserror::Error;

#[derive(Error, Debug)]
pub enum AutocorrectError {
    #[error("Validation failed: {0}")]
    ValidationError(String),

    #[error("AST parsing failed: {0}")]
    AstError(String),

    #[error("MCP communication failed: {0}")]
    McpError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

pub type Result<T> = std::result::Result<T, AutocorrectError>;
