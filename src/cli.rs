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
        /// Qual tool rodar.
        #[command(subcommand)]
        tool: ReportTool,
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
        #[command(subcommand)]
        cmd: CalibrateCmd,
    },
}

/// Subcomandos de `calibrate` (P12): gera a amostra ou pontua os rótulos.
#[derive(Subcommand, Debug)]
pub enum CalibrateCmd {
    /// Sorteia pares estratificados por similaridade para rotular.
    Sample {
        /// Modelo do Ollama (ex.: `unclemusclez/jina-embeddings-v2-base-code`).
        #[arg(long)]
        model: String,
        /// Linguagem: `dart` ou `rust` (padrão: todas).
        #[arg(long)]
        lang: Option<String>,
        /// Quantos pares sortear (padrão: 40).
        #[arg(long, default_value_t = 40)]
        pairs: usize,
        /// Arquivo de saída (padrão: `docs/calibracao/<modelo>-<lang>.md`).
        #[arg(long)]
        out: Option<String>,
    },
    /// Pontua o arquivo rotulado e sugere o limiar.
    Score {
        /// Arquivo Markdown gerado pelo `sample`, já rotulado.
        #[arg(long)]
        labels: String,
    },
}

/// Uma tool por subcomando, com os mesmos nomes de parâmetros do MCP.
#[derive(Subcommand, Debug)]
pub enum ReportTool {
    /// Totais por linguagem e pacote, maiores arquivos e mais complexos.
    #[command(name = "health_summary")]
    HealthSummary {
        /// Caminho relativo à raiz (padrão: a raiz).
        #[arg(long)]
        path: Option<String>,
        /// Quantos itens por lista (padrão: config general.top_n).
        #[arg(long, value_name = "N")]
        top_n: Option<usize>,
        /// Imprime o `SccReport` filtrado em JSON em vez do texto.
        #[arg(long)]
        json: bool,
    },
    /// Arquivos com mais código e complexidade.
    #[command(name = "largest_units")]
    LargestUnits {
        /// Caminho relativo à raiz (padrão: a raiz).
        #[arg(long)]
        path: Option<String>,
        /// Quantos itens por lista (padrão: config general.top_n).
        #[arg(long, value_name = "N")]
        top_n: Option<usize>,
        /// O que ranquear: `file` (P04) ou `function` (P10).
        #[arg(long, value_name = "KIND")]
        kind: Option<String>,
        /// Filtra por linguagem do scc (ex.: `dart`).
        #[arg(long)]
        lang: Option<String>,
        /// Imprime o `SccReport` filtrado em JSON em vez do texto.
        #[arg(long)]
        json: bool,
    },
    /// Pares de trechos duplicados (jscpd).
    #[command(name = "duplicates_literal")]
    DuplicatesLiteral {
        /// Caminho relativo à raiz (padrão: a raiz).
        #[arg(long)]
        path: Option<String>,
        /// Quantos pares listar (padrão: config general.top_n).
        #[arg(long, value_name = "N")]
        top_n: Option<usize>,
        /// Mínimo de tokens (padrão: config jscpd.min_tokens).
        #[arg(long, value_name = "N")]
        min_tokens: Option<u32>,
        /// Filtra pares pelo formato do jscpd (ex.: `dart`, `rust`).
        #[arg(long)]
        lang: Option<String>,
        /// Imprime o `JscpdReport` filtrado em JSON em vez do texto.
        #[arg(long)]
        json: bool,
    },
    /// Lints de Rust pelo clippy (depuração; não é tool MCP).
    #[command(name = "clippy")]
    Clippy {
        /// Caminho relativo à raiz (padrão: a raiz).
        #[arg(long)]
        path: Option<String>,
        /// Imprime o `ClippyReport` em JSON em vez do texto.
        #[arg(long)]
        json: bool,
    },
    /// Parse com tree-sitter por linguagem (depuração do P10).
    #[command(name = "parse-stats")]
    ParseStats {
        /// Linguagem: `dart` (padrão) ou `rust`.
        #[arg(long)]
        lang: Option<String>,
        /// Gramática Dart: só `dart` (a `orchard` saiu no P10).
        #[arg(long)]
        grammar: Option<String>,
    },
    /// Dependências e arquivos sem uso pelo cargo-shear (depuração).
    #[command(name = "shear")]
    Shear {
        /// Caminho relativo à raiz (padrão: a raiz).
        #[arg(long)]
        path: Option<String>,
        /// Imprime o `ShearReport` em JSON em vez do texto.
        #[arg(long)]
        json: bool,
    },
    /// Vetores semânticos: quantas unidades, quantas com vetor por modelo.
    #[command(name = "embed-stats")]
    EmbedStats,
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
        let mut report = Cli::command();
        let ajuda_report = report
            .find_subcommand_mut("report")
            .expect("sem report")
            .render_help()
            .to_string();
        for nome in [
            "health_summary",
            "largest_units",
            "duplicates_literal",
            "clippy",
            "shear",
            "parse-stats",
            "embed-stats",
        ] {
            assert!(
                ajuda_report.contains(nome),
                "report sem {nome}:\n{ajuda_report}"
            );
        }
        let mut cal = Cli::command();
        let ajuda_cal = cal
            .find_subcommand_mut("calibrate")
            .expect("sem calibrate")
            .render_help()
            .to_string();
        for nome in ["sample", "score"] {
            assert!(
                ajuda_cal.contains(nome),
                "calibrate sem {nome}:\n{ajuda_cal}"
            );
        }
    }
}
