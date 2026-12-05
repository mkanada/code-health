//! Churn pelo `git log --numstat` (P09).
//!
//! Roda (com `cwd` na raiz):
//! `git log --since=<N>.days --no-merges --numstat --format=--%H%x09%ct -- <path>`
//! (`-- <path>` só quando o escopo não é a raiz). O `parse` é puro e testado
//! contra a amostra `tests/fixtures/outputs/git-numstat.txt`.
//!
//! Política de cache: `fast` (o chamador em `server.rs` guarda o `Vec<Churn>`
//! e só reusa quando `Fresh`; a chave inclui o `since`).

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{collectors::scc::FileStat, config::Config, root::Root, runner};

/// Churn de um arquivo no período: quantos commits o tocaram, quantas linhas
/// entraram/saíram e o epoch do commit mais recente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Churn {
    pub path: String,
    pub commits: u32,
    pub added: u64,
    pub deleted: u64,
    pub last_epoch: i64,
}

/// Falha do coletor `git`: sem git ou saída estranha.
///
/// A tool que chama o coletor transforma isso em `aviso: ...`, nunca em erro
/// (o `since` inválido é o único caso que vira erro de tool, no `server.rs`).
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// `90d` → 90 dias; `12w` → 84; `6m` → 180 (mês de 30 dias); `1y` → 360.
/// Qualquer outra coisa é erro com a lista de formatos.
pub fn dias_de_since(since: &str) -> Result<u64, String> {
    let (numero, mult) = match since.strip_suffix(['d', 'w', 'm', 'y']) {
        Some(n) => (
            n,
            match since.as_bytes().last() {
                Some(b'd') => 1,
                Some(b'w') => 7,
                Some(b'm') => 30,
                Some(b'y') => 360,
                _ => unreachable!("strip_suffix casou"),
            },
        ),
        None => {
            return Err(format!(
                "since inválido: \"{since}\" (formatos: 90d, 12w, 6m, 1y)"
            ));
        }
    };
    match numero.parse::<u64>() {
        Ok(n) if n >= 1 => Ok(n * mult),
        _ => Err(format!(
            "since inválido: \"{since}\" (formatos: 90d, 12w, 6m, 1y)"
        )),
    }
}

/// Roda o `git log --numstat` no escopo `path` (já resolvido).
pub fn collect(
    root: &Root,
    path: &Path,
    cfg: &Config,
    since: &str,
) -> Result<Vec<Churn>, CollectError> {
    collect_with_bin(root, path, cfg, since, "git")
}

/// Variante com binário injetável (testes usam um nome inexistente).
pub fn collect_with_bin(
    root: &Root,
    path: &Path,
    cfg: &Config,
    since: &str,
    bin: &str,
) -> Result<Vec<Churn>, CollectError> {
    let dias = dias_de_since(since).map_err(CollectError::Unavailable)?;
    let mut args: Vec<String> = vec![
        "log".to_string(),
        format!("--since={dias}.days"),
        "--no-merges".to_string(),
        "--numstat".to_string(),
        "--format=--%H%x09%ct".to_string(),
    ];
    let rel = root.rel(path);
    if !rel.is_empty() {
        args.push("--".to_string());
        args.push(rel);
    }
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let saida = match runner::run_tool(bin, &args_ref, root.path(), timeout, &[]) {
        Ok(o) => o,
        Err(runner::ToolError::NotInstalled(_)) => {
            return Err(CollectError::Unavailable(format!(
                "git não disponível (não instalado: {bin})"
            )));
        }
        Err(runner::ToolError::Timeout(d)) => {
            return Err(CollectError::Unavailable(format!(
                "git não disponível (tempo esgotado após {d:?})"
            )));
        }
        Err(runner::ToolError::Io(e)) => {
            return Err(CollectError::Unavailable(format!(
                "git não disponível (erro de E/S: {e})"
            )));
        }
    };
    if saida.status != Some(0) {
        return Err(CollectError::Unavailable("sem git".to_string()));
    }
    if saida.stdout.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut churn = parse(&saida.stdout);
    // Arquivos apagados depois (não existem mais) saem do resultado.
    churn.retain(|c| root.path().join(&c.path).is_file());
    Ok(churn)
}

/// Converte a saída do `git log --numstat` em churn por arquivo.
///
/// - Linha `--<sha>\t<epoch>` abre um commit (o `epoch` vale para as linhas
///   seguintes; o log vem do mais recente ao mais antigo).
/// - Linha `<add>\t<del>\t<caminho>` soma ao arquivo; `-\t-\t` (binário)
///   conta o commit mas não as linhas.
/// - Renomeações (`a/{x => y}/b.dart`, `{a => b}/c.dart` e `x.dart => y.dart`)
///   valem para o **nome novo** ([`nome_novo`] expande as chaves).
pub fn parse(texto: &str) -> Vec<Churn> {
    let mut mapa: HashMap<String, (u32, u64, u64, i64)> = HashMap::new();
    let mut epoch: Option<i64> = None;
    for linha in texto.lines() {
        if let Some(resto) = linha.strip_prefix("--") {
            epoch = resto.split('\t').nth(1).and_then(|e| e.parse().ok());
            continue;
        }
        if linha.is_empty() {
            continue;
        }
        let mut campos = linha.split('\t');
        let (Some(add), Some(del), Some(caminho)) = (campos.next(), campos.next(), campos.next())
        else {
            continue;
        };
        let path = nome_novo(caminho);
        let e = mapa.entry(path).or_insert((0, 0, 0, 0));
        e.0 += 1;
        if e.3 == 0
            && let Some(t) = epoch
        {
            e.3 = t;
        }
        if add != "-" && del != "-" {
            e.1 += add.parse::<u64>().unwrap_or(0);
            e.2 += del.parse::<u64>().unwrap_or(0);
        }
    }
    let mut churn: Vec<Churn> = mapa
        .into_iter()
        .map(|(path, (commits, added, deleted, last_epoch))| Churn {
            path,
            commits,
            added,
            deleted,
            last_epoch,
        })
        .collect();
    churn.sort_by(|a, b| a.path.cmp(&b.path));
    churn
}

/// Nome novo de uma linha do `--numstat`: expande `{velho => novo}` (quantos
/// houver) e resolve `a => b` puro para `b`. Sem `=>`, devolve como está.
fn nome_novo(caminho: &str) -> String {
    let mut s = caminho.to_string();
    while let Some(abertura) = s.find('{') {
        let Some(fim_rel) = s[abertura..].find('}') else {
            break;
        };
        let fim = abertura + fim_rel;
        let Some((_, novo)) = s[abertura + 1..fim].split_once(" => ") else {
            break;
        };
        s = format!("{}{}{}", &s[..abertura], novo, &s[fim + 1..]);
    }
    if let Some((_, novo)) = s.split_once(" => ") {
        novo.to_string()
    } else {
        s
    }
}

/// Um arquivo ranqueado dentro da sua linguagem.
#[derive(Debug, Clone)]
pub struct Hotspot {
    pub path: String,
    pub lang: String,
    pub complexity: u64,
    pub commits: u32,
    pub added: u64,
    pub deleted: u64,
    pub score: f64,
}

/// Pontua os arquivos do `scc` com `commits >= 2`, dentro de cada linguagem
/// (a complexidade do scc não se compara entre linguagens):
/// `score = (complexity / max_complexity_da_lang) * (commits / max_commits_da_lang)`.
///
/// Devolve a lista plana ordenada por linguagem e score (maior primeiro); a
/// tool agrupa por linguagem preservando a ordem.
pub fn hotspots(files: &[FileStat], churn: &HashMap<String, Churn>) -> Vec<Hotspot> {
    let mut por_lang: HashMap<&str, Vec<Hotspot>> = HashMap::new();
    for f in files {
        let Some(c) = churn.get(&f.path) else {
            continue;
        };
        if c.commits < 2 {
            continue;
        }
        por_lang.entry(f.lang.as_str()).or_default().push(Hotspot {
            path: f.path.clone(),
            lang: f.lang.clone(),
            complexity: f.complexity,
            commits: c.commits,
            added: c.added,
            deleted: c.deleted,
            score: 0.0,
        });
    }
    let mut langs: Vec<&str> = por_lang.keys().copied().collect();
    langs.sort();
    let mut saida = Vec::new();
    for lang in langs {
        let grupo = por_lang.get_mut(lang).expect("linguagem");
        let max_c = grupo.iter().map(|h| h.complexity).max().unwrap_or(0).max(1);
        let max_n = grupo.iter().map(|h| h.commits).max().unwrap_or(0).max(1);
        for h in grupo.iter_mut() {
            h.score = (h.complexity as f64 / max_c as f64) * (h.commits as f64 / max_n as f64);
        }
        grupo.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.complexity.cmp(&a.complexity))
                .then(a.path.cmp(&b.path))
        });
        saida.append(grupo);
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amostra() -> String {
        let caminho = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/outputs/git-numstat.txt");
        std::fs::read_to_string(&caminho).expect("amostra git-numstat")
    }

    fn por_caminho(churn: &[Churn], path: &str) -> Churn {
        churn
            .iter()
            .find(|c| c.path == path)
            .unwrap_or_else(|| panic!("sem {path}"))
            .clone()
    }

    #[test]
    fn parse_conta_224_commits_da_amostra() {
        let texto = amostra();
        let n_commits = texto.lines().filter(|l| l.starts_with("--")).count();
        assert_eq!(n_commits, 224);
        // ... e o parse não perde nenhum arquivo mencionado.
        let churn = parse(&texto);
        assert!(!churn.is_empty());
        let ordenado = churn.windows(2).all(|w| w[0].path <= w[1].path);
        assert!(ordenado, "parse devia sair ordenado por caminho");
    }

    #[test]
    fn parse_arquivo_recorrente_soma_tudo() {
        let churn = parse(&amostra());
        // Medido à mão (`awk -F'\t'`) no fixture.
        let c = por_caminho(&churn, "lib/practice/practice_controller.dart");
        assert_eq!(c.commits, 43);
        assert_eq!(c.added, 2924);
        assert_eq!(c.deleted, 591);
        // Epoch do commit mais recente que o tocou (primeira ocorrência).
        assert_eq!(c.last_epoch, 1796131034);
    }

    #[test]
    fn parse_rename_com_chaves_vai_para_o_nome_novo() {
        let churn = parse(&amostra());
        // Linha 464: `52\t34\tscore_bridge/lib/src/{score_controller.dart => score_cubit.dart}`.
        let novo = por_caminho(&churn, "score_bridge/lib/src/score_cubit.dart");
        assert_eq!((novo.commits, novo.added, novo.deleted), (1, 52, 34));
        // O nome velho não herda a linha do rename (4 ocorrências próprias).
        let velho = por_caminho(&churn, "score_bridge/lib/src/score_controller.dart");
        assert_eq!((velho.commits, velho.added, velho.deleted), (4, 734, 37));
        // Prefixo comum fora das chaves (`{lib/audio => packages/...}/_native.dart`).
        let movido = por_caminho(&churn, "packages/zywny_audio/lib/_native.dart");
        assert!(movido.commits >= 1, "{movido:?}");
    }

    #[test]
    fn parse_binario_conta_commit_sem_linhas() {
        let churn = parse(&amostra());
        let bin = por_caminho(
            &churn,
            "packages/zywny_ui/test/catalog/goldens/catalogo_formularios.png",
        );
        assert!(bin.commits >= 1, "{bin:?}");
        assert_eq!((bin.added, bin.deleted), (0, 0));
    }

    #[test]
    fn parse_rename_puro_e_chaves() {
        assert_eq!(nome_novo("x.dart => y.dart"), "y.dart");
        assert_eq!(nome_novo("a/{x => y}/b.dart"), "a/y/b.dart");
        assert_eq!(
            nome_novo("{lib/audio => packages/zywny_audio/lib}/_native.dart"),
            "packages/zywny_audio/lib/_native.dart"
        );
        assert_eq!(nome_novo("sem/rename.dart"), "sem/rename.dart");
    }

    #[test]
    fn since_aceita_formatos_e_rejeita_o_resto() {
        assert_eq!(dias_de_since("90d"), Ok(90));
        assert_eq!(dias_de_since("12w"), Ok(84));
        assert_eq!(dias_de_since("6m"), Ok(180));
        assert_eq!(dias_de_since("1y"), Ok(360));
        assert_eq!(dias_de_since("1d"), Ok(1));
        for invalido in ["", "90", "d", "90x", "0d", "-3d", "1.5d"] {
            let erro = dias_de_since(invalido).expect_err(&format!("{invalido} devia falhar"));
            assert!(
                erro.contains("90d") && erro.contains("12w"),
                "sem formatos: {erro}"
            );
        }
    }

    #[test]
    fn sem_git_vira_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::new(dir.path());
        let erro = collect_with_bin(&root, dir.path(), &Config::default(), "90d", "git")
            .expect_err("sem .git devia falhar");
        assert_eq!(erro.to_string(), "sem git");
    }

    #[test]
    fn binario_inexistente_vira_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::new(dir.path());
        let erro = collect_with_bin(
            &root,
            dir.path(),
            &Config::default(),
            "90d",
            "code-health-programa-que-nao-existe-xyz",
        )
        .expect_err("devia falhar");
        assert!(erro.to_string().contains("não instalado"), "{erro}");
    }
}
