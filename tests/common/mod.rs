use std::path::{Path, PathBuf};

/// Copia `tests/fixtures/mini` para um diretório temporário com git iniciado.
/// Devolve `(TempDir, caminho_da_copia)`; o `TempDir` precisa ficar vivo.
pub fn copy_mini() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    copiar_arvore(&origem, tmp.path());
    git_init(tmp.path());
    let destino = tmp.path().to_path_buf();
    (tmp, destino)
}

fn copiar_arvore(origem: &Path, destino: &Path) {
    for entrada in walkdir_simples(origem) {
        let rel = entrada.strip_prefix(origem).expect("prefixo");
        let alvo = destino.join(rel);
        if entrada.is_dir() {
            std::fs::create_dir_all(&alvo).expect("mkdir");
        } else {
            if let Some(pai) = alvo.parent() {
                std::fs::create_dir_all(pai).expect("mkdir pai");
            }
            std::fs::copy(&entrada, &alvo).expect("copy");
        }
    }
}

fn walkdir_simples(raiz: &Path) -> Vec<PathBuf> {
    let mut pilha = vec![raiz.to_path_buf()];
    let mut saida = Vec::new();
    while let Some(atual) = pilha.pop() {
        let itens = std::fs::read_dir(&atual).expect("read_dir");
        for item in itens {
            let caminho = item.expect("entry").path();
            if caminho.is_dir() {
                // Pula .git caso o fixture um dia tenha um.
                if caminho.file_name().map(|n| n == ".git").unwrap_or(false) {
                    continue;
                }
                pilha.push(caminho.clone());
                saida.push(caminho);
            } else {
                saida.push(caminho);
            }
        }
    }
    saida
}

fn git_init(dir: &Path) {
    let envs = [
        ("GIT_AUTHOR_NAME", "Teste"),
        ("GIT_AUTHOR_EMAIL", "teste@example.com"),
        ("GIT_COMMITTER_NAME", "Teste"),
        ("GIT_COMMITTER_EMAIL", "teste@example.com"),
        ("GIT_AUTHOR_DATE", "2026-01-01T00:00:00+00:00"),
        ("GIT_COMMITTER_DATE", "2026-01-01T00:00:00+00:00"),
    ];
    corre(dir, "git", &["init", "-q"], &[]);
    corre(dir, "git", &["add", "."], &[]);
    corre(dir, "git", &["commit", "-qm", "fixture mini"], &envs);
}

fn corre(dir: &Path, prog: &str, args: &[&str], envs: &[(&str, &str)]) {
    let mut cmd = std::process::Command::new(prog);
    cmd.current_dir(dir).args(args).envs(envs.iter().copied());
    let saida = cmd.output().expect("spawn git");
    assert!(
        saida.status.success(),
        "git {args:?} falhou: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
}

/// Se `programa` não está no PATH, imprime `pulando: <prog> ausente` no stderr
/// e retorna do teste com sucesso (não falha).
#[macro_export]
macro_rules! require_tool {
    ($prog:literal) => {
        if $crate::runner::which($prog).is_none() {
            eprintln!("pulando: {} ausente", $prog);
            return;
        }
    };
}
