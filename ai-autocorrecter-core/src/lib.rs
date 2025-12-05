/// Pre-validation layer for basic syntax checks
pub mod validator;

/// Incremental AST construction and management
pub mod ast_builder;

/// Binary delta encoder for efficient MCP communication
pub mod binary_encoder;

/// MCP connector for persistent communication with analysis servers
pub mod mcp_connector;

/// Diagnostic decoder that maps error codes to messages
pub mod diagnostic_decoder;

/// Auto-fix engine for applying corrections
pub mod auto_fixer;

/// Report generator for various output formats
pub mod reporter;

/// Configuration management
pub mod config;

/// Error types
pub mod error;
