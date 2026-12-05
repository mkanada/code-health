pub mod params;
pub mod server;

pub use server::{CodeHealth, Ctx, PING_BUDGET_TOKENS, tool_ping};

use std::sync::Arc;

use anyhow::Result;
use rmcp::ServiceExt;

use crate::{config::Config, root::Root};

/// Sobe o servidor MCP por stdio e espera o cliente encerrar.
///
/// Todo log vai para stderr; o stdout é só do transporte MCP (P03, item 6).
pub async fn serve(root: Root, config: Config) -> Result<()> {
    let ctx = Arc::new(Ctx { root, config });
    let servidor = CodeHealth::new(ctx);
    let transporte = rmcp::transport::stdio();
    let servico = servidor.serve(transporte).await?;
    servico.waiting().await?;
    Ok(())
}
