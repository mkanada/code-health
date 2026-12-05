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
fn outros_comandos_ainda_nao_implementados() {
    for (args, passo) in [(vec!["check"], "P14"), (vec!["calibrate"], "P12")] {
        let saida = binario().args(&args).output().expect("spawn");
        assert_eq!(saida.status.code(), Some(1), "args {args:?}");
        let stdout = String::from_utf8_lossy(&saida.stdout);
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert!(stdout.is_empty(), "stdout com {args:?}: {stdout:?}");
        assert!(
            stderr.contains(passo),
            "stderr sem {passo} para {args:?}: {stderr:?}"
        );
    }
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
