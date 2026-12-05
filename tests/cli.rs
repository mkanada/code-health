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
}

#[test]
fn serve_ainda_nao_implementado() {
    let saida = binario().arg("serve").output().expect("spawn");
    assert_eq!(saida.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&saida.stdout);
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(
        stdout.is_empty(),
        "stdout deveria estar vazio, veio: {stdout:?}"
    );
    assert!(
        stderr.contains("ainda não implementado (P03)"),
        "stderr sem marcador P03: {stderr:?}"
    );
}

#[test]
fn outros_comandos_ainda_nao_implementados() {
    for (args, passo) in [
        (vec!["report", "health_summary"], "P04"),
        (vec!["check"], "P14"),
        (vec!["snapshot"], "P08"),
        (vec!["calibrate"], "P12"),
    ] {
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
