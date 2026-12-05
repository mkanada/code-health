pub mod params;
pub mod server;

pub use server::{
    CodeHealth, Ctx, DEAD_CODE_BUDGET_TOKENS, DUPLICATES_LITERAL_BUDGET_TOKENS,
    HEALTH_SUMMARY_BUDGET_TOKENS, HOTSPOTS_BUDGET_TOKENS, LARGEST_UNITS_BUDGET_TOKENS,
    LINT_SUMMARY_BUDGET_TOKENS, PING_BUDGET_TOKENS, SNAPSHOT_BUDGET_TOKENS, TREND_BUDGET_TOKENS,
    tool_dead_code, tool_dead_code_completo, tool_duplicates_literal,
    tool_duplicates_literal_with_bin, tool_health_summary, tool_health_summary_completo,
    tool_health_summary_with_bin, tool_health_summary_with_bins, tool_hotspots,
    tool_hotspots_completo, tool_largest_units, tool_largest_units_with_bin, tool_lint_summary,
    tool_lint_summary_completo, tool_ping, tool_snapshot, tool_snapshot_completo, tool_trend,
};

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
