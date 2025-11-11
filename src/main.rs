mod schema;
mod wingspan_server;
use std::error::Error;
use std::sync::Arc;
use axum::{Router, serve};
use axum::routing::any_service;
use rmcp::serve_server;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::{ServiceExt};
use tokio::net::TcpListener;
use crate::wingspan_server::WingspanServer;
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let server = WingspanServer::new();
    let http_service = StreamableHttpService::new(move||Ok(server.clone()),Arc::new(LocalSessionManager::default()),StreamableHttpServerConfig::default());
    let app = Router::new().route("/",any_service(http_service));
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    serve(listener,app).await?;
    
    Ok(())
}