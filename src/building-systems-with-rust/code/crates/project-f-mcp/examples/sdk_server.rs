#![forbid(unsafe_code)]
//! Two of Project F's tools, written with the official Rust SDK (Chapter 33).
//!
//! Run it with a directory for the store: `cargo run --example sdk_server -- DIR`

use mcp::tools::Store;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{ServiceExt, schemars, tool, tool_router, transport::stdio};
use std::error::Error;
use std::path::Path;
use std::sync::Arc;

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct GetParams {
    /// The exact key
    key: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct EchoParams {
    /// Text to echo back
    message: String,
}

#[derive(Clone)]
struct SdkServer {
    store: Arc<Store>,
}

#[tool_router(server_handler)]
impl SdkServer {
    #[tool(description = "Echoes a text message back to the caller.")]
    fn echo(&self, Parameters(EchoParams { message }): Parameters<EchoParams>) -> String {
        message
    }

    #[tool(
        description = "Returns the value stored under a key.",
        annotations(read_only_hint = true)
    )]
    async fn kv_get(
        &self,
        Parameters(GetParams { key }): Parameters<GetParams>,
    ) -> Result<String, String> {
        let store = Arc::clone(&self.store);
        let read = move || store.with(|engine| engine.get(key.as_bytes()));
        let value = tokio::task::spawn_blocking(read)
            .await
            .map_err(|_| "the tool failed")??
            .ok_or("no such key")?;
        String::from_utf8(value).map_err(|_| "the value isn't text".to_owned())
    }
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn Error>> {
    let dir = std::env::args_os().nth(1).ok_or("expected a directory")?;
    let store = Arc::new(Store::open(Path::new(&dir))?);
    let server = SdkServer {
        store: Arc::clone(&store),
    };
    server.serve(stdio()).await?.waiting().await?;
    Ok(store.close()?)
}
