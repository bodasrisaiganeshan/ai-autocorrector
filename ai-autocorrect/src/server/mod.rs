// Web server for dashboard
pub mod api;
pub mod websocket;

use warp::Filter;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Shared state between API and WebSocket handlers
#[derive(Clone)]
pub struct ServerState {
    pub analysis_results: Arc<RwLock<Vec<AnalysisResult>>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnalysisResult {
    pub id: String,
    pub filename: String,
    pub diagnostics: Vec<DiagnosticJson>,
    pub timestamp: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiagnosticJson {
    pub line: usize,
    pub column: usize,
    pub severity: String,
    pub message: String,
    pub rule_id: String,
    pub confidence: u8,
    pub fix_suggestion: Option<String>,
}

impl ServerState {
    pub fn new() -> Self {
        Self {
            analysis_results: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

impl Default for ServerState {
    fn default() -> Self {
        Self::new()
    }
}

/// Start the dashboard server
pub async fn start_server(port: u16) {
    let state = ServerState::new();
    
    // API routes
    let api_routes = api::routes(state.clone());
    
    // WebSocket route
    let ws_route = websocket::routes(state.clone());
    
    // Static files (for serving React frontend)
    let static_route = warp::path("static")
        .and(warp::fs::dir("./dashboard/dist"));
    
    // Combine all routes
    let routes = api_routes
        .or(ws_route)
        .or(static_route)
        .with(warp::cors().allow_any_origin());
    
    println!("🚀 Dashboard server starting on http://localhost:{}", port);
    println!("   API: http://localhost:{}/api", port);
    println!("   WebSocket: ws://localhost:{}/ws", port);
    
    warp::serve(routes)
        .run(([127, 0, 0, 1], port))
        .await;
}
