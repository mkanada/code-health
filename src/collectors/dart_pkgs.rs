//! Descoberta de pacotes Dart sob um escopo (P07).
//!
//! `dart_packages` acha os diretórios com `pubspec.yaml` sob o escopo
//! (respeitando `.gitignore` e `general.exclude`). Pacotes dentro de
//! `.dart_tool/`, `build/` e `.pub-cache` são ignorados. Sem nenhum
//! `pubspec.yaml`, devolve lista vazia.

use std::path::{Path, PathBuf};

use crate::{collectors::exclude, root::Root};

/// Diretórios de pacotes (absolutos, ordenados).
pub fn dart_packages(root: &Root, escopo: &Path, exclude: &[String]) -> Vec<PathBuf> {
    let mut pacotes: Vec<PathBuf> = Vec::new();
    let walker = ignore::WalkBuilder::new(escopo)
        .filter_entry(|e| {
            let nome = e.file_name().to_string_lossy();
            // Nunca desce nessas áreas (nem no cache do P05).
            nome != ".code-health"
                && nome != ".dart_tool"
                && nome != "build"
                && nome != ".pub-cache"
        })
        .build();
    for item in walker.flatten() {
        let caminho = item.path();
        if !caminho.is_file() {
            continue;
        }
        if caminho.file_name().and_then(|n| n.to_str()) != Some("pubspec.yaml") {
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
        if !pacotes.contains(&dir) {
            pacotes.push(dir);
        }
    }
    pacotes.sort();
    pacotes
}

/// Nome do pacote (`pubspec.yaml: name`; cai no nome do dir sem ele).
pub fn nome_do_pacote(pacote: &Path) -> String {
    if let Ok(texto) = std::fs::read_to_string(pacote.join("pubspec.yaml"))
        && let Ok(valor) = serde_yaml::from_str::<serde_yaml::Value>(&texto)
        && let Some(nome) = valor.get("name").and_then(|n| n.as_str())
        && !nome.is_empty()
    {
        return nome.to_string();
    }
    pacote
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_string()
}

/// Tem o pacote como dev_dependency no `pubspec.yaml`?
pub fn tem_dev_dep(pacote: &Path, nome: &str) -> bool {
    let Ok(texto) = std::fs::read_to_string(pacote.join("pubspec.yaml")) else {
        return false;
    };
    let Ok(valor) = serde_yaml::from_str::<serde_yaml::Value>(&texto) else {
        return false;
    };
    valor
        .get("dev_dependencies")
        .and_then(|d| d.get(nome))
        .is_some()
}

/// `pub get` já rodou? (sem isso o analisador reclama de imports.)
pub fn tem_package_config(pacote: &Path) -> bool {
    pacote.join(".dart_tool/package_config.json").is_file()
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
    fn acha_pacote_e_pula_dart_tool() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(tmp.path(), "dart/pubspec.yaml", "name: mini\n");
        escreve(
            tmp.path(),
            "dart/.dart_tool/pubspec.yaml",
            "name: fantasma\n",
        );
        let achados = dart_packages(&root, tmp.path(), &[]);
        assert_eq!(achados, vec![tmp.path().join("dart")]);
    }

    #[test]
    fn exclude_tira_o_pacote() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(tmp.path(), "a/pubspec.yaml", "name: a\n");
        escreve(tmp.path(), "b/pubspec.yaml", "name: b\n");
        let achados = dart_packages(&root, tmp.path(), &["b/".to_string()]);
        assert_eq!(achados, vec![tmp.path().join("a")]);
    }

    #[test]
    fn sem_pubspec_da_vazio() {
        let tmp = tempfile::tempdir().unwrap();
        let root = Root::new(tmp.path());
        escreve(tmp.path(), "rust/Cargo.toml", "[package]\nname = \"x\"\n");
        assert!(dart_packages(&root, tmp.path(), &[]).is_empty());
    }

    #[test]
    fn nome_e_dev_dep() {
        let tmp = tempfile::tempdir().unwrap();
        escreve(
            tmp.path(),
            "pkg/pubspec.yaml",
            "name: meu\ndev_dependencies:\n  dart_code_linter: ^4.4.2\n",
        );
        let pkg = tmp.path().join("pkg");
        assert_eq!(nome_do_pacote(&pkg), "meu");
        assert!(tem_dev_dep(&pkg, "dart_code_linter"));
        assert!(!tem_dev_dep(&pkg, "outro"));
        assert!(!tem_package_config(&pkg));
    }
}
