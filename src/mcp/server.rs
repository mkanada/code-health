use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use super::params::{
    DeadCodeParams, DuplicatesLiteralParams, HealthSummaryParams, HotspotsParams,
    LargestUnitsParams, LintSummaryParams, PingParams, SnapshotParams, TrendParams,
};
use crate::{
    collectors::{
        cache, clippy, dart_analyze, dart_linter, dart_pkgs, exclude,
        git::{self, Churn},
        jscpd::{self, JscpdReport},
        rust_ws,
        scc::{self, CollectError, Packages, SccReport},
        shear,
    },
    config::Config,
    report::{ToolText, fmt_br},
    root::Root,
    runner,
    store::{self, Metrica, Store},
};

/// Teto de tokens da tool `ping` (a menor da tabela da especificação).
pub const PING_BUDGET_TOKENS: usize = 200;
/// Teto de tokens da tool `health_summary` (tabela da especificação).
pub const HEALTH_SUMMARY_BUDGET_TOKENS: usize = 1500;
/// Teto de tokens da tool `largest_units` (tabela da especificação).
pub const LARGEST_UNITS_BUDGET_TOKENS: usize = 1000;
/// Teto de tokens da tool `duplicates_literal` (tabela da especificação).
pub const DUPLICATES_LITERAL_BUDGET_TOKENS: usize = 1500;
/// Teto de tokens da tool `dead_code` (tabela da especificação).
pub const DEAD_CODE_BUDGET_TOKENS: usize = 1000;
/// Teto de tokens da tool `lint_summary` (tabela da especificação).
pub const LINT_SUMMARY_BUDGET_TOKENS: usize = 1000;
/// Teto de tokens da tool `snapshot` (tabela da especificação).
pub const SNAPSHOT_BUDGET_TOKENS: usize = 200;
/// Teto de tokens da tool `trend` (tabela da especificação).
pub const TREND_BUDGET_TOKENS: usize = 500;
/// Teto de tokens da tool `hotspots` (tabela da especificação).
pub const HOTSPOTS_BUDGET_TOKENS: usize = 1000;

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

    /// Arquivos com mais código e complexidade; `kind=function` lista
    /// funções e métodos (tree-sitter, P10).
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

    /// Pares de trechos duplicados (jscpd).
    #[tool(
        name = "duplicates_literal",
        description = "Pares de trechos duplicados (jscpd): arquivo:linhas, tamanho em tokens e % do total."
    )]
    pub async fn duplicates_literal(
        &self,
        params: Parameters<DuplicatesLiteralParams>,
    ) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida =
            tokio::task::spawn_blocking(move || tool_duplicates_literal(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(DUPLICATES_LITERAL_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em duplicates_literal: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em duplicates_literal: {e}"
                ))])
            }
        }
    }

    /// Código sem uso em Rust e Dart (shear + dart_code_linter).
    #[tool(
        name = "dead_code",
        description = "Código sem uso: dependências Rust, arquivos .rs órfãos, arquivos e membros Dart sem uso."
    )]
    pub async fn dead_code(&self, params: Parameters<DeadCodeParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_dead_code(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(DEAD_CODE_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em dead_code: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em dead_code: {e}"
                ))])
            }
        }
    }

    /// Lints de clippy e dart analyze agregados por regra e arquivo.
    #[tool(
        name = "lint_summary",
        description = "Resumo de lints (clippy + dart analyze): ocorrências por regra e arquivos com mais ocorrências."
    )]
    pub async fn lint_summary(&self, params: Parameters<LintSummaryParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_lint_summary(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(LINT_SUMMARY_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em lint_summary: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em lint_summary: {e}"
                ))])
            }
        }
    }

    /// Métricas atuais gravadas no SQLite, ligadas ao commit.
    #[tool(
        name = "snapshot",
        description = "Grava as métricas atuais no SQLite (histórico ligado ao commit)."
    )]
    pub async fn snapshot(&self, params: Parameters<SnapshotParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_snapshot(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(SNAPSHOT_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em snapshot: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em snapshot: {e}"
                ))])
            }
        }
    }

    /// Série de uma métrica pelos snapshots.
    #[tool(
        name = "trend",
        description = "Série de uma métrica (ex.: code, dup_pct, lints) pelos snapshots."
    )]
    pub async fn trend(&self, params: Parameters<TrendParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_trend(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(TREND_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em trend: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em trend: {e}"
                ))])
            }
        }
    }

    /// Arquivos ordenados por complexidade × churn (git).
    #[tool(
        name = "hotspots",
        description = "Arquivos ordenados por complexidade × frequência de alteração (churn do git)."
    )]
    pub async fn hotspots(&self, params: Parameters<HotspotsParams>) -> CallToolResult {
        let ctx = self.ctx.clone();
        let pedido = params.0;
        let saida = tokio::task::spawn_blocking(move || tool_hotspots(&ctx, &pedido)).await;
        match saida {
            Ok(texto) => {
                let corpo = texto.render(HOTSPOTS_BUDGET_TOKENS);
                if texto.is_error() {
                    CallToolResult::error(vec![ContentBlock::text(corpo)])
                } else {
                    CallToolResult::success(vec![ContentBlock::text(corpo)])
                }
            }
            Err(e) => {
                tracing::error!("pânico em hotspots: {e}");
                CallToolResult::error(vec![ContentBlock::text(format!(
                    "erro interno em hotspots: {e}"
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

/// Lógica da tool `health_summary` (binários reais).
pub fn tool_health_summary(ctx: &Ctx, p: &HealthSummaryParams) -> ToolText {
    tool_health_summary_with_bins(ctx, p, "scc", "jscpd")
}

/// Variante com binário do `scc` injetável (o teste de `scc` ausente passa um
/// nome inexistente, como o passo sugere); `jscpd` é o real.
pub fn tool_health_summary_with_bin(ctx: &Ctx, p: &HealthSummaryParams, scc_bin: &str) -> ToolText {
    tool_health_summary_with_bins(ctx, p, scc_bin, "jscpd")
}

/// Variante com os dois binários injetáveis (testes herméticos do P05).
pub fn tool_health_summary_with_bins(
    ctx: &Ctx,
    p: &HealthSummaryParams,
    scc_bin: &str,
    jscpd_bin: &str,
) -> ToolText {
    tool_health_summary_completo(
        ctx,
        p,
        scc_bin,
        jscpd_bin,
        "cargo",
        "cargo-shear",
        "dart",
        None,
    )
}

/// Variante com todos os binários injetáveis (testes herméticos do P07;
/// `dcl_forcado = None` resolve de verdade por pacote).
#[allow(clippy::too_many_arguments)]
pub fn tool_health_summary_completo(
    ctx: &Ctx,
    p: &HealthSummaryParams,
    scc_bin: &str,
    jscpd_bin: &str,
    cargo_bin: &str,
    shear_bin: &str,
    dart_bin: &str,
    dcl_forcado: Option<dart_linter::DclComo>,
) -> ToolText {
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
        rel.clone()
    };
    let cabecalho_base = format!("code-health · {nome} @ {git}\nEscopo: {escopo}");
    // Variação histórica (P08): snapshot anterior ao HEAD, se houver.
    let (delta, sem_historico) = delta_anterior(ctx);
    // A parte de duplicação não depende do `scc`: calcula antes.
    let dup = resumo_duplicacao(ctx, &abs, &rel, jscpd_bin);
    // Lento (Rust + Dart) também não depende do `scc`.
    let lento = coleta_lenta(
        ctx,
        &abs,
        false,
        cargo_bin,
        shear_bin,
        dart_bin,
        dart_bin,
        dcl_forcado,
    );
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
            monta_health_summary(
                &nome,
                &git,
                &escopo,
                &relatorio,
                top_n,
                &ctx.root,
                &dup,
                &lento,
                delta.as_ref(),
                sem_historico,
            )
        }
        Err(CollectError::Unavailable(motivo)) => {
            let mut cab = format!("{cabecalho_base}\nTotais por linguagem: indisponível");
            if let DupResumo::Linha(linha) = &dup {
                cab.push('\n');
                cab.push_str(linha);
            }
            cab.push('\n');
            cab.push_str(&lento.linha_sem_uso());
            cab.push('\n');
            cab.push_str(&lento.linha_lints());
            if sem_historico {
                cab.push_str("\nSem snapshot anterior; rode snapshot para começar o histórico");
            }
            let mut texto = ToolText::new(cab);
            texto.push_warning(motivo);
            if let DupResumo::Aviso(m) = &dup {
                texto.push_warning(m.clone());
            }
            for aviso in &lento.avisos {
                texto.push_warning(aviso.clone());
            }
            texto
        }
    }
}

/// Lógica da tool `duplicates_literal` (binário `jscpd` real).
pub fn tool_duplicates_literal(ctx: &Ctx, p: &DuplicatesLiteralParams) -> ToolText {
    tool_duplicates_literal_with_bin(ctx, p, "jscpd")
}

/// Variante com binário injetável (mesmo motivo do `health_summary`).
pub fn tool_duplicates_literal_with_bin(
    ctx: &Ctx,
    p: &DuplicatesLiteralParams,
    jscpd_bin: &str,
) -> ToolText {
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
        rel.clone()
    };
    let cabecalho_base = format!("code-health · {nome} @ {git}\nEscopo: {escopo}");
    let min_tokens = p.min_tokens.unwrap_or(ctx.config.jscpd.min_tokens as u32);
    match relatorio_jscpd(ctx, &abs, &rel, min_tokens, jscpd_bin) {
        Ok(relatorio) => {
            let itens: Vec<String> = relatorio
                .clones
                .iter()
                .filter(|c| {
                    p.lang
                        .as_deref()
                        .is_none_or(|f| c.format.to_lowercase() == f.to_lowercase())
                })
                .take(top_n)
                .map(|c| {
                    format!(
                        "{}:{}-{}  ≈  {}:{}-{}   ({} tokens, {} linhas)",
                        c.a.path,
                        c.a.start,
                        c.a.end,
                        c.b.path,
                        c.b.start,
                        c.b.end,
                        fmt_br(c.tokens as u64),
                        fmt_br(c.lines as u64),
                    )
                })
                .collect();
            let mut texto = ToolText::new(format!(
                "{cabecalho_base}\nDuplicação literal: {} das linhas ({} de {}) · {} pares · min_tokens {min_tokens}",
                fmt_pct_br(relatorio.percentage),
                fmt_br(relatorio.duplicated_lines),
                fmt_br(relatorio.total_lines),
                fmt_br(relatorio.clones.len() as u64),
            ));
            let titulo = match p.lang.as_deref() {
                Some(f) => format!("Pares ({f}, min_tokens {min_tokens})"),
                None => format!("Pares (min_tokens {min_tokens})"),
            };
            texto.push_section(titulo, itens);
            texto
        }
        Err(jscpd::CollectError::Unavailable(motivo)) => {
            let mut texto = ToolText::new(cabecalho_base);
            texto.push_warning(motivo);
            texto
        }
    }
}

/// Resultado da parte de duplicação do `health_summary` (P05).
enum DupResumo {
    /// Linha de cabeçalho (`Duplicação literal: 3,8% (918 pares)`).
    Linha(String),
    /// `jscpd` indisponível: a linha vira aviso.
    Aviso(String),
}

/// Relatório do `jscpd` com cache (coletor `fast`: roda de novo se não `Fresh`).
///
/// Medido no P05: 0,68 s no `zywny-aprendizado`, bem abaixo dos 15 s que
/// fariam dele um coletor `slow` — por isso não há parâmetro `refresh`.
fn relatorio_jscpd(
    ctx: &Ctx,
    escopo_abs: &std::path::Path,
    escopo_rel: &str,
    min_tokens: u32,
    bin: &str,
) -> Result<JscpdReport, jscpd::CollectError> {
    let params = serde_json::json!({
        "min_tokens": min_tokens,
        "exclude": ctx.config.general.exclude,
        "scope": escopo_rel,
    });
    let chave = cache::chave(escopo_rel, &params);
    if let Some(leitura) = cache::ler::<JscpdReport>(&ctx.root, "jscpd", &chave)
        && leitura.frescor.is_fresh()
    {
        return Ok(jscpd::filtrar_excluidos(
            leitura.dados,
            &ctx.config.general.exclude,
        ));
    }
    let inicio = std::time::Instant::now();
    let head = cache::head_atual(&ctx.root);
    let worktree = cache::worktree_atual(&ctx.root);
    let mut relatorio =
        jscpd::collect_with_bin(&ctx.root, escopo_abs, &ctx.config, min_tokens, bin)?;
    relatorio = jscpd::filtrar_excluidos(relatorio, &ctx.config.general.exclude);
    if let Err(e) = cache::gravar(
        &ctx.root,
        "jscpd",
        &chave,
        &params,
        &head,
        &worktree,
        inicio.elapsed().as_millis() as u64,
        &relatorio,
    ) {
        tracing::warn!("cache do jscpd não gravado: {e:#}");
    }
    Ok(relatorio)
}

/// Linha (ou aviso) de duplicação para o `health_summary`.
fn resumo_duplicacao(
    ctx: &Ctx,
    escopo_abs: &std::path::Path,
    escopo_rel: &str,
    bin: &str,
) -> DupResumo {
    let min_tokens = ctx.config.jscpd.min_tokens as u32;
    match relatorio_jscpd(ctx, escopo_abs, escopo_rel, min_tokens, bin) {
        Ok(rel) => DupResumo::Linha(format!(
            "Duplicação literal: {} ({} pares)",
            fmt_pct_br(rel.percentage),
            fmt_br(rel.clones.len() as u64),
        )),
        Err(jscpd::CollectError::Unavailable(motivo)) => DupResumo::Aviso(motivo),
    }
}

/// Porcentagem com uma casa e vírgula decimal (`3,8%`), como no exemplo.
fn fmt_pct_br(pct: f64) -> String {
    format!("{pct:.1}").replace('.', ",") + "%"
}

/// Dados lentos (Rust + Dart) que alimentam `health_summary`, `dead_code` e
/// `lint_summary` (P07).
#[derive(Debug, Default)]
struct Lento {
    /// Itens sem uso (Rust primeiro, depois Dart — cada coletor já ordena).
    sem_uso: Vec<shear::DeadItem>,
    /// Lints de clippy e `dart analyze` juntos.
    lints: Vec<clippy::LintHit>,
    /// Métricas por função Dart (ordenadas por complexidade).
    funcoes: Vec<dart_linter::FnMetric>,
    /// Avisos: coletores indisponíveis, `Stale`, sem `pub get`.
    avisos: Vec<String>,
}

impl Lento {
    fn linha_sem_uso(&self) -> String {
        format!(
            "Sem uso: {} (detalhe em dead_code)",
            conta(self.sem_uso.len())
        )
    }

    fn linha_lints(&self) -> String {
        format!(
            "Lints: {} (detalhe em lint_summary)",
            fmt_br(self.lints.len() as u64)
        )
    }
}

/// Roda os coletores lentos dos workspaces/pacotes sob o escopo.
///
/// Cada coletor usa o cache mesmo `Stale` (com aviso de idade), salvo com
/// `refresh = true`. Ferramenta ausente vira aviso, nunca erro.
#[allow(clippy::too_many_arguments)]
fn coleta_lenta(
    ctx: &Ctx,
    escopo_abs: &std::path::Path,
    refresh: bool,
    cargo_bin: &str,
    shear_bin: &str,
    dart_bin: &str,
    dcl_bin: &str,
    dcl_forcado: Option<dart_linter::DclComo>,
) -> Lento {
    let mut saida = Lento::default();
    for ws in rust_ws::rust_workspaces(&ctx.root, escopo_abs, &ctx.config.general.exclude) {
        match clippy::collect_lento(&ctx.root, &ws, &ctx.config, cargo_bin, refresh) {
            Ok(lento) => {
                saida.lints.extend(lento.dados.report.hits);
                saida.avisos.extend(lento.dados.avisos);
                saida.avisos.extend(lento.aviso_stale);
            }
            Err(e) => saida.avisos.push(format!("{e:#}")),
        }
        match shear::collect_lento(&ctx.root, &ws, &ctx.config, shear_bin, refresh) {
            Ok(lento) => {
                saida.sem_uso.extend(lento.dados.items);
                saida.avisos.extend(lento.aviso_stale);
            }
            Err(e) => saida.avisos.push(format!("{e:#}")),
        }
    }
    for pacote in dart_pkgs::dart_packages(&ctx.root, escopo_abs, &ctx.config.general.exclude) {
        let como = dcl_forcado.unwrap_or_else(|| dart_linter::resolver(&pacote));
        if !dart_pkgs::tem_package_config(&pacote) {
            saida.avisos.push(format!(
                "{} sem pub get; resultados do analisador incompletos",
                dart_pkgs::nome_do_pacote(&pacote)
            ));
        }
        match dart_analyze::collect_lento(&ctx.root, &pacote, &ctx.config, dart_bin, refresh) {
            Ok(lento) => {
                saida.lints.extend(lento.dados.report.hits);
                saida.avisos.extend(lento.dados.avisos);
                saida.avisos.extend(lento.aviso_stale);
            }
            Err(e) => saida.avisos.push(format!("{e:#}")),
        }
        match dart_linter::metricas_lento(&ctx.root, &pacote, &ctx.config, dcl_bin, como, refresh) {
            Ok(lento) => {
                saida.funcoes.extend(lento.dados.funcoes);
                saida.avisos.extend(lento.aviso_stale);
            }
            Err(e) => saida.avisos.push(format!("{e:#}")),
        }
        match dart_linter::arquivos_lento(&ctx.root, &pacote, &ctx.config, dcl_bin, como, refresh) {
            Ok(lento) => {
                saida.sem_uso.extend(
                    lento
                        .dados
                        .arquivos
                        .into_iter()
                        .map(|path| shear::DeadItem::UnusedDartFile { path }),
                );
                saida.avisos.extend(lento.aviso_stale);
            }
            Err(e) => saida.avisos.push(format!("{e:#}")),
        }
        match dart_linter::membros_lento(&ctx.root, &pacote, &ctx.config, dcl_bin, como, refresh) {
            Ok(lento) => {
                saida
                    .sem_uso
                    .extend(lento.dados.membros.into_iter().map(|m| {
                        shear::DeadItem::UnusedDartMember {
                            path: m.path,
                            line: m.line,
                            name: m.name,
                            kind: m.kind,
                        }
                    }));
                saida.avisos.extend(lento.aviso_stale);
            }
            Err(e) => saida.avisos.push(format!("{e:#}")),
        }
    }
    saida.funcoes.sort_by(|a, b| {
        b.cyclomatic
            .cmp(&a.cyclomatic)
            .then(b.lines.cmp(&a.lines))
            .then(a.path.cmp(&b.path))
            .then(a.line.cmp(&b.line))
    });
    saida
}

/// Lógica da tool `dead_code` (binários reais).
pub fn tool_dead_code(ctx: &Ctx, p: &DeadCodeParams) -> ToolText {
    tool_dead_code_completo(ctx, p, "cargo", "cargo-shear", "dart", "dart", None)
}

/// Variante com binários injetáveis (testes herméticos: nomes inexistentes
/// simulam ferramentas ausentes; `dcl_bin` separado permite simular só o
/// DCL ausente com o resto real).
#[allow(clippy::too_many_arguments)]
pub fn tool_dead_code_completo(
    ctx: &Ctx,
    p: &DeadCodeParams,
    cargo_bin: &str,
    shear_bin: &str,
    dart_bin: &str,
    dcl_bin: &str,
    dcl_forcado: Option<dart_linter::DclComo>,
) -> ToolText {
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
    let lento = coleta_lenta(
        ctx,
        &abs,
        p.refresh.unwrap_or(false),
        cargo_bin,
        shear_bin,
        dart_bin,
        dcl_bin,
        dcl_forcado,
    );
    let mut sem_uso_rust: Vec<&shear::DeadItem> = Vec::new();
    let mut deslocadas: Vec<&shear::DeadItem> = Vec::new();
    let mut orfaos_rs: Vec<&shear::DeadItem> = Vec::new();
    let mut sem_uso_dart: Vec<&shear::DeadItem> = Vec::new();
    let mut membros_dart: Vec<&shear::DeadItem> = Vec::new();
    for item in &lento.sem_uso {
        match item {
            shear::DeadItem::UnusedDependency { .. } => sem_uso_rust.push(item),
            shear::DeadItem::MisplacedDependency { .. } => deslocadas.push(item),
            shear::DeadItem::OrphanFile { .. } => orfaos_rs.push(item),
            shear::DeadItem::UnusedDartFile { .. } => sem_uso_dart.push(item),
            shear::DeadItem::UnusedDartMember { .. } => membros_dart.push(item),
        }
    }
    let itens_rust: Vec<String> = sem_uso_rust
        .iter()
        .take(top_n)
        .map(|i| match i {
            shear::DeadItem::UnusedDependency { manifest, name } => format!("{manifest}: {name}"),
            _ => unreachable!("partição"),
        })
        .collect();
    let itens_deslocadas: Vec<String> = deslocadas
        .iter()
        .take(top_n)
        .map(|i| match i {
            shear::DeadItem::MisplacedDependency {
                manifest,
                name,
                should_be,
            } => format!("{manifest}: {name} → {should_be}"),
            _ => unreachable!("partição"),
        })
        .collect();
    let itens_orfaos: Vec<String> = orfaos_rs
        .iter()
        .take(top_n)
        .map(|i| match i {
            shear::DeadItem::OrphanFile { path } => path.clone(),
            _ => unreachable!("partição"),
        })
        .collect();
    let itens_dart: Vec<String> = sem_uso_dart
        .iter()
        .take(top_n)
        .map(|i| match i {
            shear::DeadItem::UnusedDartFile { path } => path.clone(),
            _ => unreachable!("partição"),
        })
        .collect();
    let itens_membros: Vec<String> = membros_dart
        .iter()
        .take(top_n)
        .map(|i| match i {
            shear::DeadItem::UnusedDartMember {
                path,
                line,
                name,
                kind,
            } => format!("{path}:{line}: {kind} {name}"),
            _ => unreachable!("partição"),
        })
        .collect();
    let mut texto = ToolText::new(format!(
        "code-health · {nome} @ {git}\nEscopo: {escopo}\nSem uso — {}",
        conta(lento.sem_uso.len())
    ));
    texto.push_section(
        format!(
            "Dependências Rust sem uso ({})",
            fmt_br(sem_uso_rust.len() as u64)
        ),
        itens_rust,
    );
    texto.push_section(
        format!(
            "Dependências Rust no lugar errado ({})",
            fmt_br(deslocadas.len() as u64)
        ),
        itens_deslocadas,
    );
    texto.push_section(
        format!(
            "Arquivos .rs fora da árvore de módulos ({})",
            conta(orfaos_rs.len())
        ),
        itens_orfaos,
    );
    texto.push_section(
        format!(
            "Arquivos Dart sem uso ({})",
            fmt_br(sem_uso_dart.len() as u64)
        ),
        itens_dart,
    );
    texto.push_section(
        format!(
            "Membros Dart sem uso ({})",
            fmt_br(membros_dart.len() as u64)
        ),
        itens_membros,
    );
    for aviso in &lento.avisos {
        texto.push_warning(aviso.clone());
    }
    // O aviso de macros só faz sentido quando há o que ele explica.
    if !sem_uso_rust.is_empty() {
        texto.push_warning(shear::aviso_macros().to_string());
    }
    texto
}

/// Lógica da tool `lint_summary` (binários reais).
pub fn tool_lint_summary(ctx: &Ctx, p: &LintSummaryParams) -> ToolText {
    tool_lint_summary_completo(ctx, p, "cargo", "dart")
}

/// Variante com binários injetáveis (testes herméticos).
pub fn tool_lint_summary_completo(
    ctx: &Ctx,
    p: &LintSummaryParams,
    cargo_bin: &str,
    dart_bin: &str,
) -> ToolText {
    let top_n = ctx.top_n(p.common.top_n);
    let abs = match ctx.root.resolve(p.common.path.as_deref()) {
        Ok(a) => a,
        Err(e) => return ToolText::error(format!("{e:#}")),
    };
    if let Some(filtro) = p.tool.as_deref()
        && filtro != "clippy"
        && filtro != "dart"
    {
        return ToolText::error("tool deve ser \"clippy\" ou \"dart\"");
    }
    let nome = nome_da_raiz(ctx);
    let git = git_resumo(&ctx.root);
    let rel = ctx.root.rel(&abs);
    let escopo = if rel.is_empty() {
        "repositório inteiro".to_string()
    } else {
        rel
    };
    let quer = p.tool.as_deref();
    let refresh = p.refresh.unwrap_or(false);
    let mut lints: Vec<clippy::LintHit> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();
    if quer.is_none_or(|t| t == "clippy") {
        for ws in rust_ws::rust_workspaces(&ctx.root, &abs, &ctx.config.general.exclude) {
            match clippy::collect_lento(&ctx.root, &ws, &ctx.config, cargo_bin, refresh) {
                Ok(lento) => {
                    lints.extend(lento.dados.report.hits);
                    avisos.extend(lento.dados.avisos);
                    avisos.extend(lento.aviso_stale);
                }
                Err(e) => avisos.push(format!("{e:#}")),
            }
        }
    }
    if quer.is_none_or(|t| t == "dart") {
        for pacote in dart_pkgs::dart_packages(&ctx.root, &abs, &ctx.config.general.exclude) {
            if !dart_pkgs::tem_package_config(&pacote) {
                avisos.push(format!(
                    "{} sem pub get; resultados do analisador incompletos",
                    dart_pkgs::nome_do_pacote(&pacote)
                ));
            }
            match dart_analyze::collect_lento(&ctx.root, &pacote, &ctx.config, dart_bin, refresh) {
                Ok(lento) => {
                    lints.extend(lento.dados.report.hits);
                    avisos.extend(lento.dados.avisos);
                    avisos.extend(lento.aviso_stale);
                }
                Err(e) => avisos.push(format!("{e:#}")),
            }
        }
    }
    let (n_clippy, n_dart) = (
        lints.iter().filter(|h| h.tool == "clippy").count(),
        lints.iter().filter(|h| h.tool == "dart").count(),
    );
    let mut por_regra: HashMap<String, usize> = HashMap::new();
    let mut por_arquivo: HashMap<String, usize> = HashMap::new();
    for h in &lints {
        *por_regra.entry(mostra_regra(h)).or_default() += 1;
        *por_arquivo.entry(h.path.clone()).or_default() += 1;
    }
    let mut regras: Vec<(String, usize)> = por_regra.into_iter().collect();
    regras.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let itens_regras: Vec<String> = regras
        .into_iter()
        .take(top_n)
        .map(|(r, n)| format!("{r}  {}", fmt_br(n as u64)))
        .collect();
    let mut arquivos: Vec<(String, usize)> = por_arquivo.into_iter().collect();
    arquivos.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let itens_arquivos: Vec<String> = arquivos
        .into_iter()
        .take(top_n)
        .map(|(p, n)| format!("{p}  {}", fmt_br(n as u64)))
        .collect();
    let mut texto = ToolText::new(format!(
        "code-health · {nome} @ {git}\nEscopo: {escopo}\nLints — {} (clippy {} · dart {})",
        conta_ocorrencias(lints.len()),
        fmt_br(n_clippy as u64),
        fmt_br(n_dart as u64)
    ));
    texto.push_section("Por regra", itens_regras);
    texto.push_section("Arquivos com mais ocorrências", itens_arquivos);
    for aviso in avisos {
        texto.push_warning(aviso);
    }
    texto
}

/// Lógica da tool `snapshot` (binários reais).
pub fn tool_snapshot(ctx: &Ctx, p: &SnapshotParams) -> ToolText {
    tool_snapshot_completo(
        ctx,
        p,
        "scc",
        "jscpd",
        "cargo",
        "cargo-shear",
        "dart",
        "dart",
        "git",
        None,
    )
}

/// Variante com todos os binários injetáveis (testes herméticos, como as
/// outras tools `_completo`).
#[allow(clippy::too_many_arguments)]
pub fn tool_snapshot_completo(
    ctx: &Ctx,
    p: &SnapshotParams,
    scc_bin: &str,
    jscpd_bin: &str,
    cargo_bin: &str,
    shear_bin: &str,
    dart_bin: &str,
    dcl_bin: &str,
    git_bin: &str,
    dcl_forcado: Option<dart_linter::DclComo>,
) -> ToolText {
    let inicio = std::time::Instant::now();
    let raiz = ctx.root.path();
    let refresh = p.refresh.unwrap_or(true);
    // Estado do git ANTES dos coletores: o `cargo` cria `Cargo.lock` ao
    // rodar (byproduct fora do `.code-health/`), e ele não pode contar
    // como sujeira do usuário nem quebrar o `nada mudou`.
    let head = git_head(&ctx.root);
    let branch = git_branch(&ctx.root);
    let sujo = git_sujos(&ctx.root);
    let mut avisos = Vec::new();
    // scc (repo inteiro; o snapshot é sempre da raiz).
    let scc_rel = match scc::collect_with_bin(&ctx.root, raiz, &ctx.config, scc_bin) {
        Ok(mut rel) => {
            rel.files = scc::filtrar_excluidos(rel.files, &ctx.config.general.exclude);
            Some(rel)
        }
        Err(CollectError::Unavailable(motivo)) => {
            avisos.push(motivo);
            None
        }
    };
    // jscpd (política `fast`, igual às outras tools).
    let min_tokens = ctx.config.jscpd.min_tokens as u32;
    let jscpd_rel = match relatorio_jscpd(ctx, raiz, "", min_tokens, jscpd_bin) {
        Ok(rel) => Some(rel),
        Err(jscpd::CollectError::Unavailable(motivo)) => {
            avisos.push(motivo);
            None
        }
    };
    // Lentos (aqui rodam de verdade por padrão: `refresh` true).
    let lento = coleta_lenta(
        ctx,
        raiz,
        refresh,
        cargo_bin,
        shear_bin,
        dart_bin,
        dcl_bin,
        dcl_forcado,
    );
    avisos.extend(lento.avisos.iter().cloned());
    // Churn da janela do config (P09; repo inteiro, como o resto do snapshot).
    let mut churn: HashMap<String, Churn> =
        match relatorio_git(ctx, raiz, "", &ctx.config.hotspots.since, git_bin) {
            Ok(c) => c,
            Err(git::CollectError::Unavailable(motivo)) => {
                avisos.push(motivo);
                HashMap::new()
            }
        };
    churn.retain(|p, _| !exclude::excluido_por(p, &ctx.config.general.exclude));
    let mut loja = match Store::open(&ctx.root) {
        Ok(l) => l,
        Err(e) => return ToolText::error(format!("histórico indisponível: {e:#}")),
    };
    // Sem mudança desde o último (mesmo commit, limpo, sem rótulo novo):
    // não grava.
    if let Ok(Some(ultimo)) = loja.ultimo_snapshot()
        && head.is_some()
        && ultimo.commit_sha == head
        && sujo == 0
        && (p.label.is_none() || p.label == ultimo.label)
    {
        let mut texto = ToolText::new(format!("nada mudou desde o snapshot #{}", ultimo.id));
        for aviso in avisos {
            texto.push_warning(aviso);
        }
        return texto;
    }
    // Unidades tree-sitter (P10): incremental; falha vira aviso e as
    // métricas saem do que já está no banco.
    let mut unidades: Vec<store::UnidadeGravada> = Vec::new();
    match crate::units::refresh_units(&ctx.root, &ctx.config, &mut loja) {
        Ok(_stats) => {}
        Err(e) => avisos.push(format!("unidades indisponíveis: {e:#}")),
    }
    match loja.funcoes() {
        Ok(todas) => unidades = todas,
        Err(e) => avisos.push(format!("unidades indisponíveis: {e:#}")),
    }
    // Embeddings semânticos (P11): com modelo configurado, garante um vetor
    // por hash no cache; nunca baixa modelo sozinho (só avisa).
    if !ctx.config.semantic.enabled {
        // Desligado de propósito: sem aviso.
    } else if ctx.config.semantic.model.is_empty() {
        avisos.push(
            "semântica desligada: escolha o modelo em [semantic] model (ver P12)".to_string(),
        );
    } else {
        match crate::semantic::Ollama::novo(
            &ctx.config.semantic.ollama_url,
            &ctx.config.semantic.model,
        ) {
            Err(e) => avisos.push(format!("embeddings indisponíveis: {e:#}")),
            Ok(ollama) => match ollama.check() {
                Err(e) => avisos.push(format!("embeddings indisponíveis: {e:#}")),
                Ok(crate::semantic::OllamaStatus::ForaDoAr(detalhe)) => avisos.push(format!(
                    "Ollama fora do ar em {} ({detalhe}); semântica pulada",
                    ollama.base()
                )),
                Ok(crate::semantic::OllamaStatus::ModeloAusente(nome)) => avisos.push(format!(
                    "modelo {nome:?} não baixado (rode `ollama pull {nome}`); semântica pulada"
                )),
                Ok(crate::semantic::OllamaStatus::Pronto { .. }) => {
                    match crate::semantic::ensure_vectors(
                        &mut loja,
                        &ollama,
                        &unidades,
                        ctx.config.semantic.batch_size,
                        ctx.config.semantic.skip_tests,
                    ) {
                        Ok(stats) => tracing::info!(
                            "embeddings: {}/{} do cache, {} novos, ~{} tokens",
                            stats.cached,
                            stats.needed,
                            stats.embedded,
                            stats.tokens_est
                        ),
                        Err(e) => avisos.push(format!("embeddings indisponíveis: {e:#}")),
                    }
                }
            },
        }
    }
    let metricas = monta_metricas(
        &ctx.root,
        scc_rel.as_ref(),
        jscpd_rel.as_ref(),
        &lento,
        &churn,
        &unidades,
        ctx.config.limits.new_function_lines,
    );
    let (ts, _) = store::agora();
    let id = match loja.gravar_snapshot(
        &ts,
        head.as_deref(),
        branch.as_deref(),
        p.label.as_deref(),
        sujo > 0,
        &metricas,
    ) {
        Ok(id) => id,
        Err(e) => return ToolText::error(format!("histórico indisponível: {e:#}")),
    };
    let segundos = inicio.elapsed().as_secs_f64().ceil() as u64;
    let estado = if sujo == 0 { "limpo" } else { "sujo" };
    let mut cab = format!(
        "snapshot #{id} gravado · {} ({}, {estado})",
        head.as_deref()
            .map(|h| h.chars().take(7).collect::<String>())
            .unwrap_or_else(|| "sem git".to_string()),
        branch.as_deref().unwrap_or("sem branch"),
    );
    if let Some(rotulo) = p.label.as_deref() {
        cab.push_str(&format!(" · \"{rotulo}\""));
    }
    cab.push_str(&format!(" · {segundos} s"));
    let mut texto = ToolText::new(cab);
    for aviso in avisos {
        texto.push_warning(aviso);
    }
    texto
}

/// Monta as linhas de `metrics` a partir dos relatórios já coletados.
fn monta_metricas(
    root: &Root,
    scc_rel: Option<&SccReport>,
    jscpd_rel: Option<&JscpdReport>,
    lento: &Lento,
    churn: &HashMap<String, Churn>,
    unidades: &[store::UnidadeGravada],
    limite_fn: usize,
) -> Vec<Metrica> {
    let mut metricas = Vec::new();
    if let Some(rel) = scc_rel {
        let mut soma = (0u64, 0u64, 0u64, 0u64, 0u64);
        for f in &rel.files {
            soma.0 += 1;
            soma.1 += f.code;
            soma.2 += f.comment;
            soma.3 += f.blank;
            soma.4 += f.complexity;
        }
        for (key, valor) in [
            ("files", soma.0 as f64),
            ("code", soma.1 as f64),
            ("comment", soma.2 as f64),
            ("blank", soma.3 as f64),
            ("complexity", soma.4 as f64),
        ] {
            metricas.push(Metrica::nova("repo", ".", key, valor));
        }
        // Por linguagem.
        let mut por_lang: HashMap<String, (u64, u64, u64, u64, u64)> = HashMap::new();
        for f in &rel.files {
            let e = por_lang.entry(f.lang.clone()).or_default();
            e.0 += 1;
            e.1 += f.code;
            e.2 += f.comment;
            e.3 += f.blank;
            e.4 += f.complexity;
        }
        for (lang, (files, code, comment, blank, complexity)) in &por_lang {
            for (key, valor) in [
                ("files", *files as f64),
                ("code", *code as f64),
                ("comment", *comment as f64),
                ("blank", *blank as f64),
                ("complexity", *complexity as f64),
            ] {
                metricas.push(Metrica::nova("lang", lang, key, valor));
            }
        }
        // Por pacote/crate e por arquivo (só `code` e `complexity`).
        let pacotes = Packages::build(root);
        let mut por_pkg: HashMap<String, (u64, u64, u64, u64, u64)> = HashMap::new();
        for f in &rel.files {
            let nome = pacotes.get(&f.path).unwrap_or_else(|| ".".to_string());
            let e = por_pkg.entry(nome).or_default();
            e.0 += 1;
            e.1 += f.code;
            e.2 += f.comment;
            e.3 += f.blank;
            e.4 += f.complexity;
        }
        for (pkg, (files, code, comment, blank, complexity)) in &por_pkg {
            for (key, valor) in [
                ("files", *files as f64),
                ("code", *code as f64),
                ("comment", *comment as f64),
                ("blank", *blank as f64),
                ("complexity", *complexity as f64),
            ] {
                metricas.push(Metrica::nova("package", pkg, key, valor));
            }
        }
        for f in &rel.files {
            metricas.push(Metrica::nova("file", &f.path, "code", f.code as f64));
            metricas.push(Metrica::nova(
                "file",
                &f.path,
                "complexity",
                f.complexity as f64,
            ));
        }
    }
    if let Some(rel) = jscpd_rel {
        metricas.push(Metrica::nova("repo", ".", "dup_pct", rel.percentage));
        metricas.push(Metrica::nova(
            "repo",
            ".",
            "dup_pairs",
            rel.clones.len() as f64,
        ));
        metricas.push(Metrica::nova(
            "repo",
            ".",
            "dup_lines",
            rel.duplicated_lines as f64,
        ));
    }
    // Lints: total + as 30 regras mais frequentes (para não inchar).
    let mut por_regra: HashMap<String, usize> = HashMap::new();
    for h in &lento.lints {
        *por_regra.entry(mostra_regra(h)).or_default() += 1;
    }
    metricas.push(Metrica::nova(
        "repo",
        ".",
        "lints",
        lento.lints.len() as f64,
    ));
    let mut regras: Vec<(String, usize)> = por_regra.into_iter().collect();
    regras.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (regra, n) in regras.into_iter().take(30) {
        metricas.push(Metrica::nova(
            "repo",
            ".",
            &format!("lints.{regra}"),
            n as f64,
        ));
    }
    metricas.push(Metrica::nova(
        "repo",
        ".",
        "dead_items",
        lento.sem_uso.len() as f64,
    ));
    // Churn (P09): `churn_commits` por arquivo (só os 50 maiores) e o score
    // do primeiro hotspot no escopo `repo`.
    if !churn.is_empty() {
        let mut por_commits: Vec<(&String, &Churn)> = churn.iter().collect();
        por_commits.sort_by(|a, b| b.1.commits.cmp(&a.1.commits).then(a.0.cmp(b.0)));
        for (path, c) in por_commits.into_iter().take(50) {
            metricas.push(Metrica::nova(
                "file",
                path,
                "churn_commits",
                c.commits as f64,
            ));
        }
    }
    if let Some(rel) = scc_rel
        && !churn.is_empty()
        && let Some(top) = git::hotspots(&rel.files, churn)
            .into_iter()
            .map(|h| h.score)
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    {
        metricas.push(Metrica::nova("repo", ".", "hotspot_top", top));
    }
    // Funções e métodos (P10): `fn_max_lines` e `fns_over_limit` (loc >
    // `limits.new_function_lines`) por `repo` e por `lang`. Conta tudo que
    // está na tabela (inclusive testes e excluídos); o `largest_units`
    // marca `[teste]` para separar no olho.
    let locs_repo: Vec<i64> = unidades.iter().map(|u| u.loc).collect();
    grava_metricas_fns(&mut metricas, &locs_repo, limite_fn, "repo", ".");
    {
        let mut por_lang: HashMap<&str, Vec<i64>> = HashMap::new();
        for u in unidades {
            por_lang.entry(u.lang.as_str()).or_default().push(u.loc);
        }
        let mut langs: Vec<(&str, Vec<i64>)> = por_lang.into_iter().collect();
        langs.sort_by(|a, b| a.0.cmp(b.0));
        for (lang, locs) in &langs {
            let mostra = match *lang {
                "rust" => "Rust",
                "dart" => "Dart",
                outro => outro,
            };
            grava_metricas_fns(&mut metricas, locs, limite_fn, "lang", mostra);
        }
    }
    metricas
}

/// `fn_max_lines` + `fns_over_limit` de uma lista de `loc`s.
fn grava_metricas_fns(
    metricas: &mut Vec<Metrica>,
    locs: &[i64],
    limite_fn: usize,
    scope: &str,
    nome: &str,
) {
    let max = locs.iter().copied().max().unwrap_or(0);
    let acima = locs.iter().filter(|l| **l > limite_fn as i64).count();
    metricas.push(Metrica::nova(scope, nome, "fn_max_lines", max as f64));
    metricas.push(Metrica::nova(scope, nome, "fns_over_limit", acima as f64));
}

/// Lógica da tool `trend` (binários reais não entram aqui; só o banco).
pub fn tool_trend(ctx: &Ctx, p: &TrendParams) -> ToolText {
    let scope = p.scope.as_deref().unwrap_or("repo");
    if !["repo", "lang", "package", "file"].contains(&scope) {
        return ToolText::error("escopo deve ser \"repo\", \"lang\", \"package\" ou \"file\"");
    }
    let nome_escopo = match scope {
        "repo" => ".".to_string(),
        _ => match p.scope_name.as_deref() {
            Some(n) => n.to_string(),
            None => {
                return ToolText::error(format!("informe scope_name para scope=\"{scope}\""));
            }
        },
    };
    let last_n = p.last_n.unwrap_or(10);
    if last_n == 0 {
        return ToolText::error("last_n deve ser ≥ 1");
    }
    let loja = match Store::open(&ctx.root) {
        Ok(l) => l,
        Err(e) => return ToolText::error(format!("histórico indisponível: {e:#}")),
    };
    let pontos = match loja.serie(&p.metric, scope, &nome_escopo, last_n) {
        Ok(pontos) => pontos,
        Err(e) => return ToolText::error(format!("histórico indisponível: {e:#}")),
    };
    if pontos.is_empty() {
        let chaves = loja.chaves(Some(scope)).unwrap_or_default();
        if chaves.iter().any(|c| c == &p.metric) {
            return ToolText::new(format!(
                "sem dados de {} ({scope}{}) nos últimos snapshots",
                p.metric,
                nome_para_titulo(scope, &nome_escopo),
            ));
        }
        let lista = if chaves.is_empty() {
            "nenhuma ainda — rode snapshot".to_string()
        } else {
            chaves.join(", ")
        };
        return ToolText::new(format!(
            "métrica desconhecida: {} ({scope}); chaves: {lista}",
            p.metric,
        ));
    }
    let titulo_escopo = match scope {
        "repo" => "repo".to_string(),
        _ => format!("{scope} {nome_escopo}"),
    };
    let n = pontos.len();
    let cab = if n == 1 {
        format!("{} ({titulo_escopo}) — último 1 snapshot", p.metric)
    } else {
        format!("{} ({titulo_escopo}) — últimos {n} snapshots", p.metric)
    };
    let mut corpo = cab;
    for (i, ponto) in pontos.iter().enumerate() {
        let mut linha = format!(
            "#{}  {} {}   {}",
            ponto.id,
            ponto.ts.chars().take(10).collect::<String>(),
            ponto
                .commit_sha
                .as_deref()
                .map(|h| h.chars().take(7).collect::<String>())
                .unwrap_or_else(|| "sem git".to_string()),
            fmt_valor(ponto.valor),
        );
        if i > 0 {
            let anterior = pontos[i - 1].valor;
            if let Some(pct) = variacao_pct(anterior, ponto.valor) {
                linha.push_str(&format!("   {}", fmt_pct_sinal(pct)));
            }
        }
        if i + 1 == n
            && n > 1
            && let Some(total) = variacao_pct(pontos[0].valor, ponto.valor)
        {
            linha.push_str(&format!("    total: {}", fmt_pct_sinal(total)));
        }
        corpo.push('\n');
        corpo.push_str(&linha);
    }
    ToolText::new(corpo)
}

/// Lógica da tool `hotspots` (binários reais).
pub fn tool_hotspots(ctx: &Ctx, p: &HotspotsParams) -> ToolText {
    tool_hotspots_completo(ctx, p, "scc", "git")
}

/// Variante com binários injetáveis (testes herméticos).
pub fn tool_hotspots_completo(
    ctx: &Ctx,
    p: &HotspotsParams,
    scc_bin: &str,
    git_bin: &str,
) -> ToolText {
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
        rel.clone()
    };
    let cabecalho_base = format!("code-health · {nome} @ {git}\nEscopo: {escopo}");
    let since_txt = p
        .since
        .as_deref()
        .unwrap_or(ctx.config.hotspots.since.as_str());
    let dias = match git::dias_de_since(since_txt) {
        Ok(d) => d,
        Err(m) => return ToolText::error(m),
    };
    let cab =
        format!("{cabecalho_base}\nHotspots (complexidade × alterações, últimos {dias} dias)");
    let churn = match relatorio_git(ctx, &abs, &rel, since_txt, git_bin) {
        Ok(c) => c,
        Err(git::CollectError::Unavailable(motivo)) => {
            let mut texto = ToolText::new(cab);
            texto.push_warning(motivo);
            return texto;
        }
    };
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
            let pontos = git::hotspots(&relatorio.files, &churn);
            if pontos.is_empty() {
                return ToolText::new(format!("{cab}\nnenhum arquivo com 2+ commits no período"));
            }
            // `hotspots` sai ordenado por (lang, score); cada linguagem
            // recebe `top_n` itens (o `render` corta o resto no teto).
            let mut texto = ToolText::new(cab);
            let mut lang_atual: Option<String> = None;
            let mut itens: Vec<String> = Vec::new();
            let descarrega = |texto: &mut ToolText, lang: String, itens: Vec<String>| {
                let mut cortados = itens;
                cortados.truncate(top_n);
                texto.push_section(lang, cortados);
            };
            for h in pontos {
                if lang_atual.as_deref() != Some(h.lang.as_str()) {
                    if let Some(lang) = lang_atual.take() {
                        descarrega(&mut texto, lang, std::mem::take(&mut itens));
                    }
                    lang_atual = Some(h.lang.clone());
                }
                if itens.len() < top_n {
                    itens.push(format!(
                        "{}  complex. {} · {} commits · +{}/-{} · score {}",
                        h.path,
                        fmt_br(h.complexity),
                        fmt_br(h.commits as u64),
                        fmt_br(h.added),
                        fmt_br(h.deleted),
                        fmt_score(h.score),
                    ));
                }
            }
            if let Some(lang) = lang_atual.take() {
                descarrega(&mut texto, lang, itens);
            }
            texto
        }
        Err(CollectError::Unavailable(motivo)) => {
            let mut texto = ToolText::new(cab);
            texto.push_warning(motivo);
            texto
        }
    }
}

/// Churn com cache (coletor `fast`: roda de novo se não `Fresh`).
///
/// A chave inclui o `since` (e o escopo), como manda o passo.
fn relatorio_git(
    ctx: &Ctx,
    escopo_abs: &std::path::Path,
    escopo_rel: &str,
    since: &str,
    bin: &str,
) -> Result<HashMap<String, Churn>, git::CollectError> {
    let params = serde_json::json!({"since": since, "scope": escopo_rel});
    let chave = cache::chave(escopo_rel, &params);
    if let Some(leitura) = cache::ler::<Vec<Churn>>(&ctx.root, "git", &chave)
        && leitura.frescor.is_fresh()
    {
        return Ok(leitura
            .dados
            .into_iter()
            .map(|c| (c.path.clone(), c))
            .collect());
    }
    let inicio = std::time::Instant::now();
    let head = cache::head_atual(&ctx.root);
    let worktree = cache::worktree_atual(&ctx.root);
    let churn = git::collect_with_bin(&ctx.root, escopo_abs, &ctx.config, since, bin)?;
    if let Err(e) = cache::gravar(
        &ctx.root,
        "git",
        &chave,
        &params,
        &head,
        &worktree,
        inicio.elapsed().as_millis() as u64,
        &churn,
    ) {
        tracing::warn!("cache do git não gravado: {e:#}");
    }
    Ok(churn.into_iter().map(|c| (c.path.clone(), c)).collect())
}

/// Nome do escopo para a mensagem de `sem dados`: `(lang Rust)`.
fn nome_para_titulo(scope: &str, nome: &str) -> String {
    if scope == "repo" {
        String::new()
    } else {
        format!(" {nome}")
    }
}

/// Variação percentual (`None` quando a base é zero).
fn variacao_pct(base: f64, atual: f64) -> Option<f64> {
    if base == 0.0 {
        None
    } else {
        Some((atual - base) / base * 100.0)
    }
}

/// `+0,9%` / `-2,4%` (uma casa, vírgula brasileira).
fn fmt_pct_sinal(pct: f64) -> String {
    format!("{pct:+.1}").replace('.', ",") + "%"
}

/// Valor da série: inteiro com milhar brasileiro, fração com uma casa.
fn fmt_valor(v: f64) -> String {
    if (v - v.round()).abs() < 0.000_5 {
        fmt_br(v.round() as u64)
    } else {
        format!("{v:.1}").replace('.', ",")
    }
}

/// Score de hotspot: `0,93` (duas casas, vírgula brasileira).
fn fmt_score(s: f64) -> String {
    format!("{s:.2}").replace('.', ",")
}

/// Variação do `health_summary`: valores do snapshot anterior + id e idade.
struct Delta {
    snap_id: i64,
    idade: String,
    valores: HashMap<(String, String, String), f64>,
}

/// Acha o snapshot anterior ao estado atual: o mais recente cujo commit é
/// ancestral de HEAD (`git merge-base --is-ancestor`); se nenhum for, o mais
/// recente. Pula o snapshot que representa o próprio estado atual (mesmo
/// commit, limpo no snapshot e limpo agora: a variação seria zero). Devolve
/// `None` quando não há snapshot algum (o chamador mostra a linha de
/// `Sem snapshot anterior` quando `sem_historico` é true).
fn delta_anterior(ctx: &Ctx) -> (Option<Delta>, bool) {
    let loja = match Store::open(&ctx.root) {
        Ok(l) => l,
        Err(e) => {
            tracing::warn!("histórico indisponível: {e:#}");
            return (None, false);
        }
    };
    let lista = match loja.snapshots_recentes(0) {
        Ok(l) => l,
        Err(e) => {
            tracing::warn!("histórico indisponível: {e:#}");
            return (None, false);
        }
    };
    if lista.is_empty() {
        return (None, true);
    }
    let head = git_head(&ctx.root);
    let limpo_agora = git_sujos(&ctx.root) == 0;
    let mut escolhido: Option<&store::Snapshot> = None;
    for s in &lista {
        let estado_atual = head
            .as_deref()
            .is_some_and(|h| s.commit_sha.as_deref() == Some(h))
            && limpo_agora
            && !s.dirty;
        if estado_atual {
            continue;
        }
        let ancestral = match (s.commit_sha.as_deref(), head.as_deref()) {
            (Some(c), Some(h)) => eh_ancestral(&ctx.root, c, h),
            // Sem git de um dos lados: sem como checar, aceita.
            _ => true,
        };
        if ancestral {
            escolhido = Some(s);
            break;
        }
    }
    // Nenhum ancestral (ex.: HEAD antigo com snapshots à frente): o mais
    // recente, como manda o passo.
    let snap = escolhido.or(lista.first()).expect("não vazio");
    let valores = loja.metricas_do_snapshot(snap.id).unwrap_or_default();
    let (_, agora_epoch) = store::agora();
    let idade = store::parse_ts(&snap.ts)
        .map(|t| store::idade_humana_entre(agora_epoch, t))
        .unwrap_or_else(|| "há algum tempo".to_string());
    (
        Some(Delta {
            snap_id: snap.id,
            idade,
            valores,
        }),
        false,
    )
}

/// Sufixo de variação (` (+2,4% desde #11, há 3 dias)`); vazio sem base.
fn sufixo_delta(delta: Option<&Delta>, scope: &str, nome: &str, key: &str, atual: f64) -> String {
    let Some(d) = delta else {
        return String::new();
    };
    let chave = (scope.to_string(), nome.to_string(), key.to_string());
    let Some(&base) = d.valores.get(&chave) else {
        return String::new();
    };
    if (atual - base).abs() < 0.000_5 {
        return String::new();
    }
    match variacao_pct(base, atual) {
        Some(pct) => format!(
            " ({} desde #{}, {})",
            fmt_pct_sinal(pct),
            d.snap_id,
            d.idade
        ),
        None => format!(" (novo desde #{})", d.snap_id),
    }
}

/// `true` se `commit` é ancestral de `head` (igual vale: o próprio HEAD).
fn eh_ancestral(root: &Root, commit: &str, head: &str) -> bool {
    if commit == head {
        return true;
    }
    runner::run_tool(
        "git",
        &["merge-base", "--is-ancestor", commit, head],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .is_ok_and(|o| o.status == Some(0))
}

/// `7 itens`, `1 item`: contagem com singular.
fn conta(n: usize) -> String {
    if n == 1 {
        "1 item".to_string()
    } else {
        format!("{} itens", fmt_br(n as u64))
    }
}

/// `312 ocorrências`, `1 ocorrência`.
fn conta_ocorrencias(n: usize) -> String {
    if n == 1 {
        "1 ocorrência".to_string()
    } else {
        format!("{} ocorrências", fmt_br(n as u64))
    }
}

/// Como a regra aparece no `lint_summary`: `dart:<código>` para o Dart e o
/// próprio código para o clippy (que já começa com `clippy::`); regras do
/// rustc ganham o prefixo `clippy:`.
fn mostra_regra(h: &clippy::LintHit) -> String {
    if h.rule.starts_with("clippy::") {
        h.rule.clone()
    } else {
        format!("{}:{}", h.tool, h.rule)
    }
}

/// Lógica da tool `largest_units` (binário `scc` real).
pub fn tool_largest_units(ctx: &Ctx, p: &LargestUnitsParams) -> ToolText {
    tool_largest_units_with_bin(ctx, p, "scc")
}

/// Variante com binário injetável (mesmo motivo do `health_summary`).
pub fn tool_largest_units_with_bin(ctx: &Ctx, p: &LargestUnitsParams, scc_bin: &str) -> ToolText {
    let kind = p.kind.as_deref().unwrap_or("file");
    if kind == "function" {
        return tool_largest_units_function(ctx, p);
    }
    if kind != "file" {
        return ToolText::error("kind deve ser \"file\" ou \"function\"");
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
        rel.clone()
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
            // Churn da janela do config (P09); sem git, zeros + aviso.
            let mut avisos_churn = Vec::new();
            let churn: HashMap<String, Churn> =
                match relatorio_git(ctx, &abs, &rel, &ctx.config.hotspots.since, "git") {
                    Ok(c) => c,
                    Err(git::CollectError::Unavailable(m)) => {
                        avisos_churn.push(m);
                        HashMap::new()
                    }
                };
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
                .map(|f| {
                    let commits = churn.get(&f.path).map(|c| c.commits as u64).unwrap_or(0);
                    format!(
                        "{}  {}  {}  {}",
                        f.path,
                        fmt_br(f.code),
                        fmt_br(f.complexity),
                        fmt_br(commits),
                    )
                })
                .collect();
            let mut texto = ToolText::new(cabecalho_base);
            texto.push_section("Maiores arquivos (código, complexidade, commits)", itens);
            for aviso in avisos_churn {
                texto.push_warning(aviso);
            }
            texto
        }
        Err(CollectError::Unavailable(motivo)) => {
            let mut texto = ToolText::new(cabecalho_base);
            texto.push_warning(motivo);
            texto
        }
    }
}

/// `largest_units kind=function`: funções e métodos por `loc` desc (P10).
///
/// Antes de listar, chama `refresh_units`. Complexidade: Dart usa o
/// `dart_code_linter` (mesmo arquivo, linha ±2); Rust usa o `value` do
/// clippy `cognitive_complexity` (mesma janela). O que não tem métrica sai
/// sem o `cc`.
fn tool_largest_units_function(ctx: &Ctx, p: &LargestUnitsParams) -> ToolText {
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
        rel.clone()
    };
    let cabecalho_base = format!("code-health · {nome} @ {git}\nEscopo: {escopo}");
    // Extração incremental (P10); falha vira aviso, não erro.
    let mut avisos = Vec::new();
    let mut funcoes: Vec<store::UnidadeGravada> = Vec::new();
    match Store::open(&ctx.root) {
        Ok(mut loja) => {
            match crate::units::refresh_units(&ctx.root, &ctx.config, &mut loja) {
                Ok(_stats) => {}
                Err(e) => avisos.push(format!("unidades indisponíveis: {e:#}")),
            }
            match loja.funcoes() {
                Ok(todas) => funcoes = todas,
                Err(e) => avisos.push(format!("unidades indisponíveis: {e:#}")),
            }
        }
        Err(e) => avisos.push(format!("histórico indisponível: {e:#}")),
    }
    if !escopo_is_raiz(&escopo) {
        let prefixo = format!("{escopo}/");
        funcoes.retain(|f| f.path == escopo || f.path.starts_with(&prefixo));
    }
    if let Some(filtro) = p.lang.as_deref() {
        let quer = filtro.to_lowercase();
        funcoes.retain(|f| f.lang.to_lowercase() == quer);
    }
    // Complexidade (cache `slow` com `refresh = false`: usa o que houver).
    let lento = coleta_lenta(
        ctx,
        &abs,
        false,
        "cargo",
        "cargo-shear",
        "dart",
        "dart",
        None,
    );
    avisos.extend(lento.avisos.iter().cloned());
    let mut cc_dart: HashMap<String, Vec<(u32, u32)>> = HashMap::new();
    for f in &lento.funcoes {
        cc_dart
            .entry(f.path.clone())
            .or_default()
            .push((f.line, f.cyclomatic));
    }
    let mut cc_rust: HashMap<String, Vec<(u32, u32)>> = HashMap::new();
    for h in &lento.lints {
        if h.rule == "clippy::cognitive_complexity"
            && let Some(v) = h.value
        {
            cc_rust.entry(h.path.clone()).or_default().push((h.line, v));
        }
    }
    let cc_de = |path: &str, linha: i64, lang: &str| -> Option<u32> {
        let mapa = if lang == "dart" { &cc_dart } else { &cc_rust };
        mapa.get(path).and_then(|lista| {
            lista
                .iter()
                .filter(|(l, _)| (*l as i64 - linha).abs() <= 2)
                .min_by_key(|(l, _)| (*l as i64 - linha).abs())
                .map(|(_, v)| *v)
        })
    };
    funcoes.sort_by(|a, b| {
        b.loc
            .cmp(&a.loc)
            .then(b.ast_nodes.cmp(&a.ast_nodes))
            .then(a.path.cmp(&b.path))
            .then(a.start_line.cmp(&b.start_line))
    });
    let itens: Vec<String> = funcoes
        .into_iter()
        .take(top_n)
        .map(|f| {
            let nome_fn = f.name.clone().unwrap_or_else(|| "<anon>".to_string());
            let mut item = format!(
                "{}:{}  {}  {}  {}",
                f.path,
                f.start_line,
                nome_fn,
                fmt_br(f.loc as u64),
                fmt_br(f.ast_nodes as u64),
            );
            if let Some(cc) = cc_de(&f.path, f.start_line, &f.lang) {
                item.push_str(&format!("  cc {}", fmt_br(cc as u64)));
            }
            if f.is_test {
                item.push_str("  [teste]");
            }
            item
        })
        .collect();
    let mut texto = ToolText::new(cabecalho_base);
    texto.push_section("Maiores funções e métodos (linhas, nós)", itens);
    for aviso in avisos {
        texto.push_warning(aviso);
    }
    texto
}

/// Monta o texto do `health_summary` a partir do relatório já filtrado.
///
/// Ponto de extensão (P04): as seções vêm de uma lista; os passos P05/P07/P08
/// acrescentam aqui as deles (duplicação, sem uso, variação) sem mexer no
/// resto. Hoje são as duas do `scc` mais a linha de duplicação do P05, as
/// duas linhas lentas e as funções Dart do P07, e a variação desde o
/// snapshot anterior (P08).
#[allow(clippy::too_many_arguments)]
fn monta_health_summary(
    nome: &str,
    git: &str,
    escopo: &str,
    relatorio: &SccReport,
    top_n: usize,
    root: &Root,
    dup: &DupResumo,
    lento: &Lento,
    delta: Option<&Delta>,
    sem_historico: bool,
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
                    "{l} {} arq · {} código{} · complexidade {}",
                    fmt_br(*n as u64),
                    fmt_br(*c),
                    sufixo_delta(delta, "lang", l, "code", *c as f64),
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
            .map(|(nome_pkg, code)| {
                format!(
                    "{nome_pkg} {}{}",
                    fmt_br(*code),
                    sufixo_delta(delta, "package", nome_pkg, "code", *code as f64)
                )
            })
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let mut cabecalho = format!(
        "code-health · {nome} @ {git}\nEscopo: {escopo}\nTotais por linguagem: {totais}\nPor pacote/crate (top_n por código): {pkgs}"
    );
    let mut avisos_extras = Vec::new();
    match dup {
        DupResumo::Linha(linha) => {
            cabecalho.push('\n');
            cabecalho.push_str(linha);
        }
        DupResumo::Aviso(motivo) => avisos_extras.push(motivo.clone()),
    }
    cabecalho.push('\n');
    cabecalho.push_str(&lento.linha_sem_uso());
    cabecalho.push('\n');
    cabecalho.push_str(&lento.linha_lints());
    if sem_historico {
        cabecalho.push_str("\nSem snapshot anterior; rode snapshot para começar o histórico");
    }
    avisos_extras.extend(lento.avisos.iter().cloned());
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
    let mut secoes: Vec<(&str, Vec<String>)> = vec![
        ("Maiores arquivos (código)", itens_maiores),
        (
            "Mais complexos (complexidade scc; não compare entre linguagens)",
            itens_complexos,
        ),
    ];
    // P07: top 5 fixo (não segue `top_n`), só quando há funções.
    if !lento.funcoes.is_empty() {
        let itens_funcoes: Vec<String> = lento
            .funcoes
            .iter()
            .take(5)
            .map(|f| {
                format!(
                    "{}:{}: {} (ciclomática {})",
                    f.path,
                    f.line,
                    f.name,
                    fmt_br(f.cyclomatic as u64)
                )
            })
            .collect();
        secoes.push(("Funções Dart mais complexas", itens_funcoes));
    }
    for (titulo, itens) in secoes {
        texto.push_section(titulo, itens);
    }
    for aviso in avisos_extras {
        texto.push_warning(aviso);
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

/// SHA completo do HEAD (`None` sem git).
fn git_head(root: &Root) -> Option<String> {
    runner::run_tool(
        "git",
        &["rev-parse", "HEAD"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.trim().to_string())
    .filter(|s| !s.is_empty())
}

/// Ramo atual (`None` sem git ou com falha).
fn git_branch(root: &Root) -> Option<String> {
    runner::run_tool(
        "git",
        &["rev-parse", "--abbrev-ref", "HEAD"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.trim().to_string())
    .filter(|s| !s.is_empty())
}

/// Quantos arquivos sujos (`git status --porcelain`).
fn git_sujos(root: &Root) -> usize {
    runner::run_tool(
        "git",
        &["status", "--porcelain"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.lines().filter(|l| !l.trim().is_empty()).count())
    .unwrap_or(0)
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
    fn largest_units_function_lista_vazia_sem_erro() {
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
        assert!(!texto.is_error());
        let corpo = texto.render(LARGEST_UNITS_BUDGET_TOKENS);
        assert!(corpo.contains("Maiores funções e métodos"), "{corpo}");
    }

    #[test]
    fn largest_units_kind_invalido_e_erro() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_largest_units(
            &ctx,
            &LargestUnitsParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
                kind: Some("class".to_string()),
                lang: None,
            },
        );
        assert!(texto.is_error());
        assert!(
            texto
                .render(LARGEST_UNITS_BUDGET_TOKENS)
                .contains("kind deve ser"),
        );
    }

    #[test]
    fn sem_jscpd_vira_aviso_sem_erro() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_duplicates_literal_with_bin(
            &ctx,
            &DuplicatesLiteralParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
                min_tokens: None,
                lang: None,
            },
            "code-health-programa-que-nao-existe-xyz",
        );
        assert!(!texto.is_error());
        let corpo = texto.render(DUPLICATES_LITERAL_BUDGET_TOKENS);
        assert!(corpo.contains("jscpd não disponível"), "{corpo}");
        assert!(corpo.contains("aviso:"), "{corpo}");
    }

    #[test]
    fn health_summary_sem_nenhuma_ferramenta_tem_dois_avisos() {
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_health_summary_with_bins(
            &ctx,
            &HealthSummaryParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
            },
            "code-health-programa-que-nao-existe-xyz",
            "code-health-programa-que-nao-existe-xyz",
        );
        assert!(!texto.is_error());
        let corpo = texto.render(HEALTH_SUMMARY_BUDGET_TOKENS);
        assert!(corpo.contains("scc não disponível"), "{corpo}");
        assert!(corpo.contains("jscpd não disponível"), "{corpo}");
        assert!(
            corpo.contains("Totais por linguagem: indisponível"),
            "{corpo}"
        );
    }

    #[test]
    fn porcentagem_brasileira() {
        assert_eq!(fmt_pct_br(3.766), "3,8%");
        assert_eq!(fmt_pct_br(0.4287), "0,4%");
        assert_eq!(fmt_pct_br(0.0), "0,0%");
    }

    /// Critério 6 (parte hermética): sem nenhuma ferramenta (bins falsos, o
    /// equivalente a um `PATH` só com `git`), todas as tools devolvem
    /// avisos em vez de erro.
    #[test]
    fn sem_nenhuma_ferramenta_tudo_vira_aviso() {
        use super::super::params::{DeadCodeParams, LintSummaryParams};
        let (tmp, ctx) = ctx_tmp();
        // Workspaces falsos para os coletores tentarem rodar (e falharem no
        // bin inexistente, o equivalente hermético a um `PATH` sem eles).
        std::fs::create_dir_all(tmp.path().join("rust")).unwrap();
        std::fs::write(
            tmp.path().join("rust/Cargo.toml"),
            "[package]\nname = \"x\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(tmp.path().join("dart")).unwrap();
        std::fs::write(tmp.path().join("dart/pubspec.yaml"), "name: y\n").unwrap();
        let comum = || super::super::params::Common {
            path: None,
            top_n: None,
        };
        let falso = "code-health-programa-que-nao-existe-xyz";

        let texto = tool_health_summary_completo(
            &ctx,
            &HealthSummaryParams { common: comum() },
            falso,
            falso,
            falso,
            falso,
            falso,
            Some(dart_linter::DclComo::Global),
        );
        assert!(!texto.is_error());
        let corpo = texto.render(HEALTH_SUMMARY_BUDGET_TOKENS);
        assert!(corpo.contains("scc não disponível"), "{corpo}");
        assert!(corpo.contains("jscpd não disponível"), "{corpo}");
        assert!(corpo.contains("Sem uso: 0 itens"), "{corpo}");
        assert!(corpo.contains("Lints: 0"), "{corpo}");

        let texto = tool_largest_units_with_bin(
            &ctx,
            &LargestUnitsParams {
                common: comum(),
                kind: None,
                lang: None,
            },
            falso,
        );
        assert!(!texto.is_error());
        assert!(
            texto
                .render(LARGEST_UNITS_BUDGET_TOKENS)
                .contains("scc não disponível")
        );

        let texto = tool_duplicates_literal_with_bin(
            &ctx,
            &DuplicatesLiteralParams {
                common: comum(),
                min_tokens: None,
                lang: None,
            },
            falso,
        );
        assert!(!texto.is_error());

        let texto = tool_dead_code_completo(
            &ctx,
            &DeadCodeParams {
                common: comum(),
                refresh: None,
            },
            falso,
            falso,
            falso,
            falso,
            Some(dart_linter::DclComo::Global),
        );
        assert!(!texto.is_error());
        let corpo = texto.render(DEAD_CODE_BUDGET_TOKENS);
        assert!(corpo.contains("Sem uso — 0 itens"), "{corpo}");
        assert!(corpo.contains("não disponível"), "{corpo}");

        let texto = tool_lint_summary_completo(
            &ctx,
            &LintSummaryParams {
                common: comum(),
                refresh: None,
                tool: None,
            },
            falso,
            falso,
        );
        assert!(!texto.is_error());
        let corpo = texto.render(LINT_SUMMARY_BUDGET_TOKENS);
        assert!(corpo.contains("Lints — 0 ocorrências"), "{corpo}");
        assert!(corpo.contains("não disponível"), "{corpo}");
    }

    #[test]
    fn lint_summary_tool_invalido_e_erro() {
        use super::super::params::LintSummaryParams;
        let (_tmp, ctx) = ctx_tmp();
        let texto = tool_lint_summary(
            &ctx,
            &LintSummaryParams {
                common: super::super::params::Common {
                    path: None,
                    top_n: None,
                },
                refresh: None,
                tool: Some("rustc".to_string()),
            },
        );
        assert!(texto.is_error());
        assert!(
            texto
                .render(LINT_SUMMARY_BUDGET_TOKENS)
                .contains("tool deve ser"),
            "sem mensagem de tool inválida"
        );
    }
}
