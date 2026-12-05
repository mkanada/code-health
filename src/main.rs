use std::io::IsTerminal;
use std::path::PathBuf;

use clap::Parser;
use code_health::{
    cli::{Cli, Command},
    config::Config,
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
        Command::Report { .. } => ainda_nao("P04"),
        Command::Check { .. } => ainda_nao("P14"),
        Command::Snapshot { .. } => ainda_nao("P08"),
        Command::Calibrate { .. } => ainda_nao("P12"),
    };
    std::process::exit(codigo);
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
