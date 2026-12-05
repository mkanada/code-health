//! Duplicação literal pelo `jscpd` v5 (P05).
//!
//! Roda `jscpd <escopo> --min-tokens N --reporters json -o <tmp> --silent`
//! (flags reais anotadas no P01), com o relatório JSON num `TempDir` — nunca
//! dentro do repositório analisado. O `parse` é puro e testado contra a
//! amostra `tests/fixtures/outputs/jscpd.json`.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{collectors::exclude, config::Config, root::Root, runner};

/// Um lado do par: arquivo (relativo à raiz, com `/`) e faixa de linhas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fragment {
    pub path: String,
    pub start: u32,
    pub end: u32,
}

/// Um par de trechos duplicados (`tokens` desc na ordenação do relatório).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clone {
    pub a: Fragment,
    pub b: Fragment,
    pub tokens: u32,
    pub lines: u32,
    pub format: String,
}

/// Relatório enxuto do `jscpd` (o que as tools e o cache guardam).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct JscpdReport {
    pub clones: Vec<Clone>,
    pub total_lines: u64,
    pub duplicated_lines: u64,
    pub percentage: f64,
}

/// Uma faixa duplicada: `(caminho relativo, início, fim)`.
pub type Faixa = (String, u32, u32);

impl JscpdReport {
    /// Pares `(caminho, faixa)` para o P13 descartar os semânticos já vistos.
    pub fn pares(&self) -> Vec<(Faixa, Faixa)> {
        self.clones
            .iter()
            .map(|c| {
                (
                    (c.a.path.clone(), c.a.start, c.a.end),
                    (c.b.path.clone(), c.b.start, c.b.end),
                )
            })
            .collect()
    }
}

/// Falha do coletor `jscpd`: ferramenta ausente, lenta ou com saída estranha.
///
/// A tool que chama o coletor transforma isso em `aviso: ...`, nunca em erro.
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// Roda o `jscpd` no escopo `path` (já resolvido) com o `min_tokens` dado.
pub fn collect(
    root: &Root,
    path: &Path,
    cfg: &Config,
    min_tokens: u32,
) -> Result<JscpdReport, CollectError> {
    collect_with_bin(root, path, cfg, min_tokens, "jscpd")
}

/// Variante com binário injetável (testes usam um nome inexistente).
pub fn collect_with_bin(
    root: &Root,
    path: &Path,
    cfg: &Config,
    min_tokens: u32,
    bin: &str,
) -> Result<JscpdReport, CollectError> {
    let saida_dir = tempfile::tempdir()
        .map_err(|e| CollectError::Unavailable(format!("jscpd não disponível (sem tmp: {e})")))?;
    let mut args: Vec<String> = vec![
        path.display().to_string(),
        "--min-tokens".to_string(),
        min_tokens.to_string(),
        "--reporters".to_string(),
        "json".to_string(),
        "-o".to_string(),
        saida_dir.path().display().to_string(),
        "--report-name".to_string(),
        "jscpd-report".to_string(),
        "--silent".to_string(),
    ];
    // Exclusões de `general.exclude` no formato que o jscpd entende
    // (`**/build/**`; o `build/` puro não exclui, medido no P05).
    if let Some(ignora) = exclude::ignore_para_jscpd(&cfg.general.exclude) {
        args.push("--ignore".to_string());
        args.push(ignora);
    }
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let saida = match runner::run_tool(bin, &args_ref, path, timeout, &[]) {
        Ok(o) => o,
        Err(runner::ToolError::NotInstalled(_)) => {
            return Err(CollectError::Unavailable(format!(
                "jscpd não disponível (não instalado: {bin})"
            )));
        }
        Err(runner::ToolError::Timeout(d)) => {
            return Err(CollectError::Unavailable(format!(
                "jscpd não disponível (tempo esgotado após {d:?})"
            )));
        }
        Err(runner::ToolError::Io(e)) => {
            return Err(CollectError::Unavailable(format!(
                "jscpd não disponível (erro de E/S: {e})"
            )));
        }
    };
    let relatorio = saida_dir.path().join("jscpd-report.json");
    let json = std::fs::read_to_string(&relatorio).map_err(|e| {
        let detalhe = saida.stderr.trim().chars().take(200).collect::<String>();
        tracing::warn!(
            "jscpd sem relatório ({e}): status {:?}: {detalhe}",
            saida.status
        );
        CollectError::Unavailable(format!(
            "jscpd não disponível (saída inesperada do jscpd: {e})"
        ))
    })?;
    parse(&json, path, root)
}

/// Converte o JSON do `jscpd --reporters json` em `JscpdReport`.
///
/// `scope` é o diretório escaneado (`name` vem relativo a ele); o `path`
/// final é sempre relativo à raiz, com `/`. Ordem: `tokens` desc, caminho de
/// `a`, linha.
pub fn parse(json: &str, scope: &Path, root: &Root) -> Result<JscpdReport, CollectError> {
    let saida: JscpdJson = serde_json::from_str(json).map_err(|e| {
        let trecho: String = json.chars().take(200).collect();
        tracing::warn!("jscpd devolveu JSON inválido ({e}): {trecho}");
        CollectError::Unavailable(format!(
            "jscpd não disponível (saída inesperada do jscpd: {e})"
        ))
    })?;
    let mut clones = Vec::new();
    for d in &saida.duplicates {
        let (Some(a), Some(b)) = (
            fragmento(&d.first_file, scope, root),
            fragmento(&d.second_file, scope, root),
        ) else {
            continue;
        };
        clones.push(Clone {
            a,
            b,
            tokens: d.tokens,
            lines: d.lines,
            format: d.format.clone(),
        });
    }
    clones.sort_by(|x, y| {
        y.tokens
            .cmp(&x.tokens)
            .then(x.a.path.cmp(&y.a.path))
            .then(x.a.start.cmp(&y.a.start))
    });
    // Nota: o `parse` não aplica `general.exclude` sozinho (o `collect` já
    // passa `--ignore`); quem filtra é `filtrar_excluidos`, chamado pelas
    // tools e pela CLI JSON — mesmo desenho do coletor `scc` (P04).
    let total = saida.statistics.map(|e| e.total).unwrap_or_default();
    Ok(JscpdReport {
        clones,
        total_lines: total.lines,
        duplicated_lines: total.duplicated_lines,
        percentage: total.percentage,
    })
}

/// Tira do relatório os pares com algum lado em `general.exclude`.
pub fn filtrar_excluidos(mut rel: JscpdReport, exclude: &[String]) -> JscpdReport {
    rel.clones.retain(|c| {
        !exclude::excluido_por(&c.a.path, exclude) && !exclude::excluido_por(&c.b.path, exclude)
    });
    rel
}

fn fragmento(f: &JscpdFile, scope: &Path, root: &Root) -> Option<Fragment> {
    let loc = Path::new(&f.name);
    let abs = if loc.is_absolute() {
        loc.to_path_buf()
    } else {
        scope.join(loc)
    };
    if abs != root.path() && !abs.starts_with(root.path()) {
        return None;
    }
    let rel = root.rel(&abs);
    if rel.is_empty() {
        return None;
    }
    Some(Fragment {
        path: rel,
        start: f.start,
        end: f.end,
    })
}

// --- Formato real do `jscpd --reporters json` (amostra P01) ---

#[derive(Debug, Deserialize)]
struct JscpdJson {
    #[serde(default)]
    duplicates: Vec<JscpdDup>,
    #[serde(default)]
    statistics: Option<JscpdStats>,
}

#[derive(Debug, Deserialize)]
struct JscpdDup {
    #[serde(rename = "firstFile")]
    first_file: JscpdFile,
    #[serde(rename = "secondFile")]
    second_file: JscpdFile,
    #[serde(default)]
    format: String,
    #[serde(default)]
    tokens: u32,
    #[serde(default)]
    lines: u32,
}

#[derive(Debug, Deserialize)]
struct JscpdFile {
    #[serde(default)]
    name: String,
    #[serde(default)]
    start: u32,
    #[serde(default)]
    end: u32,
}

#[derive(Debug, Deserialize)]
struct JscpdStats {
    #[serde(default)]
    total: JscpdTotal,
}

#[derive(Debug, Default, Deserialize)]
struct JscpdTotal {
    #[serde(default)]
    lines: u64,
    #[serde(rename = "duplicatedLines", default)]
    duplicated_lines: u64,
    #[serde(default)]
    percentage: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amostra() -> String {
        let caminho =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/outputs/jscpd.json");
        std::fs::read_to_string(&caminho).expect("amostra jscpd")
    }

    #[test]
    fn parse_amostra_bate_com_totais() {
        let json = amostra();
        let rel = parse(
            &json,
            Path::new("/repo/lib"),
            &Root::new(Path::new("/repo")),
        )
        .unwrap();
        // Amostra do P01: 8 pares, 101 linhas duplicadas de 23.557 (0,43%).
        assert_eq!(rel.clones.len(), 8);
        assert_eq!(rel.total_lines, 23557);
        assert_eq!(rel.duplicated_lines, 101);
        assert!(
            (rel.percentage - 0.4287).abs() < 0.001,
            "{}",
            rel.percentage
        );
        // Ordem: `tokens` desc (o maior tem 147).
        assert_eq!(rel.clones[0].tokens, 147);
        for par in rel.clones.windows(2) {
            assert!(par[0].tokens >= par[1].tokens);
        }
        // Caminhos relativos à raiz, com `/`.
        assert!(
            rel.clones
                .iter()
                .all(|c| c.a.path.starts_with("lib/") && c.b.path.starts_with("lib/")),
            "{rel:?}"
        );
    }

    #[test]
    fn json_invalido_vira_unavailable() {
        let root = Root::new(Path::new("/tmp"));
        let r = parse("{nao json", Path::new("/tmp"), &root);
        let msg = format!("{}", r.unwrap_err());
        assert!(msg.contains("saída inesperada do jscpd"), "{msg}");
    }

    #[test]
    fn arquivo_absoluto_vira_relativo_a_raiz() {
        let json = r#"{"duplicates":[{"firstFile":{"name":"/x/lib/a.dart","start":10,"end":48},"secondFile":{"name":"/x/lib/b.dart","start":200,"end":238},"format":"dart","tokens":312,"lines":39}],"statistics":{"total":{"lines":1000,"duplicatedLines":39,"percentage":3.9}}}"#;
        let dir = tempfile::tempdir().unwrap();
        let root = Root::new(dir.path());
        let json = json.replace("/x", &dir.path().display().to_string());
        let rel = parse(&json, dir.path(), &root).unwrap();
        assert_eq!(rel.clones.len(), 1);
        assert_eq!(rel.clones[0].a.path, "lib/a.dart");
        assert_eq!(
            rel.clones[0].b,
            Fragment {
                path: "lib/b.dart".to_string(),
                start: 200,
                end: 238
            }
        );
    }

    #[test]
    fn pares_expoe_faixas_para_o_p13() {
        let json = amostra();
        let rel = parse(
            &json,
            Path::new("/repo/lib"),
            &Root::new(Path::new("/repo")),
        )
        .unwrap();
        let pares = rel.pares();
        assert_eq!(pares.len(), rel.clones.len());
        assert!(pares.iter().all(|((a, _, _), (b, _, _))| a != b));
    }
}
