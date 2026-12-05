use std::sync::Arc;

use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use super::params::PingParams;
use crate::{config::Config, report::ToolText, root::Root};

/// Teto de tokens da tool `ping` (a menor da tabela da especificação).
pub const PING_BUDGET_TOKENS: usize = 200;

/// Contexto compartilhado das tools: raiz, config e (a partir do P08) o banco.
#[derive(Debug, Clone)]
pub struct Ctx {
    pub root: Root,
    pub config: Config,
}

impl Ctx {
    /// `top_n` pedido, ou o padrão da config.
    pub fn top_n(&self, pedido: Option<usize>) -> usize {
        pedido.unwrap_or(self.config.general.top_n)
    }
}

/// Servidor MCP do code-health.
#[derive(Debug, Clone)]
pub struct CodeHealth {
    ctx: Arc<Ctx>,
}

impl CodeHealth {
    pub fn new(ctx: Arc<Ctx>) -> Self {
        Self { ctx }
    }
}

#[tool_router]
impl CodeHealth {
    /// Verifica que o servidor está no ar e mostra a raiz analisada.
    #[tool(
        name = "ping",
        description = "Verifica que o servidor está no ar e mostra a raiz analisada."
    )]
    pub async fn ping(&self, params: Parameters<PingParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        // Coletores rodam processos e são lentos: nunca bloqueie o runtime.
        let saida = tokio::task::spawn_blocking(move || tool_ping(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(PING_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em ping: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em ping: {e}"
                ))])
            }
        }
    }
}

#[tool_handler]
impl ServerHandler for CodeHealth {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "code-health",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(
                "Mede a saúde de código Rust e Dart/Flutter do repositório local.\n\
                 Toda tool aceita `path` (padrão: a raiz) e `top_n` (padrão: 10).\n\
                 Rode `review_changes` antes de encerrar uma tarefa.",
            )
    }
}

/// Lógica da tool `ping`, síncrona para a CLI `report` (P04) usar também.
pub fn tool_ping(ctx: &Ctx, p: &PingParams) -> ToolText {
    let pedido = p.common.path.as_deref();
    match ctx.root.resolve(pedido) {
        Ok(abs) => {
            let nome = ctx
                .root
                .path()
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| ctx.root.path().display().to_string());
            let rel = ctx.root.rel(&abs);
            let mostra = if rel.is_empty() { "." } else { &rel };
            ToolText::new(format!(
                "code-health {} · raiz {nome} · path {mostra}",
                env!("CARGO_PKG_VERSION")
            ))
        }
        Err(e) => ToolText::error(format!("{e:#}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx_tmp() -> (tempfile::TempDir, Ctx) {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Ctx {
            root: Root::new(dir.path()),
            config: Config::default(),
        };
        (dir, ctx)
    }

    #[test]
    fn ping_mostra_versao_e_raiz() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_ping(
            &ctx,
            &PingParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
            },
        );
        assert!(!texto.is_error());
        let corpo = texto.render(PING_BUDGET_TOKENS);
        assert!(corpo.contains("code-health"), "{corpo}");
        assert!(corpo.contains(env!("CARGO_PKG_VERSION")), "{corpo}");
    }

    #[test]
    fn ping_fora_da_raiz_e_erro() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_ping(
            &ctx,
            &PingParams {
                common: super::super::params::Common {
                    path: Some("../..".to_string()),
                    top_n: None,
                },
            },
        );
        assert!(texto.is_error());
        assert!(
            texto
                .render(PING_BUDGET_TOKENS)
                .contains("caminho fora do repositório"),
        );
    }

    #[test]
    fn top_n_cai_no_padrao_da_config() {
        let (_tmp, ctx) = ctx_tmp();
        assert_eq!(ctx.top_n(None), 10);
        assert_eq!(ctx.top_n(Some(3)), 3);
    }
}
