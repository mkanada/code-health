use std::io::IsTerminal;
use std::path::PathBuf;

use clap::Parser;
use code_health::{
    cli::{CalibrateCmd, Cli, Command, ReportTool},
    collectors::{clippy, jscpd, rust_ws, scc, shear},
    config::Config,
    mcp::params::{
        Common, DuplicatesLiteralParams, HealthSummaryParams, LargestUnitsParams, SnapshotParams,
    },
    root::Root,
};
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    configura_log(cli.verbose);

    let inicio: PathBuf = cli.root.clone().unwrap_or_else(|| PathBuf::from("."));
    let (raiz, aviso_raiz) = Root::discover(&inicio);
    if let Some(aviso) = aviso_raiz {
        tracing::warn!("{aviso}");
    }
    let (config, avisos) = Config::load(raiz.path());
    for aviso in avisos {
        tracing::warn!("{aviso}");
    }

    let codigo = match &cli.command {
        Command::Serve => match code_health::mcp::serve(raiz, config).await {
            Ok(()) => 0,
            Err(e) => {
                tracing::error!("serve falhou: {e:#}");
                1
            }
        },
        Command::Report { tool } => cmd_report(&raiz, &config, tool),
        Command::Check { .. } => ainda_nao("P14"),
        Command::Snapshot { label } => cmd_snapshot(&raiz, &config, label),
        Command::Calibrate { cmd } => cmd_calibrate(&raiz, &config, cmd),
    };
    std::process::exit(codigo);
}

fn cmd_report(raiz: &Root, config: &Config, tool: &ReportTool) -> i32 {
    match tool {
        ReportTool::HealthSummary { path, top_n, json } => {
            let params = HealthSummaryParams {
                common: Common {
                    path: path.clone(),
                    top_n: *top_n,
                },
            };
            if *json {
                return report_json_scc(raiz, config, path.as_deref(), None);
            }
            let ctx = code_health::mcp::Ctx {
                root: raiz.clone(),
                config: config.clone(),
            };
            let texto = code_health::mcp::tool_health_summary(&ctx, &params);
            sai_texto(
                &texto.render(code_health::mcp::HEALTH_SUMMARY_BUDGET_TOKENS),
                texto.is_error(),
            )
        }
        ReportTool::LargestUnits {
            path,
            top_n,
            kind,
            lang,
            json,
        } => {
            let params = LargestUnitsParams {
                common: Common {
                    path: path.clone(),
                    top_n: *top_n,
                },
                kind: kind.clone(),
                lang: lang.clone(),
            };
            if *json {
                return report_json_units(
                    raiz,
                    config,
                    path.as_deref(),
                    kind.as_deref(),
                    lang.as_deref(),
                );
            }
            let ctx = code_health::mcp::Ctx {
                root: raiz.clone(),
                config: config.clone(),
            };
            let texto = code_health::mcp::tool_largest_units(&ctx, &params);
            sai_texto(
                &texto.render(code_health::mcp::LARGEST_UNITS_BUDGET_TOKENS),
                texto.is_error(),
            )
        }
        ReportTool::DuplicatesLiteral {
            path,
            top_n,
            min_tokens,
            lang,
            json,
        } => {
            let params = DuplicatesLiteralParams {
                common: Common {
                    path: path.clone(),
                    top_n: *top_n,
                },
                min_tokens: *min_tokens,
                lang: lang.clone(),
            };
            if *json {
                return report_json_jscpd(
                    raiz,
                    config,
                    path.as_deref(),
                    *min_tokens,
                    lang.as_deref(),
                );
            }
            let ctx = code_health::mcp::Ctx {
                root: raiz.clone(),
                config: config.clone(),
            };
            let texto = code_health::mcp::tool_duplicates_literal(&ctx, &params);
            sai_texto(
                &texto.render(code_health::mcp::DUPLICATES_LITERAL_BUDGET_TOKENS),
                texto.is_error(),
            )
        }
        ReportTool::Clippy { path, json } => {
            cmd_report_clippy(raiz, config, path.as_deref(), *json)
        }
        ReportTool::Shear { path, json } => cmd_report_shear(raiz, config, path.as_deref(), *json),
        ReportTool::ParseStats { lang, grammar } => {
            cmd_report_parse_stats(raiz, config, lang.as_deref(), grammar.as_deref())
        }
        ReportTool::EmbedStats => cmd_report_embed_stats(raiz, config),
    }
}

/// Imprime o `SccReport` filtrado (escopo + `general.exclude` + `lang`) em JSON.
fn report_json_scc(raiz: &Root, config: &Config, path: Option<&str>, lang: Option<&str>) -> i32 {
    let abs = match raiz.resolve(path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    let mut relatorio = match scc::collect(raiz, &abs, config) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    relatorio.files = scc::filtrar_excluidos(relatorio.files, &config.general.exclude);
    let rel = raiz.rel(&abs);
    if !rel.is_empty() {
        let prefixo = format!("{rel}/");
        relatorio
            .files
            .retain(|f| f.path == rel || f.path.starts_with(&prefixo));
    }
    if let Some(filtro) = lang {
        let quer = filtro.to_lowercase();
        relatorio.files.retain(|f| f.lang.to_lowercase() == quer);
    }
    match serde_json::to_string_pretty(&relatorio) {
        Ok(json) => {
            println!("{json}");
            0
        }
        Err(e) => {
            eprintln!("não foi possível serializar o relatório: {e:#}");
            1
        }
    }
}

/// Imprime as unidades função/método em JSON (P10) ou o `SccReport`.
fn report_json_units(
    raiz: &Root,
    config: &Config,
    path: Option<&str>,
    kind: Option<&str>,
    lang: Option<&str>,
) -> i32 {
    let kind = kind.unwrap_or("file");
    if kind == "file" {
        return report_json_scc(raiz, config, path, lang);
    }
    if kind != "function" {
        eprintln!("kind deve ser \"file\" ou \"function\"");
        return 1;
    }
    let mut loja = match code_health::store::Store::open(raiz) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    };
    if let Err(e) = code_health::units::refresh_units(raiz, config, &mut loja) {
        eprintln!("aviso: unidades indisponíveis: {e:#}");
    }
    let mut funcoes = match loja.funcoes() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    };
    if let Some(scope) = path
        && !scope.is_empty()
    {
        let prefixo = format!("{scope}/");
        funcoes.retain(|f| f.path == scope || f.path.starts_with(&prefixo));
    }
    if let Some(filtro) = lang {
        let quer = filtro.to_lowercase();
        funcoes.retain(|f| f.lang.to_lowercase() == quer);
    }
    funcoes.sort_by(|a, b| {
        b.loc
            .cmp(&a.loc)
            .then(b.ast_nodes.cmp(&a.ast_nodes))
            .then(a.path.cmp(&b.path))
            .then(a.start_line.cmp(&b.start_line))
    });
    match serde_json::to_string_pretty(&funcoes) {
        Ok(json) => {
            println!("{json}");
            0
        }
        Err(e) => {
            eprintln!("não foi possível serializar as unidades: {e:#}");
            1
        }
    }
}

/// `report parse-stats`: taxa de erro de parse por linguagem (P10, tarefa 1).
fn cmd_report_parse_stats(
    raiz: &Root,
    config: &Config,
    lang: Option<&str>,
    grammar: Option<&str>,
) -> i32 {
    let lang_nome = lang.unwrap_or("dart");
    if let Some(g) = grammar
        && g != "dart"
    {
        eprintln!("gramática \"{g}\" removida no P10 (perdeu a comparação; ver docs/notas/P10.md)");
        return 1;
    }
    let lang = match lang_nome {
        "dart" => code_health::units::Lang::Dart,
        "rust" => {
            if grammar.is_some() {
                eprintln!("--grammar só vale para dart");
                return 1;
            }
            code_health::units::Lang::Rust
        }
        outro => {
            eprintln!("lang deve ser \"dart\" ou \"rust\" (veio \"{outro}\")");
            return 1;
        }
    };
    let stats = code_health::units::parse_stats(raiz, config, lang);
    let pct = if stats.arquivos == 0 {
        0.0
    } else {
        100.0 * stats.com_erro as f64 / stats.arquivos as f64
    };
    println!(
        "parse-stats {} (gramática {}) — {} arquivos, {} com erro ({}%), {} nós ERROR/MISSING, {:.1?}",
        lang.as_str(),
        stats.gramatica,
        stats.arquivos,
        stats.com_erro,
        format!("{pct:.2}").replace('.', ","),
        stats.nos_ruins,
        stats.elapsed,
    );
    if stats.erros.is_empty() {
        println!("Arquivos com erro: nenhum");
    } else {
        println!("Arquivos com erro:");
        for (i, (p, n)) in stats.erros.iter().enumerate() {
            if i >= 50 {
                println!("+{} arquivos; refine o escopo", stats.erros.len() - i);
                break;
            }
            println!("{p} ({n} nós)");
        }
    }
    0
}

/// `report embed-stats`: unidades elegíveis, vetores por modelo e tamanho
/// do banco (depuração do P11).
fn cmd_report_embed_stats(raiz: &Root, config: &Config) -> i32 {
    let mut loja = match code_health::store::Store::open(raiz) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    };
    if let Err(e) = code_health::units::refresh_units(raiz, config, &mut loja) {
        eprintln!("aviso: unidades indisponíveis: {e:#}");
    }
    let funcoes = match loja.funcoes() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    };
    let elegiveis = code_health::semantic::elegiveis(&funcoes, config.semantic.skip_tests).len();
    println!(
        "embed-stats {} (modelo {:?})",
        raiz.path().display(),
        config.semantic.model
    );
    println!("funções/métodos: {}; elegíveis: {elegiveis}", funcoes.len());
    match loja.resumo_vetores() {
        Ok(resumo) if resumo.is_empty() => println!("vetores: nenhum"),
        Ok(resumo) => {
            for r in &resumo {
                println!(
                    "vetores: {} × dim {} ({} bytes)",
                    code_health::report::fmt_br(r.vetores as u64),
                    r.dim,
                    code_health::report::fmt_br(r.bytes as u64)
                );
                println!("  modelo: {}", r.model);
            }
        }
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    }
    match loja.tamanho_banco() {
        Ok(n) => println!("banco: {n} bytes"),
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    }
    0
}
fn report_json_jscpd(
    raiz: &Root,
    config: &Config,
    path: Option<&str>,
    min_tokens: Option<u32>,
    lang: Option<&str>,
) -> i32 {
    let abs = match raiz.resolve(path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    let min = min_tokens.unwrap_or(config.jscpd.min_tokens as u32);
    let mut relatorio = match jscpd::collect(raiz, &abs, config, min) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    relatorio = jscpd::filtrar_excluidos(relatorio, &config.general.exclude);
    if let Some(filtro) = lang {
        let quer = filtro.to_lowercase();
        relatorio.clones.retain(|c| c.format.to_lowercase() == quer);
    }
    match serde_json::to_string_pretty(&relatorio) {
        Ok(json) => {
            println!("{json}");
            0
        }
        Err(e) => {
            eprintln!("não foi possível serializar o relatório: {e:#}");
            1
        }
    }
}

/// `report clippy`: lints dos workspaces sob o escopo (depuração, P06).
fn cmd_report_clippy(raiz: &Root, config: &Config, path: Option<&str>, json: bool) -> i32 {
    let abs = match raiz.resolve(path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    let cab = cabecalho(raiz, &abs);
    let bases = rust_ws::rust_workspaces(raiz, &abs, &config.general.exclude);
    let mut hits = Vec::new();
    let mut avisos = Vec::new();
    for ws in &bases {
        match clippy::collect(raiz, ws, config) {
            Ok(saida) => {
                hits.extend(saida.report.hits);
                avisos.extend(saida.avisos);
            }
            Err(e) => {
                eprintln!("{e:#}");
                return 1;
            }
        }
    }
    // Workspaces ordenados + hits ordenados por workspace: a ordem global
    // já sai `(path, line, rule)` sem precisar reordenar.
    if json {
        match serde_json::to_string_pretty(&clippy::ClippyReport { hits }) {
            Ok(texto) => println!("{texto}"),
            Err(e) => {
                eprintln!("não foi possível serializar o relatório: {e:#}");
                return 1;
            }
        }
        for aviso in &avisos {
            eprintln!("{aviso}");
        }
        return 0;
    }
    if bases.is_empty() {
        println!("{cab}\nRust: sem crates Rust sob o escopo");
        return 0;
    }
    let mut linhas = vec![format!(
        "{cab}\nLints do clippy: {} ({} workspace(s))",
        fmt_milhar(hits.len()),
        bases.len()
    )];
    for (i, h) in hits.iter().enumerate() {
        let valor = h.value.map(|v| format!(" (valor {v})")).unwrap_or_default();
        linhas.push(format!(
            "{}. {}:{}: {} [{}]{valor}",
            i + 1,
            h.path,
            h.line,
            h.rule,
            h.level
        ));
    }
    for aviso in &avisos {
        linhas.push(aviso.clone());
    }
    println!("{}", linhas.join("\n"));
    0
}

/// `report shear`: itens mortos dos workspaces sob o escopo (depuração, P06).
fn cmd_report_shear(raiz: &Root, config: &Config, path: Option<&str>, json: bool) -> i32 {
    let abs = match raiz.resolve(path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    let cab = cabecalho(raiz, &abs);
    let bases = rust_ws::rust_workspaces(raiz, &abs, &config.general.exclude);
    let mut itens = Vec::new();
    for ws in &bases {
        match shear::collect(raiz, ws, config) {
            Ok(rel) => itens.extend(rel.items),
            Err(e) => {
                eprintln!("{e:#}");
                return 1;
            }
        }
    }
    if json {
        return match serde_json::to_string_pretty(&shear::ShearReport { items: itens }) {
            Ok(texto) => {
                println!("{texto}");
                0
            }
            Err(e) => {
                eprintln!("não foi possível serializar o relatório: {e:#}");
                1
            }
        };
    }
    if bases.is_empty() {
        println!("{cab}\nRust: sem crates Rust sob o escopo");
        return 0;
    }
    let mut linhas = vec![format!(
        "{cab}\nItens mortos: {} ({} workspace(s))",
        fmt_milhar(itens.len()),
        bases.len()
    )];
    for (i, item) in itens.iter().enumerate() {
        let descricao = match item {
            shear::DeadItem::UnusedDependency { manifest, name } => {
                format!("dependência sem uso `{name}` ({manifest})")
            }
            shear::DeadItem::MisplacedDependency {
                manifest,
                name,
                should_be,
            } => format!("dependência deslocada `{name}` ({manifest} → {should_be})"),
            shear::DeadItem::OrphanFile { path } => format!("arquivo órfão: {path}"),
            shear::DeadItem::UnusedDartFile { path } => format!("arquivo Dart sem uso: {path}"),
            shear::DeadItem::UnusedDartMember {
                path,
                line,
                name,
                kind,
            } => {
                format!("{kind} sem uso `{name}` ({path}:{line})")
            }
        };
        linhas.push(format!("{}. {descricao}", i + 1));
    }
    if itens
        .iter()
        .any(|i| matches!(i, shear::DeadItem::UnusedDependency { .. }))
    {
        linhas.push(shear::aviso_macros().to_string());
    }
    println!("{}", linhas.join("\n"));
    0
}

/// `code-health · <nome> @ <git>\nEscopo: <rel ou "repositório inteiro">`.
fn cabecalho(raiz: &Root, abs: &std::path::Path) -> String {
    let nome = raiz
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| raiz.path().display().to_string());
    let rel = raiz.rel(abs);
    let escopo = if rel.is_empty() {
        "repositório inteiro".to_string()
    } else {
        rel
    };
    format!(
        "code-health · {nome} @ {}\nEscopo: {escopo}",
        git_resumo(raiz)
    )
}

/// `abc1234 (limpo)` / `abc1234 (sujo: N arquivos)` / `sem git`.
fn git_resumo(raiz: &Root) -> String {
    let curto = code_health::runner::run_tool(
        "git",
        &["rev-parse", "--short", "HEAD"],
        raiz.path(),
        std::time::Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.trim().to_string())
    .filter(|s| !s.is_empty());
    let Some(commit) = curto else {
        return "sem git".to_string();
    };
    let sujos = code_health::runner::run_tool(
        "git",
        &["status", "--porcelain"],
        raiz.path(),
        std::time::Duration::from_secs(10),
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

/// `918` → `918`; milhares com ponto (só para o texto, como no P04).
fn fmt_milhar(n: usize) -> String {
    let s = n.to_string();
    let mut saida = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida.chars().rev().collect()
}

/// `snapshot`: grava as métricas atuais no SQLite (P08).
fn cmd_snapshot(raiz: &Root, config: &Config, label: &Option<String>) -> i32 {
    let ctx = code_health::mcp::Ctx {
        root: raiz.clone(),
        config: config.clone(),
    };
    let params = SnapshotParams {
        label: label.clone(),
        refresh: None,
    };
    // O `snapshot` usa o cliente blocking do Ollama, que não pode rodar nem
    // ser descartado dentro do runtime tokio do `main`: vai num thread
    // dedicado (como o MCP já faz com `spawn_blocking`).
    let texto =
        match std::thread::spawn(move || code_health::mcp::tool_snapshot(&ctx, &params)).join() {
            Ok(t) => t,
            Err(_) => {
                eprintln!("snapshot interrompido por pânico");
                return 1;
            }
        };
    sai_texto(
        &texto.render(code_health::mcp::SNAPSHOT_BUDGET_TOKENS),
        texto.is_error(),
    )
}

/// `calibrate sample|score` (P12). O `sample` usa o cliente blocking do
/// Ollama e roda num thread dedicado, como o `snapshot`.
fn cmd_calibrate(raiz: &Root, config: &Config, cmd: &CalibrateCmd) -> i32 {
    match cmd {
        CalibrateCmd::Score { labels } => code_health::semantic::calibrate::cmd_score(labels),
        CalibrateCmd::Sample {
            model,
            lang,
            pairs,
            out,
        } => {
            let ctx_root = raiz.clone();
            let ctx_config = config.clone();
            let model = model.clone();
            let lang = lang.clone();
            let out = out.clone();
            let pares = *pairs;
            match std::thread::spawn(move || {
                code_health::semantic::calibrate::cmd_sample(
                    &ctx_root,
                    &ctx_config,
                    &model,
                    lang.as_deref(),
                    pares,
                    out.as_deref(),
                )
            })
            .join()
            {
                Ok(c) => c,
                Err(_) => {
                    eprintln!("calibração interrompida por pânico");
                    1
                }
            }
        }
    }
}

/// Texto no stdout + saída 0; erro no stderr + saída 1 (stdout vazio).
fn sai_texto(corpo: &str, eh_erro: bool) -> i32 {
    if eh_erro {
        eprintln!("{corpo}");
        1
    } else {
        println!("{corpo}");
        0
    }
}

/// Mensagem de não implementado no stderr, nada no stdout; devolve 1.
fn ainda_nao(passo: &str) -> i32 {
    eprintln!("ainda não implementado ({passo})");
    1
}

fn configura_log(verbose: u8) {
    let padrao = match verbose {
        0 => "warn",
        1 => "info",
        _ => "debug",
    };
    let filtro = std::env::var("CODE_HEALTH_LOG")
        .ok()
        .map(EnvFilter::new)
        .unwrap_or_else(|| {
            let base = format!("code_health={padrao}");
            EnvFilter::new(base)
        });
    let com_cores = std::io::stderr().is_terminal();
    fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filtro)
        .with_ansi(com_cores)
        .init();
}
