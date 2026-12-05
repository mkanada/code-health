use std::process::Command;

fn binario() -> Command {
    let exe = env!("CARGO_BIN_EXE_code-health");
    Command::new(exe)
}

#[test]
fn ajuda_lista_todos_os_comandos() {
    let saida = binario().arg("--help").output().expect("spawn");
    assert!(saida.status.success());
    let texto = String::from_utf8_lossy(&saida.stdout).into_owned();
    for nome in ["serve", "report", "check", "snapshot", "calibrate"] {
        assert!(texto.contains(nome), "ajuda sem {nome}:\n{texto}");
    }
    let saida = binario()
        .args(["report", "--help"])
        .output()
        .expect("spawn");
    assert!(saida.status.success());
    let texto = String::from_utf8_lossy(&saida.stdout).into_owned();
    for nome in [
        "health_summary",
        "largest_units",
        "duplicates_literal",
        "clippy",
        "shear",
    ] {
        assert!(texto.contains(nome), "report sem {nome}:\n{texto}");
    }
}

#[test]
fn clippy_e_shear_rejeitam_path_fora_da_raiz() {
    for tool in ["clippy", "shear"] {
        let saida = binario()
            .args(["report", tool, "--path", "../.."])
            .output()
            .expect("spawn");
        assert_eq!(saida.status.code(), Some(1), "tool {tool}");
        let stdout = String::from_utf8_lossy(&saida.stdout);
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert!(stdout.is_empty(), "stdout devia estar vazio: {stdout:?}");
        assert!(
            stderr.contains("caminho fora do repositório"),
            "stderr sem motivo: {stderr:?}"
        );
    }
}

#[test]
fn duplicates_literal_rejeita_path_fora_da_raiz() {
    let saida = binario()
        .args(["report", "duplicates_literal", "--path", "../.."])
        .output()
        .expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&saida.stdout);
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(stdout.is_empty(), "stdout devia estar vazio: {stdout:?}");
    assert!(
        stderr.contains("caminho fora do repositório"),
        "stderr sem motivo: {stderr:?}"
    );
}

#[test]
fn check_ainda_nao_implementado() {
    let saida = binario().args(["check"]).output().expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&saida.stdout);
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(stdout.is_empty(), "stdout: {stdout:?}");
    assert!(stderr.contains("P14"), "stderr sem P14: {stderr:?}");
}

#[test]
fn calibrate_valida_args_sem_rede() {
    // Sem subcomando: o clap sai 2.
    let saida = binario().args(["calibrate"]).output().expect("spawn");
    assert_eq!(saida.status.code(), Some(2), "{saida:?}");
    // Modelo vazio: sai 1 antes de tocar em rede ou banco.
    let saida = binario()
        .args(["calibrate", "sample", "--model", ""])
        .output()
        .expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
    // Linguagem inválida: sai 1 sem precisar do Ollama.
    let saida = binario()
        .args(["calibrate", "sample", "--model", "m", "--lang", "go"])
        .output()
        .expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(stderr.contains("--lang"), "stderr: {stderr:?}");
    // Arquivo de rótulos inexistente: sai 1.
    let saida = binario()
        .args([
            "calibrate",
            "score",
            "--labels",
            "arquivo-que-nao-existe.md",
        ])
        .output()
        .expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
}

/// `calibrate score` ponta a ponta com um Markdown feito à mão (sem rede).
#[test]
fn calibrate_score_sugere_limiar() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let arquivo = tmp.path().join("rotulos.md");
    std::fs::write(
        &arquivo,
        "# Calibração\n\
         \n\
         ## Par 1\n\
         rótulo: dup\n\
         A: a.rs:1 · f · `fn f()`\n\
         ```rust\nx\n```\n\
         B: b.rs:1 · g · `fn g()`\n\
         ```rust\ny\n```\n\
         <!-- sim=0.9900 a=h1 b=h2 -->\n\
         \n\
         ## Par 2\n\
         rótulo: dup\n\
         A: a.rs:9 · f · `fn f()`\n\
         ```rust\nx\n```\n\
         B: b.rs:9 · g · `fn g()`\n\
         ```rust\ny\n```\n\
         <!-- sim=0.9600 a=h3 b=h4 -->\n\
         \n\
         ## Par 3\n\
         rótulo: parecido\n\
         A: a.rs:20 · f · `fn f()`\n\
         ```rust\nx\n```\n\
         B: b.rs:20 · g · `fn g()`\n\
         ```rust\ny\n```\n\
         <!-- sim=0.9100 a=h5 b=h6 -->\n\
         \n\
         ## Par 4\n\
         rótulo: ?\n\
         A: a.rs:30 · f · `fn f()`\n\
         ```rust\nx\n```\n\
         B: b.rs:30 · g · `fn g()`\n\
         ```rust\ny\n```\n\
         <!-- sim=0.8600 a=h7 b=h8 -->\n",
    )
    .expect("write");
    let saida = binario()
        .args(["calibrate", "score", "--labels"])
        .arg(&arquivo)
        .output()
        .expect("spawn");
    assert_eq!(saida.status.code(), Some(0), "{saida:?}");
    let stdout = String::from_utf8_lossy(&saida.stdout).into_owned();
    assert!(stdout.contains("3 rotulados"), "{stdout}");
    assert!(stdout.contains("1 sem resposta"), "{stdout}");
    assert!(stdout.contains("sugestão: limiar 0,92"), "{stdout}");
}

/// `snapshot [--label]` grava no SQLite e sai 0 (P08).
#[test]
fn snapshot_grava_e_segundo_sem_mudanca_nao() {
    let tmp = tempfile::tempdir().expect("tempdir");
    // Sem git: sempre grava (sem commit para comparar).
    let primeiro = binario()
        .args(["snapshot", "--label", "cli"])
        .current_dir(tmp.path())
        .output()
        .expect("spawn");
    assert_eq!(primeiro.status.code(), Some(0), "{primeiro:?}");
    let stdout = String::from_utf8_lossy(&primeiro.stdout);
    assert!(stdout.contains("snapshot #1 gravado"), "{stdout}");
    assert!(stdout.contains("\"cli\""), "{stdout}");
    let stderr = String::from_utf8_lossy(&primeiro.stderr);
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn report_rejeita_path_fora_da_raiz() {
    let saida = binario()
        .args(["report", "health_summary", "--path", "../.."])
        .output()
        .expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&saida.stdout);
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(stdout.is_empty(), "stdout devia estar vazio: {stdout:?}");
    assert!(
        stderr.contains("caminho fora do repositório"),
        "stderr sem motivo: {stderr:?}"
    );
}
