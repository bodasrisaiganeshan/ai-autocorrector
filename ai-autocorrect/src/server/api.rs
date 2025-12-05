use warp::{Filter, Rejection, Reply};
use serde::{Deserialize, Serialize};
use crate::server::{ServerState, AnalysisResult, DiagnosticJson};
use crate::{ast, diagnostic, encoder, mcp, prevalidation};
use chrono::Local;

#[derive(Debug, Deserialize)]
struct AnalyzeRequest {
    filename: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct AnalyzeResponse {
    id: String,
    diagnostics: Vec<DiagnosticJson>,
    success: bool,
    message: String,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    version: String,
    uptime: String,
}

/// Create API routes
pub fn routes(
    state: ServerState,
) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    health()
        .or(analyze(state.clone()))
        .or(list_results(state.clone()))
        .or(get_result(state))
}

/// GET /api/health - Server health check
fn health() -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    warp::path!("api" / "health")
        .and(warp::get())
        .map(|| {
            warp::reply::json(&HealthResponse {
                status: "healthy".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                uptime: "active".to_string(),
            })
        })
}

/// POST /api/analyze - Analyze code
fn analyze(
    state: ServerState,
) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    warp::path!("api" / "analyze")
        .and(warp::post())
        .and(warp::body::json())
        .and(with_state(state))
        .and_then(handle_analyze)
}

/// GET /api/results - List all analysis results
fn list_results(
    state: ServerState,
) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    warp::path!("api" / "results")
        .and(warp::get())
        .and(with_state(state))
        .and_then(handle_list_results)
}

/// GET /api/results/:id - Get specific analysis result
fn get_result(
    state: ServerState,
) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    warp::path!("api" / "results" / String)
        .and(warp::get())
        .and(with_state(state))
        .and_then(handle_get_result)
}

// Helper to pass state to handlers
fn with_state(
    state: ServerState,
) -> impl Filter<Extract = (ServerState,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || state.clone())
}

/// Handle analyze request
async fn handle_analyze(
    req: AnalyzeRequest,
    state: ServerState,
) -> Result<impl Reply, Rejection> {
    // Perform analysis
    match analyze_code(&req.content).await {
        Ok(diagnostics) => {
            let id = uuid::Uuid::new_v4().to_string();
            
            // Convert to JSON format
            let diag_json: Vec<DiagnosticJson> = diagnostics
                .iter()
                .map(|d| DiagnosticJson {
                    line: d.line,
                    column: d.column,
                    severity: format!("{:?}", d.severity),
                    message: d.message.clone(),
                    rule_id: d.rule_id.clone(),
                    confidence: d.confidence,
                    fix_suggestion: d.fix_suggestion.clone(),
                })
                .collect();
            
            // Store result
            let result = AnalysisResult {
                id: id.clone(),
                filename: req.filename,
                diagnostics: diag_json.clone(),
                timestamp: Local::now().to_rfc3339(),
            };
            
            state.analysis_results.write().await.push(result);
            
            Ok(warp::reply::json(&AnalyzeResponse {
                id,
                diagnostics: diag_json,
                success: true,
                message: "Analysis complete".to_string(),
            }))
        }
        Err(e) => {
            Ok(warp::reply::json(&AnalyzeResponse {
                id: String::new(),
                diagnostics: Vec::new(),
                success: false,
                message: format!("Analysis failed: {}", e),
            }))
        }
    }
}

/// Handle list results request
async fn handle_list_results(state: ServerState) -> Result<impl Reply, Rejection> {
    let results = state.analysis_results.read().await;
    Ok(warp::reply::json(&*results))
}

/// Handle get result request
async fn handle_get_result(id: String, state: ServerState) -> Result<impl Reply, Rejection> {
    let results = state.analysis_results.read().await;
    
    if let Some(result) = results.iter().find(|r| r.id == id) {
        Ok(warp::reply::json(result))
    } else {
        Ok(warp::reply::json(&serde_json::json!({
            "error": "Result not found"
        })))
    }
}

/// Perform code analysis (public for WebSocket handler)
pub async fn analyze_code(code: &str) -> anyhow::Result<Vec<diagnostic::DecodedDiagnostic>> {
    // Pre-validation
    prevalidation::validate_basic_syntax(code)?;
    
    // Build AST
    let tree = ast::build_ast(code)?;
    
    // Encode delta
    let delta = encoder::encode_ast_delta(&tree, None)?;
    
    // Query MCP servers
    let diagnostics = mcp::query_mcp_servers(&delta).await?;
    
    // Decode diagnostics
    let decoded = diagnostic::decode_diagnostics(&diagnostics, code)?;
    
    Ok(decoded)
}
