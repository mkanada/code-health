//! Dependências e arquivos sem uso pelo cargo-shear (P06).
//!
//! Roda, por workspace (ver [`super::rust_ws`]), `cargo-shear
//! --format=json` (flags anotadas no P01; **nunca** `--fix`). A saída vai
//! para o stdout (ao contrário do jscpd, sem arquivo). Sair com código 1
//! só porque achou problemas não é erro (o shear usa `FAILURE` sempre que
//! há achados e `SUCCESS` sem eles); outros códigos são falha de verdade.
//!
//! O aviso fixo sobre macros ([`aviso_macros`]) vai no texto quando há
//! `UnusedDependency`; a chave de ignorados é
//! `[package.metadata.cargo-shear] ignored` (confirmada na ajuda/README do
//! shear 1.14.1). Política do cache (P05): `slow`.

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

/// Item morto achado pelo shear (as variantes `UnusedDart*` chegam no P07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeadItem {
    UnusedDependency {
        manifest: String,
        name: String,
    },
    MisplacedDependency {
        manifest: String,
        name: String,
        should_be: String,
    },
    /// `.rs` fora da árvore de módulos.
    OrphanFile {
        path: String,
    },
    /// Arquivo Dart sem uso (P07).
    UnusedDartFile {
        path: String,
    },
    /// Membro Dart sem uso (P07).
    UnusedDartMember {
        path: String,
        line: u32,
        name: String,
        kind: String,
    },
}

/// Relatório enxuto do shear (o que o `report --json` e o cache guardam).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShearReport {
    pub items: Vec<DeadItem>,
}

/// Falha do coletor shear: ferramenta ausente, lenta ou com saída estranha.
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// Aviso fixo no texto quando há `UnusedDependency`.
pub fn aviso_macros() -> &'static str {
    "obs.: o cargo-shear não vê uso dentro de macros; confira antes de remover \
     (ou liste em [package.metadata.cargo-shear] ignored)"
}

/// Roda o shear no workspace `workspace` (já resolvido) com cache `slow`:
/// usa o cache quando `Fresh`, senão roda e grava. Para a política lenta
/// completa (usar `Stale` + aviso), ver [`collect_lento`].
pub fn collect(root: &Root, workspace: &Path, cfg: &Config) -> Result<ShearReport, CollectError> {
    collect_with_bin(root, workspace, cfg, "cargo-shear")
}

/// Variante com binário injetável (testes usam um nome inexistente).
pub fn collect_with_bin(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    shear_bin: &str,
) -> Result<ShearReport, CollectError> {
    let rel = root.rel(workspace);
    let params = serde_json::json!({"exclude": cfg.general.exclude, "scope": rel});
    let chave = cache::chave(&rel, &params);
    if let Some(leitura) = cache::ler::<ShearReport>(root, "shear", &chave)
        && leitura.frescor.is_fresh()
    {
        return Ok(ShearReport {
            items: filtrar_excluidos(leitura.dados.items, &cfg.general.exclude),
        });
    }
    correr_e_gravar(root, workspace, cfg, shear_bin, &params, &chave)
}

/// Política `slow` completa (P07): `refresh = true` roda de novo e regrava;
/// senão, usa o cache mesmo `Stale` (com o aviso de idade).
pub fn collect_lento(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    shear_bin: &str,
    refresh: bool,
) -> Result<cache::DadoLento<ShearReport>, CollectError> {
    let rel = root.rel(workspace);
    let params = serde_json::json!({"exclude": cfg.general.exclude, "scope": rel});
    let chave = cache::chave(&rel, &params);
    if !refresh && let Some(leitura) = cache::ler::<ShearReport>(root, "shear", &chave) {
        let aviso_stale = if leitura.frescor.is_fresh() {
            None
        } else {
            Some(cache::aviso_stale("shear", leitura.idade))
        };
        return Ok(cache::DadoLento {
            dados: ShearReport {
                items: filtrar_excluidos(leitura.dados.items, &cfg.general.exclude),
            },
            aviso_stale,
        });
    }
    Ok(cache::DadoLento {
        dados: correr_e_gravar(root, workspace, cfg, shear_bin, &params, &chave)?,
        aviso_stale: None,
    })
}

/// Roda e grava o cache (usado pelo `collect` e pelo `refresh`).
fn correr_e_gravar(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    shear_bin: &str,
    params: &serde_json::Value,
    chave: &str,
) -> Result<ShearReport, CollectError> {
    let inicio = std::time::Instant::now();
    let head = cache::head_atual(root);
    let worktree = cache::worktree_atual(root);
    let relatorio = correr_fresco(root, workspace, cfg, shear_bin)?;
    if let Err(e) = cache::gravar(
        root,
        "shear",
        chave,
        params,
        &head,
        &worktree,
        inicio.elapsed().as_millis() as u64,
        &relatorio,
    ) {
        tracing::warn!("cache do shear não gravado: {e:#}");
    }
    Ok(relatorio)
}

/// Roda de verdade, sem olhar nem gravar o cache.
pub fn correr_fresco(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    shear_bin: &str,
) -> Result<ShearReport, CollectError> {
    let mut relatorio = correr(root, workspace, cfg, shear_bin)?;
    relatorio.items = filtrar_excluidos(relatorio.items, &cfg.general.exclude);
    Ok(relatorio)
}

/// Executa o shear e converte o JSON em `ShearReport`.
fn correr(
    root: &Root,
    workspace: &Path,
    cfg: &Config,
    shear_bin: &str,
) -> Result<ShearReport, CollectError> {
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let saida =
        runner::run_tool(shear_bin, &["--format=json"], workspace, timeout, &[]).map_err(|e| {
            match e {
                runner::ToolError::NotInstalled(_) => CollectError::Unavailable(format!(
                    "cargo-shear não disponível (não instalado: {shear_bin})"
                )),
                runner::ToolError::Timeout(d) => CollectError::Unavailable(format!(
                    "cargo-shear não disponível (tempo esgotado após {d:?})"
                )),
                runner::ToolError::Io(e) => CollectError::Unavailable(format!(
                    "cargo-shear não disponível (erro de E/S: {e})"
                )),
            }
        })?;
    match saida.status {
        Some(0) | Some(1) => {
            // 0 = limpo, 1 (`FAILURE`) = achou problemas: os dois trazem JSON.
            parse(&saida.stdout, &root.rel(workspace))
        }
        _ => {
            let detalhe: String = saida.stderr.trim().chars().take(200).collect();
            tracing::warn!("cargo-shear falhou ({:?}): {detalhe}", saida.status);
            Err(CollectError::Unavailable(format!(
                "cargo-shear não disponível (falhou: {detalhe})"
            )))
        }
    }
}

/// Converte o JSON do `cargo-shear --format=json` em `ShearReport`.
///
/// `workspace_rel` é o workspace relativo à raiz (vazio = a raiz); os
/// caminhos finais são sempre relativos à raiz, com `/`.
pub fn parse(json: &str, workspace_rel: &str) -> Result<ShearReport, CollectError> {
    let saida: ShearJson = serde_json::from_str(json).map_err(|e| {
        let trecho: String = json.chars().take(200).collect();
        tracing::warn!("cargo-shear devolveu JSON inválido ({e}): {trecho}");
        CollectError::Unavailable(format!(
            "cargo-shear não disponível (saída inesperada do cargo-shear: {e})"
        ))
    })?;
    let mut itens = Vec::new();
    for achado in &saida.findings {
        match achado.code.as_str() {
            "shear/unused_dependency"
            | "shear/unused_workspace_dependency"
            | "shear/unused_optional_dependency"
            | "shear/unused_feature_dependency" => {
                let Some(nome) = entre_crases(&achado.message, 0) else {
                    continue;
                };
                itens.push(DeadItem::UnusedDependency {
                    manifest: compor(
                        workspace_rel,
                        achado.file.as_deref().unwrap_or("Cargo.toml"),
                    ),
                    name: nome,
                });
            }
            "shear/misplaced_dependency" | "shear/misplaced_optional_dependency" => {
                let Some(nome) = entre_crases(&achado.message, 0) else {
                    continue;
                };
                // `move this dependency to \`dev-dependencies\``: o destino é
                // sempre o último grupo (o opcional tem dois: `optional` e o
                // destino). Sem ajuda, o destino é `dev-dependencies` (o
                // shear só considera a tabela dev como lugar certo).
                let destino = achado
                    .help
                    .as_deref()
                    .and_then(|h| entre_crases(h, usize::MAX))
                    .unwrap_or_else(|| "dev-dependencies".to_string());
                itens.push(DeadItem::MisplacedDependency {
                    manifest: compor(
                        workspace_rel,
                        achado.file.as_deref().unwrap_or("Cargo.toml"),
                    ),
                    name: nome,
                    should_be: destino,
                });
            }
            "shear/unlinked_files" | "shear/empty_files" => {
                for linha in achado.message.lines().skip(1) {
                    let caminho = linha.trim();
                    if caminho.is_empty() {
                        continue;
                    }
                    itens.push(DeadItem::OrphanFile {
                        path: compor(workspace_rel, caminho),
                    });
                }
            }
            // `unknown_ignore`, `redundant_*`, `test_*`, `doctest_*`:
            // diagnóstico de configuração ou de alvos de teste — fora do
            // escopo do `dead_code` (P07 decide se usa).
            outro => {
                tracing::debug!("shear: código ignorado: {outro}");
            }
        }
    }
    itens.sort_by_key(chave_ord);
    Ok(ShearReport { items: itens })
}

/// Tira os itens em `general.exclude` (rede de segurança, como no P04/P05).
pub fn filtrar_excluidos(mut itens: Vec<DeadItem>, exclude: &[String]) -> Vec<DeadItem> {
    itens.retain(|i| {
        let caminho = match i {
            DeadItem::UnusedDependency { manifest, .. }
            | DeadItem::MisplacedDependency { manifest, .. } => manifest.as_str(),
            DeadItem::OrphanFile { path } => path.as_str(),
            DeadItem::UnusedDartFile { path } => path.as_str(),
            DeadItem::UnusedDartMember { path, .. } => path.as_str(),
        };
        !exclude::excluido_por(caminho, exclude)
    });
    itens
}

fn compor(workspace_rel: &str, rel: &str) -> String {
    let rel = rel.replace('\\', "/");
    if workspace_rel.is_empty() {
        rel
    } else {
        format!("{workspace_rel}/{rel}")
    }
}

/// O grupo entre crases de índice `i` (`usize::MAX` = o último).
fn entre_crases(texto: &str, i: usize) -> Option<String> {
    let grupos: Vec<&str> = texto
        .split('`')
        .enumerate()
        .filter(|(n, _)| n % 2 == 1)
        .map(|(_, g)| g)
        .collect();
    if grupos.is_empty() {
        return None;
    }
    let grupo = if i == usize::MAX {
        grupos.last()?
    } else {
        grupos.get(i)?
    };
    if grupo.is_empty() {
        return None;
    }
    Some((*grupo).to_string())
}

fn chave_ord(item: &DeadItem) -> (u8, String, String) {
    match item {
        DeadItem::UnusedDependency { manifest, name } => (0, manifest.clone(), name.clone()),
        DeadItem::MisplacedDependency { manifest, name, .. } => (1, manifest.clone(), name.clone()),
        DeadItem::OrphanFile { path } => (2, path.clone(), String::new()),
        DeadItem::UnusedDartFile { path } => (3, path.clone(), String::new()),
        DeadItem::UnusedDartMember { path, name, .. } => (4, path.clone(), name.clone()),
    }
}

// --- Formato real do `cargo shear --format=json` (amostra P01) ---

#[derive(Debug, Deserialize)]
struct ShearJson {
    #[serde(default)]
    findings: Vec<ShearFinding>,
}

#[derive(Debug, Deserialize)]
struct ShearFinding {
    #[serde(default)]
    code: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    help: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_amostra_limpa_da_zero() {
        let texto = std::fs::read_to_string("tests/fixtures/outputs/cargo-shear.json").unwrap();
        let rel = parse(&texto, "").unwrap();
        assert!(rel.items.is_empty(), "{:?}", rel.items);
    }

    /// Os 2 achados reais do mini (colhidos à mão rodando
    /// `cargo shear --format=json` numa cópia de `fixtures/mini/rust`):
    /// exit 1, `unused_dependency itoa` + 1 `unlinked_files` com
    /// `src/orphan.rs`.
    #[test]
    fn parse_achados_reais_do_mini() {
        let texto = serde_json::json!({
            "summary": {"errors": 1, "warnings": 1, "fixed": 0},
            "findings": [
                {"code": "shear/unused_dependency", "severity": "error",
                 "message": "unused dependency `itoa`", "file": "Cargo.toml",
                 "location": {"offset": 75, "length": 4},
                 "help": "remove this dependency", "fixable": true},
                {"code": "shear/unlinked_files", "severity": "warning",
                 "message": "1 unlinked file in `mini`\nsrc/orphan.rs",
                 "help": "delete this file", "fixable": false},
            ],
        })
        .to_string();
        let rel = parse(&texto, "rust").unwrap();
        assert_eq!(
            rel.items,
            vec![
                DeadItem::UnusedDependency {
                    manifest: "rust/Cargo.toml".to_string(),
                    name: "itoa".to_string(),
                },
                DeadItem::OrphanFile {
                    path: "rust/src/orphan.rs".to_string(),
                },
            ]
        );
    }

    #[test]
    fn parse_misplaced_e_desconhecidos() {
        let texto = serde_json::json!({
            "summary": {"errors": 0, "warnings": 2, "fixed": 0},
            "findings": [
                {"code": "shear/misplaced_optional_dependency", "severity": "warning",
                 "message": "misplaced optional dependency `tokio`", "file": "membro/Cargo.toml",
                 "help": "remove the `optional` flag and move to `dev-dependencies`", "fixable": true},
                {"code": "shear/unknown_ignore", "severity": "warning",
                 "message": "unknown ignore `foo`", "file": "Cargo.toml"},
            ],
        })
        .to_string();
        let rel = parse(&texto, "").unwrap();
        assert_eq!(
            rel.items,
            vec![DeadItem::MisplacedDependency {
                manifest: "membro/Cargo.toml".to_string(),
                name: "tokio".to_string(),
                should_be: "dev-dependencies".to_string(),
            }]
        );
    }
}
