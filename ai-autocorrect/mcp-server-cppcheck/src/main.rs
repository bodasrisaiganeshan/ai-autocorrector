use anyhow::{Context, Result};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};
use std::process::Command;

/// MCP Server for Cppcheck - C/C++ Static Analysis
/// 
/// This server wraps cppcheck and exposes it via the Model Context Protocol.
/// It reads JSON-RPC requests from stdin and writes responses to stdout.

#[derive(Parser)]
#[command(name = "mcp-server-cppcheck")]
#[command(about = "MCP Server wrapping Cppcheck for C/C++ static analysis")]
struct Cli {
    /// Run in stdio mode (default)
    #[arg(long, default_value = "true")]
    stdio: bool,
}

// MCP Protocol Types
#[derive(Debug, Serialize, Deserialize)]
struct McpRequest {
    jsonrpc: String,
    id: Option<u64>,
    method: String,
    params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpResponse {
    jsonrpc: String,
    id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<McpError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpError {
    code: i32,
    message: String,
}

// Analysis Types
#[derive(Debug, Serialize, Deserialize)]
struct AnalyzeParams {
    file_path: String,
    #[serde(default)]
    content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Diagnostic {
    line: u32,
    column: u32,
    severity: String,
    message: String,
    rule: String,
    file: String,
    suggestion: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct AnalysisResult {
    file: String,
    diagnostics: Vec<Diagnostic>,
    tool: String,
    tool_version: String,
}

// Server capabilities
#[derive(Debug, Serialize, Deserialize)]
struct ServerInfo {
    name: String,
    version: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct InitializeResult {
    protocol_version: String,
    capabilities: Capabilities,
    server_info: ServerInfo,
}

#[derive(Debug, Serialize, Deserialize)]
struct Capabilities {
    tools: ToolsCapability,
}

#[derive(Debug, Serialize, Deserialize)]
struct ToolsCapability {
    list_changed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Tool {
    name: String,
    description: String,
    input_schema: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct ToolsListResult {
    tools: Vec<Tool>,
}

fn main() -> Result<()> {
    let _cli = Cli::parse();
    
    eprintln!("[mcp-server-cppcheck] Starting MCP server...");
    
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    
    for line in stdin.lock().lines() {
        let line = line.context("Failed to read line from stdin")?;
        
        if line.trim().is_empty() {
            continue;
        }
        
        eprintln!("[mcp-server-cppcheck] Received: {}", &line[..line.len().min(100)]);
        
        match serde_json::from_str::<McpRequest>(&line) {
            Ok(request) => {
                let response = handle_request(request);
                let response_json = serde_json::to_string(&response)?;
                writeln!(stdout, "{}", response_json)?;
                stdout.flush()?;
                eprintln!("[mcp-server-cppcheck] Sent response for method");
            }
            Err(e) => {
                eprintln!("[mcp-server-cppcheck] Failed to parse request: {}", e);
                let error_response = McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id: None,
                    result: None,
                    error: Some(McpError {
                        code: -32700,
                        message: format!("Parse error: {}", e),
                    }),
                };
                let response_json = serde_json::to_string(&error_response)?;
                writeln!(stdout, "{}", response_json)?;
                stdout.flush()?;
            }
        }
    }
    
    Ok(())
}

fn handle_request(request: McpRequest) -> McpResponse {
    let id = request.id;
    
    match request.method.as_str() {
        "initialize" => {
            let result = InitializeResult {
                protocol_version: "2024-11-05".to_string(),
                capabilities: Capabilities {
                    tools: ToolsCapability {
                        list_changed: false,
                    },
                },
                server_info: ServerInfo {
                    name: "mcp-server-cppcheck".to_string(),
                    version: "0.1.0".to_string(),
                },
            };
            
            McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::to_value(result).unwrap()),
                error: None,
            }
        }
        
        "initialized" => {
            // Notification, no response needed but we send one anyway
            McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!({})),
                error: None,
            }
        }
        
        "tools/list" => {
            let tools = vec![
                Tool {
                    name: "analyze".to_string(),
                    description: "Analyze a C/C++ file using cppcheck".to_string(),
                    input_schema: serde_json::json!({
                        "type": "object",
                        "properties": {
                            "file_path": {
                                "type": "string",
                                "description": "Path to the C/C++ file to analyze"
                            },
                            "content": {
                                "type": "string",
                                "description": "Optional: File content (if not reading from disk)"
                            }
                        },
                        "required": ["file_path"]
                    }),
                },
            ];
            
            let result = ToolsListResult { tools };
            
            McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::to_value(result).unwrap()),
                error: None,
            }
        }
        
        "tools/call" => {
            if let Some(params) = request.params {
                let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let arguments = params.get("arguments").cloned().unwrap_or(serde_json::json!({}));
                
                match tool_name {
                    "analyze" => {
                        match serde_json::from_value::<AnalyzeParams>(arguments) {
                            Ok(analyze_params) => {
                                match run_cppcheck(&analyze_params.file_path) {
                                    Ok(result) => McpResponse {
                                        jsonrpc: "2.0".to_string(),
                                        id,
                                        result: Some(serde_json::json!({
                                            "content": [{
                                                "type": "text",
                                                "text": serde_json::to_string_pretty(&result).unwrap()
                                            }]
                                        })),
                                        error: None,
                                    },
                                    Err(e) => McpResponse {
                                        jsonrpc: "2.0".to_string(),
                                        id,
                                        result: None,
                                        error: Some(McpError {
                                            code: -32000,
                                            message: format!("Analysis failed: {}", e),
                                        }),
                                    },
                                }
                            }
                            Err(e) => McpResponse {
                                jsonrpc: "2.0".to_string(),
                                id,
                                result: None,
                                error: Some(McpError {
                                    code: -32602,
                                    message: format!("Invalid params: {}", e),
                                }),
                            },
                        }
                    }
                    _ => McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: None,
                        error: Some(McpError {
                            code: -32601,
                            message: format!("Unknown tool: {}", tool_name),
                        }),
                    },
                }
            } else {
                McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(McpError {
                        code: -32602,
                        message: "Missing params".to_string(),
                    }),
                }
            }
        }
        
        _ => McpResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(McpError {
                code: -32601,
                message: format!("Method not found: {}", request.method),
            }),
        },
    }
}

fn run_cppcheck(file_path: &str) -> Result<AnalysisResult> {
    eprintln!("[mcp-server-cppcheck] Running cppcheck on: {}", file_path);
    
    // Run cppcheck with XML output
    let output = Command::new("cppcheck")
        .args([
            "--enable=all",
            "--xml",
            "--xml-version=2",
            "--suppress=missingIncludeSystem",
            file_path,
        ])
        .output()
        .context("Failed to execute cppcheck. Is it installed?")?;
    
    // cppcheck outputs to stderr for XML
    let stderr = String::from_utf8_lossy(&output.stderr);
    eprintln!("[mcp-server-cppcheck] Cppcheck output length: {} bytes", stderr.len());
    
    // Parse the XML output
    let diagnostics = parse_cppcheck_xml(&stderr)?;
    
    // Get cppcheck version
    let version_output = Command::new("cppcheck")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    
    Ok(AnalysisResult {
        file: file_path.to_string(),
        diagnostics,
        tool: "cppcheck".to_string(),
        tool_version: version_output,
    })
}

fn parse_cppcheck_xml(xml: &str) -> Result<Vec<Diagnostic>> {
    use quick_xml::events::Event;
    use quick_xml::Reader;
    
    let mut diagnostics = Vec::new();
    let mut reader = Reader::from_str(xml);
    
    let mut current_error: Option<(String, String, String)> = None; // (severity, msg, id)
    
    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                match e.name().as_ref() {
                    b"error" => {
                        let mut severity = String::new();
                        let mut msg = String::new();
                        let mut id = String::new();
                        
                        for attr in e.attributes().flatten() {
                            match attr.key.as_ref() {
                                b"severity" => severity = String::from_utf8_lossy(&attr.value).to_string(),
                                b"msg" => msg = String::from_utf8_lossy(&attr.value).to_string(),
                                b"id" => id = String::from_utf8_lossy(&attr.value).to_string(),
                                _ => {}
                            }
                        }
                        
                        current_error = Some((severity, msg, id));
                    }
                    b"location" => {
                        if let Some((ref severity, ref msg, ref id)) = current_error {
                            let mut file = String::new();
                            let mut line: u32 = 0;
                            let mut column: u32 = 0;
                            
                            for attr in e.attributes().flatten() {
                                match attr.key.as_ref() {
                                    b"file" => file = String::from_utf8_lossy(&attr.value).to_string(),
                                    b"line" => line = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0),
                                    b"column" => column = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0),
                                    _ => {}
                                }
                            }
                            
                            // Map cppcheck severity to our format
                            let mapped_severity = match severity.as_str() {
                                "error" => "critical",
                                "warning" => "warning",
                                "style" => "info",
                                "performance" => "warning",
                                "portability" => "info",
                                "information" => "info",
                                _ => "info",
                            };
                            
                            let suggestion = get_suggestion_for_rule(id, msg);
                            
                            diagnostics.push(Diagnostic {
                                line,
                                column,
                                severity: mapped_severity.to_string(),
                                message: msg.clone(),
                                rule: id.clone(),
                                file,
                                suggestion,
                            });
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == b"error" {
                    current_error = None;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                eprintln!("[mcp-server-cppcheck] XML parse error: {}", e);
                break;
            }
            _ => {}
        }
    }
    
    Ok(diagnostics)
}

fn get_suggestion_for_rule(rule_id: &str, msg: &str) -> String {
    match rule_id {
        "memleak" => "Free the allocated memory using free().",
        "resourceLeak" => "Close the resource/file handle.",
        "nullPointer" => "Check if the pointer is NULL before dereferencing it.",
        "arrayIndexOutOfBounds" => "Ensure index is within array bounds.",
        "bufferAccessOutOfBounds" => "Check buffer size boundaries.",
        "uninitvar" => "Initialize the variable before use.",
        "unreadVariable" => "Remove the variable assignment if unused.",
        "unusedVariable" => "Remove the unused variable.",
        "variableScope" => "Limit variable scope to where it is used.",
        "missingInclude" => "Add the missing header file.",
        "unusedFunction" => "Remove unused function or use [[maybe_unused]].",
        "unreachableCode" => "Remove or fix logic for unreachable code.",
        _ => if msg.contains("buffer") {
            "Check buffer boundaries."
        } else if msg.contains("null") || msg.contains("NULL") {
            "Add NULL check before use."
        } else if msg.contains("initialized") {
            "Initialize variable before use."
        } else if msg.contains("leak") {
            "Free allocated resources."
        } else {
            "Review code logic."
        }
    }.to_string()
}
