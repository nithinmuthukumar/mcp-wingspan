#![allow(dead_code)]
use std::sync::Arc;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::{
        router::{prompt::PromptRouter, tool::ToolRouter},
        wrapper::Parameters,
    },
    model::*,
    prompt, prompt_handler, prompt_router, schemars,
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use serde_json::json;
use tokio::sync::Mutex;

use crate::schema::WingspanData;

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct StructRequest {
    pub a: i32,
    pub b: i32,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct ExamplePromptArgs {
    /// A message to put in the prompt
    pub message: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct CounterAnalysisArgs {
    /// The target value you're trying to reach
    pub goal: i32,
    /// Preferred strategy: 'fast' or 'careful'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
}


#[derive(Clone)]
pub struct WingspanServer {
    data: Arc<WingspanData>,
}

impl WingspanServer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        let data = WingspanData::from_json_files("data").expect("Failed to load Wingspan Data");
        Self {
            data: Arc::new(data),
        }
    }

    fn _create_resource_text(&self, uri: &str, name: &str) -> Resource {
        RawResource::new(uri, name.to_string()).no_annotation()
    }

    fn serialize_to_json<T: serde::Serialize>(
        data: &T,
        error_msg: &'static str,
    ) -> Result<String, McpError> {
        serde_json::to_string(data)
            .map_err(|e| McpError::internal_error(
                error_msg,
                Some(json!({"reason": e.to_string()}))
            ))
    }
}

impl ServerHandler for WingspanServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::LATEST,
            capabilities: ServerCapabilities::builder()
                .enable_resources()
                .build(),
            server_info: Implementation::from_build_env(),
            instructions: Some("This server provides access to data from the Wingspan Board Game.".to_string()),
        }
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParam>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult {
            resources: vec![
                self._create_resource_text("wingspan://birds", "All bird cards"),
                self._create_resource_text("wingspan://goals", "All goals"),
                self._create_resource_text("wingspan://bonus", "All bonuses"),
                self._create_resource_text("wingspan://rulings", "General rulings")
            ],
            next_cursor: None,
        })
    }

    async fn read_resource(
        &self,
        ReadResourceRequestParam { uri }: ReadResourceRequestParam,
        _: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, McpError> {
        let data = self.data.as_ref();
        match uri.as_str() {
            "wingspan://birds" => Ok(ReadResourceResult {
                contents: vec![ResourceContents::text(
                    Self::serialize_to_json(&data.bird_cards, "Failed to serialize bird cards to JSON")?,
                    uri.clone()
                )],
            }),
            "wingspan://goals" => Ok(ReadResourceResult {
                contents: vec![ResourceContents::text(
                    Self::serialize_to_json(&data.goals, "Failed to serialize goals to JSON")?,
                    uri.clone()
                )],
            }),
            "wingspan://bonus" => Ok(ReadResourceResult {
                contents: vec![ResourceContents::text(
                    Self::serialize_to_json(&data.bonus_cards, "Failed to serialize bonus cards to JSON")?,
                    uri.clone()
                )],
            }),
            "wingspan://rulings" => Ok(ReadResourceResult {
                contents: vec![ResourceContents::text(
                    Self::serialize_to_json(&data.general_rulings, "Failed to serialize general rulings to JSON")?,
                    uri.clone()
                )],
            }),
            _ => Err(McpError::resource_not_found(
                "resource_not_found",
                Some(json!({"uri": uri}))
            )),
        }
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParam>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(ListResourceTemplatesResult {
            next_cursor: None,
            resource_templates: Vec::new(),
        })
    }

    async fn initialize(
        &self,
        _request: InitializeRequestParam,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, McpError> {
        if let Some(http_request_part) = context.extensions.get::<axum::http::request::Parts>() {
            let initialize_headers = &http_request_part.headers;
            let initialize_uri = &http_request_part.uri;
            tracing::info!(?initialize_headers, %initialize_uri, "initialize from http server");
        }
        Ok(self.get_info())
    }
}