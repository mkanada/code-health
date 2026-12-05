use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use super::params::{HealthSummaryParams, LargestUnitsParams, PingParams};
use crate::{
    collectors::scc::{self, CollectError, Packages, SccReport},
    config::Config,
    report::{ToolText, fmt_br},
    root::Root,
    runner,
};

/// Teto de tokens da tool `ping` (a menor da tabela da especificação).
pub const PING_BUDGET_TOKENS: usize = 200;
/// Teto de tokens da tool `health_summary` (tabela da especificação).
pub const HEALTH_SUMMARY_BUDGET_TOKENS: usize = 1500;
/// Teto de tokens da tool `largest_units` (tabela da especificação).
pub const LARGEST_UNITS_BUDGET_TOKENS: usize = 1000;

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

    /// Totais por linguagem e pacote, maiores arquivos e mais complexos (scc).
    #[tool(
        name = "health_summary",
        description = "Resumo da saúde do código: totais por linguagem e pacote, maiores arquivos e mais complexos (scc)."
    )]
    pub async fn health_summary(&self, params: Parameters<HealthSummaryParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_health_summary(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(HEALTH_SUMMARY_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em health_summary: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em health_summary: {e}"
                ))])
            }
        }
    }

    /// Arquivos com mais código e complexidade (scc).
    #[tool(
        name = "largest_units",
        description = "Arquivos com mais código e complexidade (scc). `kind=file` no P04; `function` chega no P10."
    )]
    pub async fn largest_units(&self, params: Parameters<LargestUnitsParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_largest_units(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(LARGEST_UNITS_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em largest_units: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em largest_units: {e}"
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
            let nome = nome_da_raiz(ctx);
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

/// Lógica da tool `health_summary` (binário `scc` real).
pub fn tool_health_summary(ctx: &Ctx, p: &HealthSummaryParams) -> ToolText {
    tool_health_summary_with_bin(ctx, p, "scc")
}

/// Variante com binário injetável (o teste de `scc` ausente passa um nome
/// inexistente, como o passo sugere).
pub fn tool_health_summary_with_bin(ctx: &Ctx, p: &HealthSummaryParams, scc_bin: &str) -> ToolText {
    let top_n = ctx.top_n(p.common.top_n);
    let escopo_pedido = p.common.path.as_deref();
    let abs = match ctx.root.resolve(escopo_pedido) {
        Ok(a) => a,
        Err(e) => return ToolText::error(format!("{e:#}")),
    };
    let nome = nome_da_raiz(ctx);
    let git = git_resumo(&ctx.root);
    let rel = ctx.root.rel(&abs);
    let escopo = if rel.is_empty() {
        "repositório inteiro".to_string()
    } else {
        rel
    };
    let cabecalho_base = format!("code-health · {nome} @ {git}\nEscopo: {escopo}");
    match scc::collect_with_bin(&ctx.root, &abs, &ctx.config, scc_bin) {
        Ok(mut relatorio) => {
            relatorio.files = scc::filtrar_excluidos(relatorio.files, &ctx.config.general.exclude);
            // Só arquivos dentro do escopo (o `scc` já roda com `cwd = abs`,
            // mas o filtro garante quando o relatório vem de outra fonte).
            if !escopo_is_raiz(&escopo) {
                let prefixo = format!("{escopo}/");
                relatorio
                    .files
                    .retain(|f| f.path == escopo || f.path.starts_with(&prefixo));
            }
            monta_health_summary(&nome, &git, &escopo, &relatorio, top_n, &ctx.root)
        }
        Err(CollectError::Unavailable(motivo)) => {
            let mut texto = ToolText::new(format!(
                "{cabecalho_base}\nTotais por linguagem: indisponível"
            ));
            texto.push_warning(motivo);
            texto
        }
    }
}

/// Lógica da tool `largest_units` (binário `scc` real).
pub fn tool_largest_units(ctx: &Ctx, p: &LargestUnitsParams) -> ToolText {
    tool_largest_units_with_bin(ctx, p, "scc")
}

/// Variante com binário injetável (mesmo motivo do `health_summary`).
pub fn tool_largest_units_with_bin(ctx: &Ctx, p: &LargestUnitsParams, scc_bin: &str) -> ToolText {
    let kind = p.kind.as_deref().unwrap_or("file");
    if kind != "file" {
        return ToolText::error("ainda não disponível: extração de funções chega no P10");
    }
    let top_n = ctx.top_n(p.common.top_n);
    let abs = match ctx.root.resolve(p.common.path.as_deref()) {
        Ok(a) => a,
        Err(e) => return ToolText::error(format!("{e:#}")),
    };
    let nome = nome_da_raiz(ctx);
    let git = git_resumo(&ctx.root);
    let rel = ctx.root.rel(&abs);
    let escopo = if rel.is_empty() {
        "repositório inteiro".to_string()
    } else {
        rel
    };
    let cabecalho_base = format!("code-health · {nome} @ {git}\nEscopo: {escopo}");
    match scc::collect_with_bin(&ctx.root, &abs, &ctx.config, scc_bin) {
        Ok(mut relatorio) => {
            relatorio.files = scc::filtrar_excluidos(relatorio.files, &ctx.config.general.exclude);
            if !escopo_is_raiz(&escopo) {
                let prefixo = format!("{escopo}/");
                relatorio
                    .files
                    .retain(|f| f.path == escopo || f.path.starts_with(&prefixo));
            }
            if let Some(filtro) = p.lang.as_deref() {
                let quer = filtro.to_lowercase();
                relatorio.files.retain(|f| f.lang.to_lowercase() == quer);
            }
            let mut ordenados = relatorio.files;
            ordenados.sort_by(|a, b| {
                b.code
                    .cmp(&a.code)
                    .then(b.complexity.cmp(&a.complexity))
                    .then(a.path.cmp(&b.path))
            });
            let itens: Vec<String> = ordenados
                .into_iter()
                .take(top_n)
                .map(|f| format!("{}  {}  {}", f.path, fmt_br(f.code), fmt_br(f.complexity)))
                .collect();
            let mut texto = ToolText::new(cabecalho_base);
            texto.push_section("Maiores arquivos (código, complexidade)", itens);
            texto
        }
        Err(CollectError::Unavailable(motivo)) => {
            let mut texto = ToolText::new(cabecalho_base);
            texto.push_warning(motivo);
            texto
        }
    }
}

/// Monta o texto do `health_summary` a partir do relatório já filtrado.
///
/// Ponto de extensão (P04): as seções vêm de uma lista; os passos P05/P07/P08
/// acrescentam aqui as deles (duplicação, sem uso, variação) sem mexer no
/// resto. Hoje só há as duas do `scc`.
fn monta_health_summary(
    nome: &str,
    git: &str,
    escopo: &str,
    relatorio: &SccReport,
    top_n: usize,
    root: &Root,
) -> ToolText {
    // Totais por linguagem, por código (maior primeiro).
    let mut por_lang: HashMap<String, (usize, u64, u64)> = HashMap::new();
    for f in &relatorio.files {
        let e = por_lang.entry(f.lang.clone()).or_default();
        e.0 += 1;
        e.1 += f.code;
        e.2 += f.complexity;
    }
    let mut langs: Vec<(String, usize, u64, u64)> = por_lang
        .into_iter()
        .map(|(l, (n, c, x))| (l, n, c, x))
        .collect();
    langs.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    let totais = if langs.is_empty() {
        "nenhum arquivo".to_string()
    } else {
        langs
            .iter()
            .map(|(l, n, c, x)| {
                format!(
                    "{l} {} arq · {} código · complexidade {}",
                    fmt_br(*n as u64),
                    fmt_br(*c),
                    fmt_br(*x)
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    // Por pacote/crate (top_n por código).
    let pacotes = Packages::build(root);
    let mut por_pkg = pacotes.totais_por_codigo(&relatorio.files);
    por_pkg.truncate(top_n);
    let pkgs = if por_pkg.is_empty() {
        "nenhum pacote".to_string()
    } else {
        por_pkg
            .iter()
            .map(|(nome_pkg, code)| format!("{nome_pkg} {}", fmt_br(*code)))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let cabecalho = format!(
        "code-health · {nome} @ {git}\nEscopo: {escopo}\nTotais por linguagem: {totais}\nPor pacote/crate (top_n por código): {pkgs}"
    );
    let mut texto = ToolText::new(cabecalho);
    // Listas ranqueadas (cortáveis pelo orçamento).
    let mut maiores = relatorio.files.clone();
    maiores.sort_by(|a, b| {
        b.code
            .cmp(&a.code)
            .then(b.complexity.cmp(&a.complexity))
            .then(a.path.cmp(&b.path))
    });
    let itens_maiores: Vec<String> = maiores
        .into_iter()
        .take(top_n)
        .map(|f| format!("{}  {}", f.path, fmt_br(f.code)))
        .collect();
    let mut complexos = relatorio.files.clone();
    complexos.sort_by(|a, b| {
        b.complexity
            .cmp(&a.complexity)
            .then(b.code.cmp(&a.code))
            .then(a.path.cmp(&b.path))
    });
    let itens_complexos: Vec<String> = complexos
        .into_iter()
        .take(top_n)
        .map(|f| {
            format!(
                "{}  {}  ({} linhas)",
                f.path,
                fmt_br(f.complexity),
                fmt_br(f.lines)
            )
        })
        .collect();
    // Ponto de extensão: cada tupla vira uma seção numerada do `ToolText`.
    let secoes: Vec<(&str, Vec<String>)> = vec![
        ("Maiores arquivos (código)", itens_maiores),
        (
            "Mais complexos (complexidade scc; não compare entre linguagens)",
            itens_complexos,
        ),
    ];
    for (titulo, itens) in secoes {
        texto.push_section(titulo, itens);
    }
    texto
}

fn escopo_is_raiz(escopo: &str) -> bool {
    escopo == "repositório inteiro"
}

fn nome_da_raiz(ctx: &Ctx) -> String {
    ctx.root
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| ctx.root.path().display().to_string())
}

/// `abc1234 (limpo)` / `abc1234 (sujo: N arquivos)` / `sem git`.
fn git_resumo(root: &Root) -> String {
    let curto = runner::run_tool(
        "git",
        &["rev-parse", "--short", "HEAD"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.trim().to_string())
    .filter(|s| !s.is_empty());
    let Some(commit) = curto else {
        return "sem git".to_string();
    };
    let sujos = runner::run_tool(
        "git",
        &["status", "--porcelain"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.lines().filter(|l| !l.trim().is_empty()).count())
    .unwrap_or(0);
    if sujos == 0 {
        format!("{commit} (limpo)")
    } else {
        format!("{commit} (sujo: {sujos} arquivos)")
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

    #[test]
    fn sem_scc_vira_aviso_sem_erro() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_health_summary_with_bin(
            &ctx,
            &HealthSummaryParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
            },
            "code-health-programa-que-nao-existe-xyz",
        );
        assert!(!texto.is_error());
        let corpo = texto.render(HEALTH_SUMMARY_BUDGET_TOKENS);
        assert!(corpo.contains("scc não disponível"), "{corpo}");
        assert!(corpo.contains("aviso:"), "{corpo}");
    }

    #[test]
    fn largest_units_function_ainda_nao() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_largest_units(
            &ctx,
            &LargestUnitsParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
                kind: Some("function".to_string()),
                lang: None,
            },
        );
        assert!(texto.is_error());
        assert!(
            texto.render(LARGEST_UNITS_BUDGET_TOKENS).contains("P10"),
            "sem marcador P10"
        );
    }
}
