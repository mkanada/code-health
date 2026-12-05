use std::path::{Component, Path, PathBuf};

use anyhow::{Result, bail};

/// Raiz canônica do repositório analisado.
#[derive(Debug, Clone)]
pub struct Root {
    caminho: PathBuf,
}

impl Root {
    /// Descobre a raiz a partir de `inicio`: sobe até achar `.git`.
    /// Sem `.git`, usa o diretório atual com um aviso.
    pub fn discover(inicio: &Path) -> (Self, Option<String>) {
        let base = if inicio.is_absolute() {
            inicio.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(inicio)
        };
        let mut atual = base.as_path();
        loop {
            if atual.join(".git").exists() {
                let canon = atual.canonicalize().unwrap_or_else(|_| atual.to_path_buf());
                return (Self { caminho: canon }, None);
            }
            match atual.parent() {
                Some(pai) => atual = pai,
                None => break,
            }
        }
        let canon = base.canonicalize().unwrap_or(base);
        (
            Self { caminho: canon },
            Some("sem .git acima; usando o diretório atual como raiz".to_string()),
        )
    }

    /// Constrói a partir de um caminho já conhecido (canoniza quando possível).
    pub fn new(caminho: &Path) -> Self {
        let canon = caminho
            .canonicalize()
            .unwrap_or_else(|_| caminho.to_path_buf());
        Self { caminho: canon }
    }

    /// Caminho canônico da raiz.
    pub fn path(&self) -> &Path {
        &self.caminho
    }

    /// Resolve `path` (relativo à raiz) recusando o que sai da raiz.
    pub fn resolve(&self, path: Option<&str>) -> Result<PathBuf> {
        let Some(p) = path else {
            return Ok(self.caminho.clone());
        };
        let pedido = Path::new(p);
        let junto = if pedido.is_absolute() {
            pedido.to_path_buf()
        } else {
            self.caminho.join(pedido)
        };
        let normal = normaliza(&junto);
        if normal != self.caminho && !normal.starts_with(&self.caminho) {
            bail!("caminho fora do repositório: {p}");
        }
        Ok(normal)
    }

    /// Caminho relativo à raiz, com `/` (para as tools).
    pub fn rel(&self, p: &Path) -> String {
        let rel = p.strip_prefix(&self.caminho).unwrap_or(p);
        rel.components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    }

    /// `<raiz>/.code-health/`, criado sob demanda com `.gitignore` contendo `*`.
    pub fn data_dir(&self) -> Result<PathBuf> {
        let dir = self.caminho.join(".code-health");
        std::fs::create_dir_all(&dir)?;
        let ignore = dir.join(".gitignore");
        let precisa = match std::fs::read_to_string(&ignore) {
            Ok(conteudo) => conteudo.trim() != "*",
            Err(_) => true,
        };
        if precisa {
            std::fs::write(&ignore, "*\n")?;
        }
        Ok(dir)
    }
}

/// Normalização lexical (sem tocar no disco): resolve `.`, `..` e duplicadas.
fn normaliza(p: &Path) -> PathBuf {
    let mut partes: Vec<Component> = Vec::new();
    for comp in p.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(partes.last(), Some(Component::Normal(_))) {
                    partes.pop();
                }
            }
            outro => partes.push(outro),
        }
    }
    let mut saida = PathBuf::new();
    for parte in partes {
        saida.push(parte.as_os_str());
    }
    if saida.as_os_str().is_empty() {
        PathBuf::from("/")
    } else {
        saida
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recusa_saida_da_raiz() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = Root::new(dir.path());
        let erro = raiz.resolve(Some("../x")).unwrap_err();
        assert!(format!("{erro:#}").contains("caminho fora do repositório: ../x"));
        let fora = if cfg!(windows) {
            "C:\\Windows"
        } else {
            "/etc/passwd"
        };
        let erro2 = raiz.resolve(Some(fora)).unwrap_err();
        assert!(format!("{erro2:#}").contains("caminho fora do repositório"));
    }

    #[test]
    fn resolve_none_da_raiz_e_rel_com_barra() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = Root::new(dir.path());
        assert_eq!(raiz.resolve(None).unwrap(), raiz.path());
        let dentro = raiz.resolve(Some("a/b.txt")).unwrap();
        assert_eq!(raiz.rel(&dentro), "a/b.txt");
    }

    #[test]
    fn data_dir_cria_gitignore_asterisco() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = Root::new(dir.path());
        let dados = raiz.data_dir().unwrap();
        assert!(dados.ends_with(".code-health"));
        let conteudo = std::fs::read_to_string(dados.join(".gitignore")).unwrap();
        assert_eq!(conteudo, "*\n");
        // Segunda chamada não quebra nem muda o conteúdo.
        let dados2 = raiz.data_dir().unwrap();
        assert_eq!(dados, dados2);
    }
}
