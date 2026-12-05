use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand};

/// Saúde de código Rust e Dart/Flutter: métricas locais via MCP e CLI.
#[derive(Parser, Debug)]
#[command(name = "code-health", version)]
pub struct Cli {
    /// Raiz do repositório (padrão: diretório atual, subindo até achar `.git`).
    #[arg(long, global = true)]
    pub root: Option<PathBuf>,

    /// Verbosidade: `-v` = info, `-vv` = debug (padrão: warn).
    #[arg(short, long, action = ArgAction::Count, global = true)]
    pub verbose: u8,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Servidor MCP por stdio (P03).
    Serve,
    /// Roda uma tool e imprime o texto (P04+).
    Report {
        /// Nome da tool (ex.: `health_summary`).
        tool: String,
        /// Saída em JSON em vez de texto.
        #[arg(long)]
        json: bool,
        /// Argumentos extras da tool (`--top-n 5` etc.).
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Alertas; sai 0, 2 ou 1 (P14).
    Check {
        /// Ref base (ex.: `main`).
        #[arg(long)]
        base: Option<String>,
        /// Modo hook: imprime alertas no stderr.
        #[arg(long)]
        hook: bool,
    },
    /// Grava as métricas atuais no SQLite (P08).
    Snapshot {
        /// Rótulo do snapshot.
        #[arg(long)]
        label: Option<String>,
    },
    /// Calibração semântica (P12).
    Calibrate {
        /// Argumentos da calibração (detalhes no P12).
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajuda_lista_subcomandos() {
        use clap::CommandFactory;
        let mut cmd = Cli::command();
        let ajuda = cmd.render_help().to_string();
        for nome in ["serve", "report", "check", "snapshot", "calibrate"] {
            assert!(ajuda.contains(nome), "ajuda sem {nome}:\n{ajuda}");
        }
    }
}
