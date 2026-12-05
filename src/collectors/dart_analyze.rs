//! Diagnósticos do `dart analyze` (P07).
//!
//! Roda, por pacote (ver [`super::dart_pkgs`]), `dart analyze --format=json
//! .` com `cwd` no pacote. O `dart analyze` sai com código != 0 quando há
//! problemas: não é erro (o stdout traz o JSON do mesmo jeito; só JSON
//! inválido vira `Unavailable`). Cada diagnóstico vira o `LintHit` do P06
//! (`tool: "dart"`, `rule` = o código, `level` = severidade em minúsculas).
//! Nunca roda `pub get`: sem `.dart_tool/package_config.json` o analisador
//! reclama de imports e a tool avisa. Política do cache (P05): `slow`.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    collectors::{cache, clippy::LintHit, exclude},
    config::Config,
    root::Root,
    runner,
};

/// Relatório enxuto do `dart analyze` (o que o cache guarda).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DartReport {
    pub hits: Vec<LintHit>,
}

/// Resultado do coletor: relatório mais avisos (p. ex. repetição futura).
#[derive(Debug, Clone, Default)]
pub struct DartOutcome {
    pub report: DartReport,
    pub avisos: Vec<String>,
}

/// Falha do coletor: ferramenta ausente, lenta ou com saída estranha.
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// Roda no pacote `pacote` com cache `slow` e `refresh`.
///
/// `refresh = true` roda de novo e regrava; senão, usa o cache mesmo
/// `Stale` (com o aviso de idade em `DadoLento.aviso_stale).
pub fn collect_lento(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
    refresh: bool,
) -> Result<cache::DadoLento<DartOutcome>, CollectError> {
    let rel = root.rel(pacote);
    let params = serde_json::json!({"exclude": cfg.general.exclude, "scope": rel});
    let chave = cache::chave(&rel, &params);
    if !refresh && let Some(leitura) = cache::ler::<DartReport>(root, "dart_analyze", &chave) {
        let aviso_stale = if leitura.frescor.is_fresh() {
            None
        } else {
            Some(cache::aviso_stale("dart_analyze", leitura.idade))
        };
        return Ok(cache::DadoLento {
            dados: DartOutcome {
                report: DartReport {
                    hits: filtrar_excluidos(leitura.dados.hits, &cfg.general.exclude),
                },
                avisos: Vec::new(),
            },
            aviso_stale,
        });
    }
    let inicio = std::time::Instant::now();
    let head = cache::head_atual(root);
    let worktree = cache::worktree_atual(root);
    let mut saida = correr(root, pacote, cfg, dart_bin)?;
    saida.report.hits = filtrar_excluidos(saida.report.hits, &cfg.general.exclude);
    if let Err(e) = cache::gravar(
        root,
        "dart_analyze",
        &chave,
        &params,
        &head,
        &worktree,
        inicio.elapsed().as_millis() as u64,
        &saida.report,
    ) {
        tracing::warn!("cache do dart_analyze não gravado: {e:#}");
    }
    Ok(cache::DadoLento {
        dados: saida,
        aviso_stale: None,
    })
}

/// Roda de verdade, sem olhar o cache.
pub fn correr_fresco(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
) -> Result<DartOutcome, CollectError> {
    correr(root, pacote, cfg, dart_bin)
}

fn correr(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
) -> Result<DartOutcome, CollectError> {
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let saida = runner::run_tool(
        dart_bin,
        &["analyze", "--format=json", "."],
        pacote,
        timeout,
        &[],
    )
    .map_err(|e| match e {
        runner::ToolError::NotInstalled(_) => {
            CollectError::Unavailable(format!("dart não disponível (não instalado: {dart_bin})"))
        }
        runner::ToolError::Timeout(d) => {
            CollectError::Unavailable(format!("dart não disponível (tempo esgotado após {d:?})"))
        }
        runner::ToolError::Io(e) => {
            CollectError::Unavailable(format!("dart não disponível (erro de E/S: {e})"))
        }
    })?;
    // Código != 0 com problemas não é erro (o JSON vem no stdout).
    Ok(DartOutcome {
        report: DartReport {
            hits: parse(&saida.stdout, root)?,
        },
        avisos: Vec::new(),
    })
}

/// Converte o JSON do `dart analyze --format=json` em hits.
///
/// `location.file` vem absoluto (juntado ao `cwd`); cai para relativo à
/// raiz, com `/`, e o que está fora da raiz é descartado. Ordem
/// `(path, line, rule)` com exatos duplicados removidos, como no clippy.
pub fn parse(json: &str, root: &Root) -> Result<Vec<LintHit>, CollectError> {
    let saida: DartJson = serde_json::from_str(json).map_err(|e| {
        let trecho: String = json.chars().take(200).collect();
        tracing::warn!("dart analyze devolveu JSON inválido ({e}): {trecho}");
        CollectError::Unavailable(format!(
            "dart não disponível (saída inesperada do dart analyze: {e})"
        ))
    })?;
    let mut hits = Vec::new();
    for d in &saida.diagnostics {
        let caminho = Path::new(&d.location.file);
        if !caminho.is_absolute() {
            continue;
        }
        if caminho != root.path() && !caminho.starts_with(root.path()) {
            continue;
        }
        let rel = root.rel(caminho);
        if rel.is_empty() {
            continue;
        }
        hits.push(LintHit {
            tool: "dart",
            rule: d.code.clone(),
            level: d.severity.to_lowercase(),
            path: rel,
            line: d.location.range.start.line,
            value: None,
        });
    }
    hits.sort_by(|a, b| {
        (a.path.clone(), a.line, a.rule.clone()).cmp(&(b.path.clone(), b.line, b.rule.clone()))
    });
    hits.dedup_by(|a, b| a.path == b.path && a.line == b.line && a.rule == b.rule);
    Ok(hits)
}

/// Tira os hits em `general.exclude` (rede de segurança, como no P06).
pub fn filtrar_excluidos(mut hits: Vec<LintHit>, exclude: &[String]) -> Vec<LintHit> {
    hits.retain(|h| !exclude::excluido_por(&h.path, exclude));
    hits
}

// --- Formato real do `dart analyze --format=json` (amostra P01 + P07) ---

#[derive(Debug, Deserialize)]
struct DartJson {
    #[serde(default)]
    diagnostics: Vec<DartDiagnostic>,
}

#[derive(Debug, Deserialize)]
struct DartDiagnostic {
    #[serde(default)]
    code: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    location: DartLocation,
}

#[derive(Debug, Deserialize, Default)]
struct DartLocation {
    #[serde(default)]
    file: String,
    #[serde(default)]
    range: DartRange,
}

#[derive(Debug, Deserialize, Default)]
struct DartRange {
    #[serde(default)]
    start: DartPos,
}

#[derive(Debug, Deserialize, Default)]
struct DartPos {
    #[serde(default)]
    line: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Amostra limpa do P01: `{"version":1,"diagnostics":[]}`.
    #[test]
    fn parse_amostra_limpa_da_zero() {
        let texto = std::fs::read_to_string("tests/fixtures/outputs/dart-analyze.json").unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        let hits = parse(&texto, &root).unwrap();
        assert!(hits.is_empty());
    }

    /// Dois diagnósticos reais (colhidos à mão com um `import` sem uso e
    /// uma variável sem uso no mini): `file` absoluto, severidade em
    /// maiúsculas, `range.start.line`.
    #[test]
    fn parse_diagnosticos_reais() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        let base = tmp.path().display().to_string().replace('\\', "/");
        let texto = serde_json::json!({
            "version": 1,
            "diagnostics": [
                {"code": "unused_import", "severity": "WARNING",
                 "location": {"file": format!("{base}/dart/lib/main.dart"),
                              "range": {"start": {"line": 1}}}},
                {"code": "unused_local_variable", "severity": "WARNING",
                 "location": {"file": format!("{base}/dart/lib/main.dart"),
                              "range": {"start": {"line": 5}}}},
                {"code": "fora", "severity": "ERROR",
                 "location": {"file": "/outro/lugar/x.dart",
                              "range": {"start": {"line": 9}}}},
            ],
        })
        .to_string();
        let hits = parse(&texto, &root).unwrap();
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0].tool, "dart");
        assert_eq!(hits[0].rule, "unused_import");
        assert_eq!(hits[0].level, "warning");
        assert_eq!(hits[0].path, "dart/lib/main.dart");
        assert_eq!(hits[0].line, 1);
        assert_eq!(hits[0].value, None);
    }
}
