use warp::{Filter, Rejection, Reply};
use warp::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use crate::server::ServerState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct WsRequest {
    #[serde(rename = "type")]
    msg_type: String,
    content: Option<String>,
}

#[derive(Debug, Serialize)]
struct WsResponse {
    #[serde(rename = "type")]
    msg_type: String,
    data: serde_json::Value,
}

/// Create WebSocket route
pub fn routes(
    state: ServerState,
) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    warp::path("ws")
        .and(warp::ws())
        .and(with_state(state))
        .map(|ws: warp::ws::Ws, state| {
            ws.on_upgrade(move |socket| handle_websocket(socket, state))
        })
}

fn with_state(
    state: ServerState,
) -> impl Filter<Extract = (ServerState,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || state.clone())
}

/// Handle WebSocket connection
async fn handle_websocket(ws: WebSocket, state: ServerState) {
    let (mut tx, mut rx) = ws.split();
    
    // Send welcome message
    let welcome = WsResponse {
        msg_type: "connected".to_string(),
        data: serde_json::json!({
            "message": "Connected to AI-Autocorrect WebSocket server",
            "version": env!("CARGO_PKG_VERSION")
        }),
    };
    
    if let Ok(msg) = serde_json::to_string(&welcome) {
        let _ = tx.send(Message::text(msg)).await;
    }
    
    // Handle incoming messages
    while let Some(result) = rx.next().await {
        match result {
            Ok(msg) => {
                if let Ok(text) = msg.to_str() {
                    if let Ok(request) = serde_json::from_str::<WsRequest>(text) {
                        let response = handle_ws_request(request, &state).await;
                        
                        if let Ok(response_text) = serde_json::to_string(&response) {
                            let _ = tx.send(Message::text(response_text)).await;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("WebSocket error: {}", e);
                break;
            }
        }
    }
}

/// Handle WebSocket request
async fn handle_ws_request(request: WsRequest, state: &ServerState) -> WsResponse {
    match request.msg_type.as_str() {
        "ping" => WsResponse {
            msg_type: "pong".to_string(),
            data: serde_json::json!({}),
        },
        
        "analyze" => {
            if let Some(content) = request.content {
                // Perform analysis
                match crate::server::api::analyze_code(&content).await {
                    Ok(diagnostics) => {
                        WsResponse {
                            msg_type: "diagnostics".to_string(),
                            data: serde_json::json!({
                                "issues": diagnostics.len(),
                                "diagnostics": diagnostics
                            }),
                        }
                    }
                    Err(e) => {
                        WsResponse {
                            msg_type: "error".to_string(),
                            data: serde_json::json!({
                                "message": format!("Analysis failed: {}", e)
                            }),
                        }
                    }
                }
            } else {
                WsResponse {
                    msg_type: "error".to_string(),
                    data: serde_json::json!({
                        "message": "No content provided"
                    }),
                }
            }
        }
        
        "list_results" => {
            let results = state.analysis_results.read().await;
            WsResponse {
                msg_type: "results".to_string(),
                data: serde_json::json!(&*results),
            }
        }
        
        _ => WsResponse {
            msg_type: "error".to_string(),
            data: serde_json::json!({
                "message": format!("Unknown message type: {}", request.msg_type)
            }),
        },
    }
}
