use std::io::IsTerminal;
use std::path::PathBuf;

use clap::Parser;
use code_health::{
    cli::{Cli, Command, ReportTool},
    collectors::{jscpd, scc},
    config::Config,
    mcp::params::{Common, DuplicatesLiteralParams, HealthSummaryParams, LargestUnitsParams},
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
        Command::Snapshot { .. } => ainda_nao("P08"),
        Command::Calibrate { .. } => ainda_nao("P12"),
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
                // `kind=function` ainda não existe (P10), nem em JSON.
                if kind.as_deref().is_some_and(|k| k != "file") {
                    eprintln!("ainda não disponível: extração de funções chega no P10");
                    return 1;
                }
                return report_json_scc(raiz, config, path.as_deref(), lang.as_deref());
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

/// Imprime o `JscpdReport` filtrado (escopo + `general.exclude` + `lang`) em JSON.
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
