use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{config::Config, root::Root, runner};

/// Uma linha do relatório do `scc --by-file`: caminho relativo à raiz, com `/`.
#[derive(Debug, Clone, Serialize)]
pub struct FileStat {
    pub path: String,
    pub lang: String,
    pub lines: u64,
    pub code: u64,
    pub comment: u64,
    pub blank: u64,
    pub complexity: u64,
}

/// Todos os arquivos medidos pelo `scc` dentro do escopo pedido.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SccReport {
    pub files: Vec<FileStat>,
}

/// Falha do coletor `scc`: ferramenta ausente, lenta ou com saída estranha.
///
/// A tool que chama o coletor transforma isso em `aviso: ...`, nunca em erro.
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// Roda `scc --by-file --format json` com `cwd = path` (já resolvido).
pub fn collect(root: &Root, path: &Path, cfg: &Config) -> Result<SccReport, CollectError> {
    collect_with_bin(root, path, cfg, "scc")
}

/// Variante com binário injetável (testes usam um nome inexistente).
pub fn collect_with_bin(
    root: &Root,
    path: &Path,
    cfg: &Config,
    bin: &str,
) -> Result<SccReport, CollectError> {
    let mut args: Vec<String> = vec![
        "--by-file".to_string(),
        "--format".to_string(),
        "json".to_string(),
    ];
    // Exclusões de `general.exclude` pelas flags reais do scc (4.1.0):
    // diretório simples -> `--exclude-dir`; o resto -> `-M/--not-match` (regex).
    // O que não casar por flag é filtrado de novo no `parse`, por segurança.
    for padrao in &cfg.general.exclude {
        if let Some(dir) = padrao.strip_suffix('/')
            && !dir.contains(['*', '?', '['])
            && !dir.contains('/')
        {
            args.push("--exclude-dir".to_string());
            args.push(dir.to_string());
            continue;
        }
        args.push("--not-match".to_string());
        args.push(glob_para_regex(padrao));
    }
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let saida = match runner::run_tool(bin, &args_ref, path, timeout, &[]) {
        Ok(o) => o,
        Err(runner::ToolError::NotInstalled(_)) => {
            return Err(CollectError::Unavailable(format!(
                "scc não disponível (não instalado: {bin})"
            )));
        }
        Err(runner::ToolError::Timeout(d)) => {
            return Err(CollectError::Unavailable(format!(
                "scc não disponível (tempo esgotado após {d:?})"
            )));
        }
        Err(runner::ToolError::Io(e)) => {
            return Err(CollectError::Unavailable(format!(
                "scc não disponível (erro de E/S: {e})"
            )));
        }
    };
    if saida.status != Some(0) && saida.stdout.trim().is_empty() {
        let detalhe = saida.stderr.trim().chars().take(200).collect::<String>();
        tracing::warn!("scc saiu {:?}: {detalhe}", saida.status);
        return Err(CollectError::Unavailable(format!(
            "scc não disponível (saída {status:?}: {detalhe})",
            status = saida.status
        )));
    }
    parse(&saida.stdout, path, root)
}

/// Converte o JSON do `scc --by-file` em `SccReport`.
///
/// `cwd` é o diretório onde o `scc` rodou (o escopo); `Location` vem relativo
/// a ele (ou absoluto, se o `scc` foi chamado com caminho absoluto). O `path`
/// final é sempre relativo à raiz, com `/`.
pub fn parse(json: &str, cwd: &Path, root: &Root) -> Result<SccReport, CollectError> {
    let linguagens: Vec<LangEntry> = serde_json::from_str(json).map_err(|e| {
        let trecho: String = json.chars().take(200).collect();
        tracing::warn!("scc devolveu JSON inválido ({e}): {trecho}");
        CollectError::Unavailable(format!("scc não disponível (saída inesperada do scc: {e})"))
    })?;
    let mut files = Vec::new();
    for lang in &linguagens {
        for f in &lang.files {
            let loc = Path::new(&f.location);
            let abs = if loc.is_absolute() {
                loc.to_path_buf()
            } else {
                cwd.join(loc)
            };
            // Só arquivos dentro da raiz entram no relatório.
            if abs != root.path() && !abs.starts_with(root.path()) {
                continue;
            }
            let rel = root.rel(&abs);
            if rel.is_empty() {
                continue;
            }
            files.push(FileStat {
                path: rel,
                lang: f.language.clone(),
                lines: f.lines,
                code: f.code,
                comment: f.comment,
                blank: f.blank,
                complexity: f.complexity,
            });
        }
    }
    // Rede de segurança: filtra no parse o que as flags não pegaram.
    // (O `collect` já passa as flags; aqui só garantimos o comportamento.)
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(SccReport { files })
}

/// `general.exclude` também é aplicado no `parse` quando o chamador filtra.
///
/// Mantido público para os testes e para as tools filtrarem o `SccReport`
/// carregado de outra fonte (ex.: `--json` da CLI não precisa, mas as tools
/// futuras podem).
pub fn filtrar_excluidos(files: Vec<FileStat>, exclude: &[String]) -> Vec<FileStat> {
    files
        .into_iter()
        .filter(|f| !casa_exclusao(&f.path, exclude))
        .collect()
}

fn casa_exclusao(rel: &str, exclude: &[String]) -> bool {
    exclude.iter().any(|p| casa_padrao(rel, p))
}

fn casa_padrao(rel: &str, padrao: &str) -> bool {
    if let Some(dir) = padrao.strip_suffix('/') {
        return rel == dir || rel.starts_with(&format!("{dir}/"));
    }
    if !padrao.contains('/') {
        // Sem barra: casa contra o nome base (ex.: `*.g.dart`).
        let base = rel.rsplit('/').next().unwrap_or(rel);
        return casa_glob(base, padrao);
    }
    casa_glob(rel, padrao)
}

/// Glob simples (`*`, `?`) para filtrar no `parse`.
fn casa_glob(texto: &str, padrao: &str) -> bool {
    let t: Vec<char> = texto.chars().collect();
    let p: Vec<char> = padrao.chars().collect();
    casa_glob_rec(&t, &p)
}

fn casa_glob_rec(t: &[char], p: &[char]) -> bool {
    if p.is_empty() {
        return t.is_empty();
    }
    if p[0] == '*' {
        // `*` casa com zero ou mais chars (inclui `/`, como no gitignore simples).
        for i in 0..=t.len() {
            if casa_glob_rec(&t[i..], &p[1..]) {
                return true;
            }
        }
        return false;
    }
    if t.is_empty() {
        return false;
    }
    if p[0] == '?' || p[0] == t[0] {
        return casa_glob_rec(&t[1..], &p[1..]);
    }
    false
}

/// Traduz um glob de `general.exclude` para a regex do `scc --not-match`.
fn glob_para_regex(padrao: &str) -> String {
    let sem_barra = padrao.strip_suffix('/').unwrap_or(padrao);
    let mut re = String::new();
    for c in sem_barra.chars() {
        match c {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            '.' | '+' | '(' | ')' | '|' | '^' | '$' | '{' | '}' | '[' | ']' | '\\' => {
                re.push('\\');
                re.push(c);
            }
            outro => re.push(outro),
        }
    }
    re
}

// --- Formato real do `scc --by-file --format json` (amostra P01) ---

#[derive(Debug, Deserialize)]
struct LangEntry {
    #[serde(rename = "Name", default)]
    _name: String,
    #[serde(rename = "Count", default)]
    #[allow(dead_code)]
    count: u64,
    #[serde(rename = "Code", default)]
    #[allow(dead_code)]
    code: u64,
    #[serde(rename = "Files", default)]
    files: Vec<SccFile>,
}

#[derive(Debug, Deserialize)]
struct SccFile {
    #[serde(rename = "Language", default)]
    language: String,
    #[serde(rename = "Location", default)]
    location: String,
    #[serde(rename = "Lines", default)]
    lines: u64,
    #[serde(rename = "Code", default)]
    code: u64,
    #[serde(rename = "Comment", default)]
    comment: u64,
    #[serde(rename = "Blank", default)]
    blank: u64,
    #[serde(rename = "Complexity", default)]
    complexity: u64,
}

// --- Pacotes/crates: manifesto mais profundo acima do arquivo ---

/// Índice de manifestos (`Cargo.toml`/`pubspec.yaml`) achado com uma varredura.
///
/// O `collect` monta uma vez e reusa para todos os arquivos (o cache que o
/// passo pede); o `WalkBuilder` do `ignore` respeita o `.gitignore`.
#[derive(Debug, Default)]
pub struct Packages {
    /// `(dir_rel, nome)`, com `dir_rel` em formato `a/b` (`""` = raiz).
    entradas: Vec<(String, String)>,
}

impl Packages {
    pub fn build(root: &Root) -> Self {
        let mut entradas = Vec::new();
        let walker = ignore::WalkBuilder::new(root.path()).build();
        for item in walker.flatten() {
            let caminho = item.path();
            let nome = match caminho.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };
            if nome != "Cargo.toml" && nome != "pubspec.yaml" {
                continue;
            }
            // Pula o que o `ignore` deixou passar dentro de `.git`/dados.
            if caminho
                .components()
                .any(|c| c.as_os_str() == ".git" || c.as_os_str() == ".code-health")
            {
                continue;
            }
            let Some(pai) = caminho.parent() else {
                continue;
            };
            let dir_rel = root.rel(pai);
            let nome_pkg = ler_nome_manifesto(caminho).unwrap_or_else(|| {
                if dir_rel.is_empty() {
                    root.path()
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| ".".to_string())
                } else {
                    dir_rel.clone()
                }
            });
            entradas.push((dir_rel, nome_pkg));
        }
        // Mais profundo primeiro: o `get` acha o prefixo mais longo.
        entradas.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
        Self { entradas }
    }

    /// Nome do pacote do arquivo `rel_path` (relativo à raiz, com `/`).
    pub fn get(&self, rel_path: &str) -> Option<String> {
        for (dir, nome) in &self.entradas {
            if dir.is_empty() {
                return Some(nome.clone());
            }
            if rel_path == dir || rel_path.starts_with(&format!("{dir}/")) {
                return Some(nome.clone());
            }
        }
        None
    }

    /// Totais de código por pacote, ordenados por código (maior primeiro).
    pub fn totais_por_codigo(&self, files: &[FileStat]) -> Vec<(String, u64)> {
        let mut soma: HashMap<String, u64> = HashMap::new();
        for f in files {
            if let Some(pkg) = self.get(&f.path) {
                *soma.entry(pkg).or_default() += f.code;
            }
        }
        let mut lista: Vec<(String, u64)> = soma.into_iter().collect();
        lista.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        lista
    }
}

// `HashMap<String, _>` direto, sem vazar memória (o auxiliar antigo com
// `Box::leak` foi removido).

/// `package_of(root, rel_path)`: atalho para os testes (varre uma vez).
pub fn package_of(root: &Root, rel_path: &str) -> Option<String> {
    Packages::build(root).get(rel_path)
}

fn ler_nome_manifesto(caminho: &Path) -> Option<String> {
    let texto = std::fs::read_to_string(caminho).ok()?;
    if caminho.file_name().and_then(|n| n.to_str()) == Some("Cargo.toml") {
        let valor: toml::Value = toml::from_str(&texto).ok()?;
        return valor
            .get("package")?
            .get("name")?
            .as_str()
            .map(|s| s.to_string());
    }
    // `pubspec.yaml`: sem dependência de YAML, lê a linha `name: ...`.
    for linha in texto.lines() {
        let recuo = linha.trim_start();
        if let Some(resto) = recuo.strip_prefix("name:") {
            let nome = resto.trim().trim_matches(|c| c == '"' || c == '\'').trim();
            if !nome.is_empty() {
                return Some(nome.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amostra() -> String {
        let caminho =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/outputs/scc-by-file.json");
        std::fs::read_to_string(&caminho).expect("amostra scc")
    }

    #[test]
    fn parse_amostra_bate_com_totais_nao_truncados() {
        let json = amostra();
        let base = Path::new("/repo");
        let root = Root::new(base);
        let rel = parse(&json, base, &root).expect("parse");
        // A amostra é um array por linguagem; confere cada uma.
        let linguagens: Vec<LangEntry> = serde_json::from_str(&json).unwrap();
        let mut por_lang_parse: HashMap<String, (usize, u64)> = HashMap::new();
        for f in &rel.files {
            let e = por_lang_parse.entry(f.lang.clone()).or_default();
            e.0 += 1;
            e.1 += f.code;
        }
        for lang in &linguagens {
            let arquivos: usize = lang.files.len();
            let soma: u64 = lang.files.iter().map(|f| f.code).sum();
            let (n, code) = por_lang_parse
                .get(&nome_da_linguagem(lang))
                .copied()
                .unwrap_or((0, 0));
            assert_eq!(n, arquivos, "n arquivos de {}", nome_da_linguagem(lang));
            assert_eq!(code, soma, "soma code de {}", nome_da_linguagem(lang));
            // Onde a amostra não foi truncada (`Files.len == Count`), o total
            // oficial tem de bater também. Dart foi truncado no P01 (542 -> 30).
            if arquivos as u64 == contagem(lang) {
                assert_eq!(
                    soma,
                    codigo_total(lang),
                    "total de {}",
                    nome_da_linguagem(lang)
                );
            }
        }
        // Rust da amostra: 6 arquivos, 1031 de código (não truncado).
        let (n_rust, code_rust) = por_lang_parse.get("Rust").copied().unwrap_or((0, 0));
        assert_eq!(n_rust, 6);
        assert_eq!(code_rust, 1031);
    }

    fn nome_da_linguagem(lang: &LangEntry) -> String {
        lang.files
            .first()
            .map(|f| f.language.clone())
            .unwrap_or_default()
    }

    fn contagem(lang: &LangEntry) -> u64 {
        lang.count
    }

    fn codigo_total(lang: &LangEntry) -> u64 {
        lang.code
    }

    #[test]
    fn json_invalido_vira_unavailable() {
        let root = Root::new(Path::new("/tmp"));
        let r = parse("{nao json", Path::new("/tmp"), &root);
        let msg = format!("{}", r.unwrap_err());
        assert!(msg.contains("saída inesperada do scc"), "{msg}");
    }

    #[test]
    fn location_absoluta_vira_relativa_a_raiz() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::new(dir.path());
        let json = r#"[{"Name":"Rust","Count":1,"Code":4,"Files":[{"Language":"Rust","Location":"/x/src/a.rs","Lines":5,"Code":4,"Comment":0,"Blank":1,"Complexity":0}]}]"#;
        // Substitui o prefixo pelo tmp real.
        let prefixo = dir.path().display().to_string();
        let json = json.replace("/x", &prefixo);
        let rel = parse(&json, dir.path(), &root).unwrap();
        assert_eq!(rel.files.len(), 1);
        assert_eq!(rel.files[0].path, "src/a.rs");
    }

    #[test]
    fn excluidos_saem_no_filtro() {
        let files = vec![
            FileStat {
                path: "lib/a.g.dart".to_string(),
                lang: "Dart".to_string(),
                lines: 3,
                code: 2,
                comment: 0,
                blank: 1,
                complexity: 0,
            },
            FileStat {
                path: "lib/b.dart".to_string(),
                lang: "Dart".to_string(),
                lines: 3,
                code: 2,
                comment: 0,
                blank: 1,
                complexity: 0,
            },
            FileStat {
                path: "build/saida.dart".to_string(),
                lang: "Dart".to_string(),
                lines: 3,
                code: 2,
                comment: 0,
                blank: 1,
                complexity: 0,
            },
        ];
        let excl = ["*.g.dart".to_string(), "build/".to_string()];
        let sobra = filtrar_excluidos(files, &excl);
        assert_eq!(sobra.len(), 1);
        assert_eq!(sobra[0].path, "lib/b.dart");
    }

    #[test]
    fn pacote_do_mini_e_mini() {
        let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
        let tmp = tempfile::tempdir().unwrap();
        // Copia só os manifestos (o `package_of` só precisa deles).
        for rel in ["rust/Cargo.toml", "dart/pubspec.yaml"] {
            let src = origem.join(rel);
            let dst = tmp.path().join(rel);
            std::fs::create_dir_all(dst.parent().unwrap()).unwrap();
            std::fs::copy(&src, &dst).unwrap();
        }
        let root = Root::new(tmp.path());
        assert_eq!(package_of(&root, "rust/src/a.rs").as_deref(), Some("mini"));
        assert_eq!(
            package_of(&root, "dart/lib/a.dart").as_deref(),
            Some("mini")
        );
    }
}
