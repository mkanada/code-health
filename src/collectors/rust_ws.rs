//! Descoberta de workspaces e crates Rust sob um escopo (P06).
//!
//! `rust_workspaces` acha os `Cargo.toml` sob o escopo (respeitando
//! `.gitignore` e `general.exclude`). Se um `Cargo.toml` tem `[workspace]`,
//! ele é o workspace e os crates dentro dele não rodam à parte; um crate
//! solto roda sozinho. Sem nenhum `Cargo.toml`, devolve lista vazia — os
//! coletores relatam "sem crates Rust", que é informação, não aviso.

use std::path::{Path, PathBuf};

use crate::{collectors::exclude, root::Root};

/// Diretórios (absolutos, ordenados) que rodam clippy/shear à parte.
pub fn rust_workspaces(root: &Root, escopo: &Path, exclude: &[String]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let walker = ignore::WalkBuilder::new(escopo)
        .filter_entry(|e| {
            // Nunca desce em `.code-health` (cache do P05 e `target/` do P06).
            e.file_name().to_string_lossy() != ".code-health"
        })
        .build();
    for item in walker.flatten() {
        let caminho = item.path();
        if !caminho.is_file() {
            continue;
        }
        if caminho.file_name().and_then(|n| n.to_str()) != Some("Cargo.toml") {
            continue;
        }
        let Some(dir) = caminho.parent().map(|p| p.to_path_buf()) else {
            continue;
        };
        let rel = root.rel(&dir);
        if exclude::excluido_por(&rel, exclude)
            || exclude::excluido_por(&root.rel(caminho), exclude)
        {
            continue;
        }
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    // Quem tem `[workspace]` é workspace; o que está estritamente dentro de
    // um workspace não roda à parte (o `cargo` do workspace já cobre os
    // membros, inclusive um workspace aninhado — caso raro, documentado).
    let bases: Vec<PathBuf> = dirs.iter().filter(|d| tem_workspace(d)).cloned().collect();
    let mut saida: Vec<PathBuf> = dirs
        .into_iter()
        .filter(|d| !bases.iter().any(|b| b != d && d.starts_with(b)))
        .collect();
    saida.sort();
    saida
}

/// Tem tabela `[workspace]` no `Cargo.toml` do diretório.
fn tem_workspace(dir: &Path) -> bool {
    let Ok(texto) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
        return false;
    };
    let Ok(valor): Result<toml::Value, _> = toml::from_str(&texto) else {
        // Manifesto ilegível: trata como crate solto e deixa o `cargo`
        // reclamar com a mensagem real na hora de rodar.
        return false;
    };
    valor.get("workspace").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escreve(dir: &Path, rel: &str, conteudo: &str) {
        let caminho = dir.join(rel);
        std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        std::fs::write(caminho, conteudo).unwrap();
    }

    #[test]
    fn crate_solto_roda_sozinho() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(
            tmp.path(),
            "rust/Cargo.toml",
            "[package]\nname = \"mini\"\n",
        );
        let achados = rust_workspaces(&root, tmp.path(), &[]);
        assert_eq!(achados, vec![tmp.path().join("rust")]);
    }

    #[test]
    fn workspace_cobre_os_membros() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(
            tmp.path(),
            "ws/Cargo.toml",
            "[workspace]\nmembers = [\"a\", \"b\"]\n",
        );
        escreve(tmp.path(), "ws/a/Cargo.toml", "[package]\nname = \"a\"\n");
        escreve(tmp.path(), "ws/b/Cargo.toml", "[package]\nname = \"b\"\n");
        escreve(
            tmp.path(),
            "fora/Cargo.toml",
            "[package]\nname = \"fora\"\n",
        );
        let achados = rust_workspaces(&root, tmp.path(), &[]);
        assert_eq!(
            achados,
            vec![tmp.path().join("fora"), tmp.path().join("ws")]
        );
    }

    #[test]
    fn exclude_tira_o_workspace() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(tmp.path(), "a/Cargo.toml", "[package]\nname = \"a\"\n");
        escreve(tmp.path(), "b/Cargo.toml", "[package]\nname = \"b\"\n");
        let achados = rust_workspaces(&root, tmp.path(), &["b/".to_string()]);
        assert_eq!(achados, vec![tmp.path().join("a")]);
    }

    #[test]
    fn sem_cargo_toml_da_vazio() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(tmp.path(), "lib/x.dart", "vazia\n");
        assert!(rust_workspaces(&root, tmp.path(), &[]).is_empty());
    }
}
