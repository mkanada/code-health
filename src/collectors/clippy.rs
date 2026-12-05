//! Lints de Rust pelo clippy (P06).
//!
//! Roda, por workspace (ver [`super::rust_ws`]),
//! `cargo clippy --all-targets --message-format=json --quiet -- -W
//! clippy::cognitive_complexity -W clippy::too_many_lines` (flags anotadas
//! no P01), com `CARGO_TARGET_DIR=<raiz>/.code-health/target` — o `cargo`
//! compila e não pode criar `target/` no repositório nem misturar com o
//! `target/` do usuário. Sem `--fix`; se a compilação falhar por rede,
//! tenta de novo com `--offline` e avisa. Política do cache (P05): `slow`.
//!
//! O stdout vem em JSONL (`reason == "compiler-message"` interessa); cada
//! hit guarda regra, nível, arquivo (relativo à raiz, com `/`), linha e o
//! número da mensagem para `too_many_lines`/`cognitive_complexity`
//! (ex.: "this function has too many lines (119/100)" → `value = 119`).

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    collectors::{cache, exclude},
    config::Config,
    root::Root,
    runner,
};

/// Um lint do clippy (o mesmo struct serve ao `dart analyze` no P07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LintHit {
    /// `"clippy"` (P07 usa `"dart"`).
    pub tool: &'static str,
    /// `clippy::too_many_lines` ou o código do rustc.
    pub rule: String,
    pub level: String,
    /// Relativo à raiz, com `/`.
    pub path: String,
    pub line: u32,
    /// Número da mensagem (`(119/100)` → 119), quando a regra tem um.
    pub value: Option<u32>,
}

/// Só `"clippy"` e `"dart"` viram `&'static str` (o derive não consegue
/// emprestar estático do JSON; qualquer outro valor é erro).
impl<'de> Deserialize<'de> for LintHit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Aux {
            tool: String,
            #[serde(default)]
            rule: String,
            #[serde(default)]
            level: String,
            #[serde(default)]
            path: String,
            #[serde(default)]
            line: u32,
            #[serde(default)]
            value: Option<u32>,
        }
        let a = Aux::deserialize(d)?;
        let tool = match a.tool.as_str() {
            "clippy" => "clippy",
            "dart" => "dart",
            outro => {
                return Err(serde::de::Error::unknown_variant(
                    outro,
                    &["clippy", "dart"],
                ));
            }
        };
        Ok(LintHit {
            tool,
            rule: a.rule,
            level: a.level,
            path: a.path,
            line: a.line,
            value: a.value,
        })
    }
}

/// Relatório enxuto do clippy (o que o `report --json` e o cache guardam).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClippyReport {
    pub hits: Vec<LintHit>,
}

/// Resultado do coletor: relatório mais avisos (`crate não compila`,
/// repetição com `--offline`).
#[derive(Debug, Clone, Default)]
pub struct ClippyOutcome {
    pub report: ClippyReport,
    pub avisos: Vec<String>,
}

/// Falha do coletor clippy: ferramenta ausente, lenta ou com saída estranha.
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// Roda o clippy no workspace `workspace` (já resolvido) com cache `slow`:
/// usa o cache quando `Fresh`, senão roda e grava.
pub fn collect(root: &Root, workspace: &Path, cfg: &Config) -> Result<ClippyOutcome, CollectError> {
    collect_with_bin(root, workspace, cfg, "cargo")
}

/// Variante com binário injetável (testes usam um nome inexistente).
pub fn collect_with_bin(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    cargo_bin: &str,
) -> Result<ClippyOutcome, CollectError> {
    let rel = root.rel(workspace);
    let params = serde_json::json!({"exclude": cfg.general.exclude, "scope": rel});
    let chave = cache::chave(&rel, &params);
    if let Some(leitura) = cache::ler::<ClippyReport>(root, "clippy", &chave)
        && leitura.frescor.is_fresh()
    {
        return Ok(ClippyOutcome {
            report: ClippyReport {
                hits: filtrar_excluidos(leitura.dados.hits, &cfg.general.exclude),
            },
            avisos: Vec::new(),
        });
    }
    correr_e_gravar(root, workspace, cfg, cargo_bin, &params, &chave)
}

/// Política `slow` completa (P07): `refresh = true` roda de novo e regrava;
/// senão, usa o cache mesmo `Stale` (com o aviso de idade).
pub fn collect_lento(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    cargo_bin: &str,
    refresh: bool,
) -> Result<cache::DadoLento<ClippyOutcome>, CollectError> {
    let rel = root.rel(workspace);
    let params = serde_json::json!({"exclude": cfg.general.exclude, "scope": rel});
    let chave = cache::chave(&rel, &params);
    if !refresh && let Some(leitura) = cache::ler::<ClippyReport>(root, "clippy", &chave) {
        let aviso_stale = if leitura.frescor.is_fresh() {
            None
        } else {
            Some(cache::aviso_stale("clippy", leitura.idade))
        };
        return Ok(cache::DadoLento {
            dados: ClippyOutcome {
                report: ClippyReport {
                    hits: filtrar_excluidos(leitura.dados.hits, &cfg.general.exclude),
                },
                avisos: Vec::new(),
            },
            aviso_stale,
        });
    }
    Ok(cache::DadoLento {
        dados: correr_e_gravar(root, workspace, cfg, cargo_bin, &params, &chave)?,
        aviso_stale: None,
    })
}

/// Roda e grava o cache (usado pelo `collect` e pelo `refresh`).
fn correr_e_gravar(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    cargo_bin: &str,
    params: &serde_json::Value,
    chave: &str,
) -> Result<ClippyOutcome, CollectError> {
    let inicio = std::time::Instant::now();
    let head = cache::head_atual(root);
    let worktree = cache::worktree_atual(root);
    let saida = correr_fresco(root, workspace, cfg, cargo_bin)?;
    if let Err(e) = cache::gravar(
        root,
        "clippy",
        chave,
        params,
        &head,
        &worktree,
        inicio.elapsed().as_millis() as u64,
        &saida.report,
    ) {
        tracing::warn!("cache do clippy não gravado: {e:#}");
    }
    Ok(saida)
}

/// Roda de verdade, sem olhar nem gravar o cache.
pub fn correr_fresco(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    cargo_bin: &str,
) -> Result<ClippyOutcome, CollectError> {
    let mut saida = correr(root, workspace, cfg, cargo_bin)?;
    saida.report.hits = filtrar_excluidos(saida.report.hits, &cfg.general.exclude);
    Ok(saida)
}

/// Executa o clippy (com a repetição `--offline` quando a rede falha) e
/// converte o JSONL em `ClippyOutcome`.
fn correr(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    cargo_bin: &str,
) -> Result<ClippyOutcome, CollectError> {
    let alvo = root.data_dir().map_err(|e| {
        CollectError::Unavailable(format!("clippy não disponível (sem .code-health: {e:#})"))
    })?;
    let alvo = alvo.join("target");
    let alvo_str = alvo.display().to_string();
    let base = [
        "clippy",
        "--all-targets",
        "--message-format=json",
        "--quiet",
        "--",
        "-W",
        "clippy::cognitive_complexity",
        "-W",
        "clippy::too_many_lines",
    ];
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let env = [("CARGO_TARGET_DIR", alvo_str.as_str())];
    let saida = match runner::run_tool(cargo_bin, &base, workspace, timeout, &env) {
        Ok(o) if o.status == Some(0) => (o.stdout, Vec::new()),
        Ok(o) if parece_rede(&format!("{}\n{}", o.stdout, o.stderr)) => {
            let mut args = vec!["clippy", "--offline"];
            args.extend_from_slice(&base[1..]);
            let de_novo = runner::run_tool(cargo_bin, &args, workspace, timeout, &env)
                .map_err(|e| erro_execucao(e, cargo_bin))?;
            (
                de_novo.stdout,
                vec!["rede indisponível; repetido com --offline".to_string()],
            )
        }
        Ok(o) => (o.stdout, Vec::new()),
        Err(e) => return Err(erro_execucao(e, cargo_bin)),
    };
    let convertido = parse(&saida.0, workspace, root);
    let mut avisos = saida.1;
    if convertido.teve_erro {
        avisos.push(format!(
            "aviso: o crate {} não compila; lints parciais",
            nome_do_crate(workspace)
        ));
    }
    Ok(ClippyOutcome {
        report: ClippyReport {
            hits: convertido.hits,
        },
        avisos,
    })
}

fn erro_execucao(e: runner::ToolError, cargo_bin: &str) -> CollectError {
    match e {
        runner::ToolError::NotInstalled(_) => CollectError::Unavailable(format!(
            "clippy não disponível (não instalado: {cargo_bin})"
        )),
        runner::ToolError::Timeout(d) => {
            CollectError::Unavailable(format!("clippy não disponível (tempo esgotado após {d:?})"))
        }
        runner::ToolError::Io(e) => {
            CollectError::Unavailable(format!("clippy não disponível (erro de E/S: {e})"))
        }
    }
}

/// A saída sugere falha de rede (para tentar de novo com `--offline`)?
fn parece_rede(saida: &str) -> bool {
    let min = saida.to_lowercase();
    [
        "failed to download",
        "network unreachable",
        "failed to get",
        "could not resolve host",
        "connection timed out",
        "unable to update registry",
    ]
    .iter()
    .any(|p| min.contains(p))
}

/// Nome do crate para o aviso de compilação parcial.
fn nome_do_crate(workspace: &Path) -> String {
    if let Ok(texto) = std::fs::read_to_string(workspace.join("Cargo.toml"))
        && let Ok(valor) = toml::from_str::<toml::Value>(&texto)
        && let Some(nome) = valor
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
    {
        return nome.to_string();
    }
    workspace
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_string()
}

/// O que o `parse` achou no JSONL: hits mais se houve erro de compilação.
pub struct ClippyParse {
    pub hits: Vec<LintHit>,
    pub teve_erro: bool,
}

/// Converte o JSONL do clippy em hits.
///
/// Só interessa `reason == "compiler-message"` com `code` começando por
/// `clippy::` ou nível `warning` do rustc. `level == "error"` sem `clippy::`
/// é erro de compilação (vira aviso, não hit). Caminhos fora da raiz caem
/// fora; a ordem final é `(path, line, rule)` com exatos duplicados
/// removidos (o `--all-targets` repete o mesmo lint por alvo).
pub fn parse(jsonl: &str, workspace: &Path, root: &Root) -> ClippyParse {
    let mut hits = Vec::new();
    let mut teve_erro = false;
    for linha in jsonl.lines() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let msg: ClippyLine = match serde_json::from_str(linha) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("clippy devolveu linha inválida ({e}): {linha:.200}");
                continue;
            }
        };
        if msg.reason != "compiler-message" {
            continue;
        }
        let Some(corpo) = msg.message else { continue };
        let codigo = corpo.code.map(|c| c.code).unwrap_or_default();
        let eh_clippy = codigo.starts_with("clippy::");
        if corpo.level == "error" && !eh_clippy {
            teve_erro = true;
            continue;
        }
        if !eh_clippy && corpo.level != "warning" {
            continue;
        }
        let Some(primario) = corpo.spans.iter().find(|s| s.is_primary) else {
            continue;
        };
        let caminho = Path::new(&primario.file_name);
        let abs = if caminho.is_absolute() {
            caminho.to_path_buf()
        } else {
            workspace.join(caminho)
        };
        if abs != root.path() && !abs.starts_with(root.path()) {
            continue;
        }
        let rel = root.rel(&abs);
        if rel.is_empty() {
            continue;
        }
        let regra = if codigo.is_empty() {
            corpo.level.clone()
        } else {
            codigo.clone()
        };
        let valor = if regra == "clippy::too_many_lines" || regra == "clippy::cognitive_complexity"
        {
            extrai_valor(&corpo.message)
        } else {
            None
        };
        hits.push(LintHit {
            tool: "clippy",
            rule: regra,
            level: corpo.level,
            path: rel,
            line: primario.line_start,
            value: valor,
        });
    }
    hits.sort_by(|a, b| {
        (a.path.clone(), a.line, a.rule.clone()).cmp(&(b.path.clone(), b.line, b.rule.clone()))
    });
    hits.dedup_by(|a, b| {
        a.path == b.path && a.line == b.line && a.rule == b.rule && a.value == b.value
    });
    ClippyParse { hits, teve_erro }
}

/// Tira os hits em `general.exclude` (rede de segurança: o clippy não tem
/// flag de exclusão; o `parse` não filtra sozinho).
pub fn filtrar_excluidos(mut hits: Vec<LintHit>, exclude: &[String]) -> Vec<LintHit> {
    hits.retain(|h| !exclude::excluido_por(&h.path, exclude));
    hits
}

/// `(119/100)` no fim da mensagem → 119.
fn extrai_valor(mensagem: &str) -> Option<u32> {
    let abre = mensagem.rfind('(')?;
    let dentro = mensagem[abre + 1..].split([')', ']']).next()?;
    let (num, _) = dentro.split_once('/')?;
    num.trim().parse().ok()
}

// --- Formato real do `cargo clippy --message-format=json` (amostra P01) ---

#[derive(Debug, Deserialize)]
struct ClippyLine {
    #[serde(default)]
    reason: String,
    #[serde(default)]
    message: Option<ClippyMsg>,
}

#[derive(Debug, Deserialize)]
struct ClippyMsg {
    #[serde(default)]
    code: Option<ClippyCode>,
    #[serde(default)]
    level: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    spans: Vec<ClippySpan>,
}

#[derive(Debug, Deserialize)]
struct ClippyCode {
    #[serde(default)]
    code: String,
}

#[derive(Debug, Deserialize)]
struct ClippySpan {
    #[serde(default)]
    file_name: String,
    #[serde(default)]
    line_start: u32,
    #[serde(default)]
    is_primary: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contagem obtida com
    /// `python3 -c "import json; ... Counter(m.get('reason'))"` sobre a
    /// amostra: 16 `compiler-artifact`, 4 `build-script-executed`, 1
    /// `build-finished` — zero `compiler-message` (o crate `zywny_audio`
    /// estava limpo).
    #[test]
    fn parse_amostra_limpa_da_zero() {
        let texto = std::fs::read_to_string("tests/fixtures/outputs/clippy.jsonl").unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        let conv = parse(&texto, tmp.path(), &root);
        assert!(conv.hits.is_empty(), "era para ser vazio: {:?}", conv.hits);
        assert!(!conv.teve_erro);
    }

    const MINI: &str = concat!(
        r#"{"reason":"compiler-message","package_id":"mini","message":{"code":{"code":"clippy::too_many_lines"},"level":"warning","message":"this function has too many lines (119/100)","spans":[{"file_name":"src/big.rs","line_start":3,"line_end":3,"is_primary":true}]}}"#,
        "\n",
        r#"{"reason":"compiler-message","package_id":"mini","message":{"code":{"code":"clippy::too_many_lines"},"level":"warning","message":"this function has too many lines (119/100)","spans":[{"file_name":"src/big.rs","line_start":3,"line_end":3,"is_primary":true}]}}"#,
        "\n",
        r#"{"reason":"compiler-message","package_id":"mini","message":{"code":{"code":"clippy::cognitive_complexity"},"level":"warning","message":"the function has a cognitive complexity of (33/25)","spans":[{"file_name":"src/big.rs","line_start":3,"line_end":3,"is_primary":true}]}}"#,
        "\n",
        r#"{"reason":"compiler-message","package_id":"mini","message":{"code":{"code":"unused_variables"},"level":"warning","message":"unused variable: `x`","spans":[{"file_name":"src/a.rs","line_start":5,"line_end":5,"is_primary":true}]}}"#,
        "\n",
        r#"{"reason":"compiler-message","package_id":"mini","message":{"code":{"code":"E0308"},"level":"error","message":"mismatched types","spans":[{"file_name":"src/a.rs","line_start":9,"line_end":9,"is_primary":true}]}}"#,
        "\n",
        r#"{"reason":"compiler-message","package_id":"mini","message":{"level":"warning","message":"sem spans","spans":[]}}"#,
        "\n",
        r#"{"reason":"build-finished","success":true}"#,
    );

    #[test]
    fn parse_extracao_valor_erro_e_dedupe() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        let ws = tmp.path().join("rust");
        std::fs::create_dir_all(&ws).unwrap();
        let conv = parse(MINI, &ws, &root);
        assert!(conv.teve_erro, "o E0308 devia marcar erro");
        // 2 linhas iguais de too_many_lines viram 1 (dedupe do --all-targets).
        assert_eq!(conv.hits.len(), 3, "{:?}", conv.hits);
        let grande: Vec<_> = conv
            .hits
            .iter()
            .filter(|h| h.rule == "clippy::too_many_lines")
            .collect();
        assert_eq!(grande.len(), 1);
        assert_eq!(grande[0].path, "rust/src/big.rs");
        assert_eq!(grande[0].line, 3);
        assert_eq!(grande[0].value, Some(119));
        assert_eq!(grande[0].tool, "clippy");
        let cognitiva = conv
            .hits
            .iter()
            .find(|h| h.rule == "clippy::cognitive_complexity")
            .unwrap();
        assert_eq!(cognitiva.value, Some(33));
        // Aviso do rustc entra com o próprio código.
        let enferrujado = conv
            .hits
            .iter()
            .find(|h| h.rule == "unused_variables")
            .unwrap();
        assert_eq!(enferrujado.path, "rust/src/a.rs");
        assert_eq!(enferrujado.value, None);
    }

    #[test]
    fn parece_rede_casa_download_e_nao_o_normal() {
        assert!(parece_rede("error: failed to download itoa v1.0"));
        assert!(parece_rede("Network unreachable ao atualizar o índice"));
        assert!(!parece_rede("warning: unused variable"));
        assert!(!parece_rede(""));
    }

    #[test]
    fn nome_do_crate_vem_do_manifesto() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        assert_eq!(nome_do_crate(tmp.path()), "x");
        let vazio = tempfile::tempdir().unwrap();
        assert_eq!(
            nome_do_crate(vazio.path()),
            vazio.path().file_name().unwrap().to_str().unwrap()
        );
    }
}
