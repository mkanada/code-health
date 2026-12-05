use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use super::params::{DuplicatesLiteralParams, HealthSummaryParams, LargestUnitsParams, PingParams};
use crate::{
    collectors::{
        cache,
        jscpd::{self, JscpdReport},
        scc::{self, CollectError, Packages, SccReport},
    },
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
/// Teto de tokens da tool `duplicates_literal` (tabela da especificação).
pub const DUPLICATES_LITERAL_BUDGET_TOKENS: usize = 1500;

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
    // A parte de duplicação não depende do `scc`: calcula antes.
    let dup = resumo_duplicacao(ctx, &abs, &rel, jscpd_bin);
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
            monta_health_summary(&nome, &git, &escopo, &relatorio, top_n, &ctx.root, &dup)
        }
        Err(CollectError::Unavailable(motivo)) => {
            let mut cab = format!("{cabecalho_base}\nTotais por linguagem: indisponível");
            if let DupResumo::Linha(linha) = &dup {
                cab.push('\n');
                cab.push_str(linha);
            }
            let mut texto = ToolText::new(cab);
            texto.push_warning(motivo);
            if let DupResumo::Aviso(m) = &dup {
                texto.push_warning(m.clone());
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
/// resto. Hoje são as duas do `scc` mais a linha de duplicação do P05.
fn monta_health_summary(
    nome: &str,
    git: &str,
    escopo: &str,
    relatorio: &SccReport,
    top_n: usize,
    root: &Root,
    dup: &DupResumo,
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
}
