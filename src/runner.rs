use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use thiserror::Error;
use wait_timeout::ChildExt;

/// Saída de um comando externo.
#[derive(Debug)]
pub struct ToolOutput {
    pub status: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub elapsed: Duration,
}

/// Falhas do executor (código de saída != 0 **não** é erro aqui).
#[derive(Debug, Error)]
pub enum ToolError {
    #[error("programa não instalado: {0}")]
    NotInstalled(String),
    #[error("tempo esgotado após {0:?}")]
    Timeout(Duration),
    #[error("erro de E/S: {0}")]
    Io(#[from] std::io::Error),
}

/// Roda `programa args...` em `cwd` com `timeout` e env extra.
pub fn run_tool(
    programa: &str,
    args: &[&str],
    cwd: &Path,
    timeout: Duration,
    env: &[(&str, &str)],
) -> Result<ToolOutput, ToolError> {
    let inicio = std::time::Instant::now();
    tracing::debug!(programa, ?args, ?cwd, ?timeout, "executor: início");
    let mut filho = match Command::new(programa)
        .args(args)
        .current_dir(cwd)
        .envs(env.iter().copied())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(ToolError::NotInstalled(programa.to_string()));
        }
        Err(e) => return Err(ToolError::Io(e)),
    };

    // Lê stdout/stderr em threads para não travar com saída grande.
    let stdout_saida = filho.stdout.take().map(ler_em_thread);
    let stderr_saida = filho.stderr.take().map(ler_em_thread);

    let status = match filho.wait_timeout(timeout)? {
        Some(s) => Some(s),
        None => {
            // Timeout: mata e espera para não deixar zumbi.
            let _ = filho.kill();
            let _ = filho.wait()?;
            let decorrido = inicio.elapsed();
            tracing::debug!(programa, ?decorrido, "executor: timeout");
            return Err(ToolError::Timeout(timeout));
        }
    };
    let codigo = status.and_then(|s| s.code());
    let stdout = stdout_saida
        .map(|h| h.join().unwrap_or_default())
        .unwrap_or_default();
    let stderr = stderr_saida
        .map(|h| h.join().unwrap_or_default())
        .unwrap_or_default();
    let decorrido = inicio.elapsed();
    tracing::debug!(programa, ?codigo, ?decorrido, "executor: fim");
    Ok(ToolOutput {
        status: codigo,
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
        elapsed: decorrido,
    })
}

fn ler_em_thread<T: Read + Send + 'static>(mut fonte: T) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = fonte.read_to_end(&mut buf);
        buf
    })
}

/// Localiza `programa` no `PATH` (como `which`).
pub fn which(programa: &str) -> Option<PathBuf> {
    let caminho = Path::new(programa);
    if caminho.components().count() > 1 {
        let candidato = if caminho.is_absolute() {
            caminho.to_path_buf()
        } else {
            std::env::current_dir().ok()?.join(caminho)
        };
        return candidato.is_file().then_some(candidato);
    }
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let candidato = dir.join(programa);
        if candidato.is_file() {
            return Some(candidato);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{programa}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inexistente_da_not_installed() {
        let cwd = std::env::temp_dir();
        let erro = run_tool(
            "code-health-programa-que-nao-existe-xyz",
            &[],
            &cwd,
            Duration::from_secs(5),
            &[],
        )
        .unwrap_err();
        assert!(matches!(erro, ToolError::NotInstalled(_)), "foi {erro:?}");
    }

    #[test]
    fn timeout_mata_rapido() {
        let cwd = std::env::temp_dir();
        let inicio = std::time::Instant::now();
        let erro = run_tool("sleep", &["5"], &cwd, Duration::from_millis(200), &[]).unwrap_err();
        let decorrido = inicio.elapsed();
        assert!(matches!(erro, ToolError::Timeout(_)), "foi {erro:?}");
        assert!(decorrido < Duration::from_secs(1), "demorou {decorrido:?}");
    }

    #[test]
    fn saida_grande_nao_trava() {
        // 5 MB de zeros via base64 (como pede o passo).
        let cwd = std::env::temp_dir();
        let saida = run_tool(
            "sh",
            &["-c", "head -c 5000000 /dev/zero | base64"],
            &cwd,
            Duration::from_secs(20),
            &[],
        )
        .unwrap();
        assert!(
            saida.stdout.len() > 5_000_000,
            "veio {}",
            saida.stdout.len()
        );
    }

    #[test]
    fn codigo_3_nao_e_erro() {
        let cwd = std::env::temp_dir();
        let saida = run_tool("sh", &["-c", "exit 3"], &cwd, Duration::from_secs(5), &[]).unwrap();
        assert_eq!(saida.status, Some(3));
    }
}
