//! Extração de unidades com tree-sitter (P10).
//!
//! Funções, métodos, closures grandes e blocos (`if`, `match`/`switch`,
//! laços) de `.rs` e `.dart`, normalizados para a duplicação semântica
//! (P11–P13). A extração é incremental: o blake3 do conteúdo decide o que
//! reparsear; o resto fica como está no banco.
//!
//! Gramática Dart: `tree-sitter-dart 0.3` (a `orchard 0.7` perdeu a
//! comparação da tarefa 1 — ver `docs/notas/P10.md` — e saiu do `Cargo.toml`).

pub mod dart;
pub mod rust;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::{collectors::exclude, config::Config, root::Root, store::Store};

/// Linguagem de uma unidade (só Rust e Dart têm extração).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    Dart,
}

impl Lang {
    /// `rust` / `dart` (minúsculo, como vai para o banco).
    pub fn as_str(&self) -> &'static str {
        match self {
            Lang::Rust => "rust",
            Lang::Dart => "dart",
        }
    }

    /// `Rust` / `Dart` (capitalizado, como o `scc` e as métricas por `lang`).
    pub fn display(&self) -> &'static str {
        match self {
            Lang::Rust => "Rust",
            Lang::Dart => "Dart",
        }
    }

    fn de_arquivo(rel: &str) -> Option<Lang> {
        if rel.ends_with(".rs") {
            Some(Lang::Rust)
        } else if rel.ends_with(".dart") {
            Some(Lang::Dart)
        } else {
            None
        }
    }
}

/// Tipo da unidade (a tabela `units` guarda como texto).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Function,
    Method,
    Closure,
    Block,
}

impl UnitKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            UnitKind::Function => "function",
            UnitKind::Method => "method",
            UnitKind::Closure => "closure",
            UnitKind::Block => "block",
        }
    }

    /// Lê o `kind` de volta do banco (o P11 usa ao carregar unidades).
    #[allow(dead_code)]
    fn de_texto(s: &str) -> Option<UnitKind> {
        match s {
            "function" => Some(UnitKind::Function),
            "method" => Some(UnitKind::Method),
            "closure" => Some(UnitKind::Closure),
            "block" => Some(UnitKind::Block),
            _ => None,
        }
    }
}

/// Uma unidade extraída de um arquivo (em memória; o [`Store`] grava).
pub struct Unit {
    pub lang: Lang,
    pub kind: UnitKind,
    /// Relativo à raiz, com `/`.
    pub path: String,
    /// `Tipo.metodo` para método; só o nome para função; `None` para
    /// closure/bloco (o relatório mostra `<closure em fn_x>` / `<if em fn_x>`).
    pub name: Option<String>,
    /// Do início da unidade ao começo do corpo, numa linha, ≤160 caracteres.
    pub signature: Option<String>,
    /// 1-based (bate com clippy/dart_code_linter e com `caminho:linha`).
    pub start_line: u32,
    pub end_line: u32,
    /// Linhas não vazias e não só comentário.
    pub loc: u32,
    /// Nós nomeados da subárvore.
    pub ast_nodes: u32,
    /// Corpo sem comentários, espaços colapsados (vai para o hash e o vetor).
    pub normalized: String,
    /// blake3 hex do `normalized`.
    pub hash: String,
    /// Índice da unidade que contém esta, no mesmo arquivo e na mesma ordem
    /// de extração (leitura: `ORDER BY rowid`).
    pub parent: Option<usize>,
    /// Nome em `semantic.excluded_names` (fica na tabela, não vai ao vetor).
    pub excluded: bool,
    /// Arquivo de teste ou módulo `#[cfg(test)]` (não vai ao vetor).
    pub is_test: bool,
}

/// Estatística de uma rodada de [`refresh_units`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractStats {
    pub files_seen: usize,
    pub files_parsed: usize,
    /// Arquivos cujo `root.has_error()` é true (entre os parseados).
    pub files_with_errors: usize,
    /// Total de linhas em `units` depois da rodada.
    pub units: usize,
    pub elapsed: Duration,
}

/// Um `.rs`/`.dart` achado na varredura.
pub(crate) struct Fonte {
    pub abs: PathBuf,
    pub rel: String,
    pub lang: Lang,
}

/// Lista `.rs` e `.dart` respeitando `.gitignore` (via `ignore`) e
/// `general.exclude`. Pula `.git` e `.code-health` por segurança (o `ignore`
/// já pula ocultos, mas o check é barato).
pub(crate) fn arquivos_fonte(root: &Root, cfg: &Config) -> Vec<Fonte> {
    let mut saida = Vec::new();
    let walker = ignore::WalkBuilder::new(root.path()).build();
    for item in walker.flatten() {
        let caminho = item.path();
        if !caminho.is_file() {
            continue;
        }
        if caminho
            .components()
            .any(|c| c.as_os_str() == ".git" || c.as_os_str() == ".code-health")
        {
            continue;
        }
        let rel = root.rel(caminho);
        if rel.is_empty() {
            continue;
        }
        let Some(lang) = Lang::de_arquivo(&rel) else {
            continue;
        };
        if exclude::excluido_por(&rel, &cfg.general.exclude) {
            continue;
        }
        saida.push(Fonte {
            abs: caminho.to_path_buf(),
            rel,
            lang,
        });
    }
    saida.sort_by(|a, b| a.rel.cmp(&b.rel));
    saida
}

/// Atualiza `units` + `file_hashes`: só reparseia o que mudou de hash (blake3
/// do conteúdo); o que sumiu do disco sai das duas tabelas. Parse em paralelo
/// (rayon); gravação numa transação só.
pub fn refresh_units(root: &Root, cfg: &Config, store: &mut Store) -> anyhow::Result<ExtractStats> {
    let inicio = Instant::now();
    let fontes = arquivos_fonte(root, cfg);
    let vistos: HashMap<String, &Fonte> = fontes.iter().map(|f| (f.rel.clone(), f)).collect();
    let hashes = store.hashes_arquivos()?;

    // O que precisa parsear: hash diferente ou arquivo novo.
    let mut lidos: Vec<(String, Vec<u8>)> = Vec::new();
    for f in &fontes {
        let bytes = match std::fs::read(&f.abs) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!("unidades: sem ler {}: {e:#}", f.rel);
                continue;
            }
        };
        let hash = blake3::hash(&bytes).to_hex().to_string();
        if hashes.get(&f.rel).is_some_and(|h| *h == hash) {
            continue;
        }
        lidos.push((f.rel.clone(), bytes));
    }
    // Parse paralelo por arquivo (um `Parser` por arquivo; é a parte cara).
    let extraidos: Vec<(String, String, FileExtract)> = {
        use rayon::prelude::*;
        lidos
            .par_iter()
            .map(|(rel, bytes)| {
                let fonte = vistos[rel];
                let texto = String::from_utf8_lossy(bytes);
                let extracao = extrair_arquivo(rel, fonte.lang, &texto, cfg);
                let hash = blake3::hash(bytes).to_hex().to_string();
                (rel.clone(), hash, extracao)
            })
            .collect()
    };
    // Monta as trocas (metadados do disco) e grava tudo numa transação.
    let mut trocas = Vec::new();
    let mut com_erro = 0usize;
    for (rel, hash, extracao) in &extraidos {
        if extracao.has_error {
            com_erro += 1;
        }
        let meta = std::fs::metadata(vistos[rel.as_str()].abs.as_path());
        let (mtime, size) = meta
            .map(|m| {
                (
                    m.modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0),
                    m.len() as i64,
                )
            })
            .unwrap_or((0, 0));
        trocas.push(crate::store::TrocaUnidades {
            path: rel.clone(),
            hash: hash.clone(),
            mtime,
            size,
            unidades: extracao.units.iter().map(unidade_gravada).collect(),
        });
    }
    trocas.sort_by(|a, b| a.path.cmp(&b.path));
    let removidos: Vec<String> = hashes
        .keys()
        .filter(|p| !vistos.contains_key(*p))
        .cloned()
        .collect();
    store.gravar_unidades(&trocas, &removidos)?;
    let total = store.contar_unidades()?;
    Ok(ExtractStats {
        files_seen: fontes.len(),
        files_parsed: extraidos.len(),
        files_with_errors: com_erro,
        units: total,
        elapsed: inicio.elapsed(),
    })
}

/// Resultado puro da extração de um arquivo (sem disco nem banco).
struct FileExtract {
    units: Vec<Unit>,
    has_error: bool,
}

/// Extrai as unidades de um texto (puro: sem disco; os testes usam esta).
fn extrair_arquivo(rel: &str, lang: Lang, texto: &str, cfg: &Config) -> FileExtract {
    let mut parser = tree_sitter::Parser::new();
    let idioma: tree_sitter::Language = match lang {
        Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
        Lang::Dart => tree_sitter_dart::LANGUAGE.into(),
    };
    if parser.set_language(&idioma).is_err() {
        tracing::warn!("unidades: gramática {lang:?} incompatível");
        return FileExtract {
            units: Vec::new(),
            has_error: true,
        };
    }
    let Some(arvore) = parser.parse(texto, None) else {
        return FileExtract {
            units: Vec::new(),
            has_error: true,
        };
    };
    let raiz = arvore.root_node();
    let tem_erro = raiz.has_error();
    let brutas = match lang {
        Lang::Rust => rust::brutas(&raiz, texto),
        Lang::Dart => dart::brutas(&raiz, texto),
    };
    let units = finalizar(rel, lang, texto, brutas, cfg);
    FileExtract {
        units,
        has_error: tem_erro,
    }
}

/// Unidade ainda sem normalização (o módulo da linguagem resolveu tipo,
/// nome, corpo e texto normalizado; aqui sai o resto, igual para as duas).
#[derive(Debug)]
pub(crate) struct Bruta {
    pub kind: UnitKind,
    pub name: Option<String>,
    pub start_byte: usize,
    pub end_byte: usize,
    pub body_start: usize,
    pub ast_nodes: u32,
    /// Corpo em tokens separados por um espaço (comentários fora).
    pub normalized: String,
    /// Dentro de `mod ... #[cfg(test)]` (só Rust preenche).
    pub em_teste: bool,
}

impl Bruta {
    fn start_line(&self, texto: &str) -> u32 {
        (texto[..self.start_byte].matches('\n').count() + 1) as u32
    }

    fn end_line(&self, texto: &str) -> u32 {
        (texto[..self.end_byte].matches('\n').count() + 1) as u32
    }
}

/// Vira `Bruta` em `Unit`: mínimos, assinatura, normalização, hash, marcas e
/// pai. Ordem de saída: `(start_byte, end_byte desc)` — a mesma da gravação
/// (o `parent` é índice nesta ordem).
fn finalizar(rel: &str, lang: Lang, texto: &str, brutas: Vec<Bruta>, cfg: &Config) -> Vec<Unit> {
    let mut brutas = brutas;
    // Mínimos do config (passo: função/método/closure vs bloco).
    brutas.retain(|b| {
        let minimo = match b.kind {
            UnitKind::Block => cfg.semantic.min_nodes_block as u32,
            _ => cfg.semantic.min_nodes_function as u32,
        };
        b.ast_nodes >= minimo
    });
    brutas.sort_by(|a, b| {
        a.start_byte
            .cmp(&b.start_byte)
            .then(b.end_byte.cmp(&a.end_byte))
    });
    // Pai: a menor unidade que contém esta (índice na ordem final).
    let mut pais: Vec<Option<usize>> = vec![None; brutas.len()];
    for (i, b) in brutas.iter().enumerate() {
        let mut melhor: Option<(usize, usize)> = None; // (tamanho, índice)
        for (j, outra) in brutas.iter().enumerate() {
            if i == j {
                continue;
            }
            if outra.start_byte <= b.start_byte
                && outra.end_byte >= b.end_byte
                && (outra.start_byte < b.start_byte || outra.end_byte > b.end_byte)
            {
                let tamanho = outra.end_byte - outra.start_byte;
                if melhor.is_none_or(|(t, _)| tamanho < t) {
                    melhor = Some((tamanho, j));
                }
            }
        }
        pais[i] = melhor.map(|(_, j)| j);
    }
    let arquivo_e_teste = caminho_e_teste(rel);
    brutas
        .into_iter()
        .enumerate()
        .map(|(i, b)| {
            let nome_base = b.name.as_deref().and_then(|n| n.rsplit('.').next());
            let excluded =
                nome_base.is_some_and(|n| cfg.semantic.excluded_names.iter().any(|x| x == n));
            let hash = blake3::hash(b.normalized.as_bytes()).to_hex().to_string();
            let assinatura = assinatura_de(texto, b.start_byte, b.body_start);
            let (start_line, end_line) = (b.start_line(texto), b.end_line(texto));
            let loc = conta_loc(&texto[b.start_byte..b.end_byte]);
            Unit {
                lang,
                kind: b.kind,
                path: rel.to_string(),
                name: b.name,
                signature: assinatura,
                start_line,
                end_line,
                loc,
                ast_nodes: b.ast_nodes,
                normalized: b.normalized,
                hash,
                parent: pais[i],
                excluded,
                is_test: arquivo_e_teste || b.em_teste,
            }
        })
        .collect()
}

/// Assinatura: do início da unidade ao corpo, numa linha, colapsada, ≤160.
fn assinatura_de(texto: &str, inicio: usize, corpo: usize) -> Option<String> {
    if corpo <= inicio {
        return None;
    }
    let bruta = texto[inicio..corpo]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if bruta.is_empty() {
        return None;
    }
    let mut saida = String::new();
    for c in bruta.chars().take(160) {
        saida.push(c);
    }
    Some(saida)
}

/// Folhas da subárvore (nós sem filhos) fora de comentários, unidas com um
/// espaço (ordem do fonte). É o que vai para o hash e o vetor: comentários
/// somem e `a+b` vira `a + b` como `a + b` (critério 4).
pub(crate) fn normalizar_folhas(
    corpo: &tree_sitter::Node<'_>,
    texto: &str,
    eh_comentario: fn(&str) -> bool,
) -> String {
    let mut toks: Vec<&str> = Vec::new();
    // Pilha de (nó, em_comentário); filhos empilhados ao contrário para
    // sair na ordem do fonte.
    let mut pilha = vec![(*corpo, false)];
    while let Some((n, em_coment)) = pilha.pop() {
        let em_coment = em_coment || eh_comentario(n.kind());
        if n.child_count() == 0 {
            if !em_coment {
                let t = &texto[n.start_byte()..n.end_byte()];
                if !t.is_empty() {
                    toks.push(t);
                }
            }
        } else {
            let mut cursor = n.walk();
            let mut filhos: Vec<_> = n.children(&mut cursor).collect();
            filhos.reverse();
            for f in filhos {
                pilha.push((f, em_coment));
            }
        }
    }
    toks.join(" ")
}

/// Linhas não vazias e não só comentário (`//`, `/*`, `*`, `*/`).
fn conta_loc(texto: &str) -> u32 {
    let mut n = 0u32;
    let mut em_bloco = false;
    for linha in texto.lines() {
        let tira = linha.trim();
        if tira.is_empty() {
            continue;
        }
        if em_bloco {
            if tira.contains("*/") {
                em_bloco = false;
                // Sobra código depois do `*/`? Raro; conta se houver.
                let depois = tira.split("*/").last().unwrap_or("").trim();
                if !depois.is_empty() && !depois.starts_with("//") {
                    n += 1;
                }
            }
            continue;
        }
        if tira.starts_with("//") {
            continue;
        }
        if tira.starts_with("/*") {
            if !(tira.contains("*/") && tira.find("/*") < tira.find("*/")) {
                em_bloco = true;
            }
            continue;
        }
        if tira.starts_with('*') || tira.starts_with("*/") {
            continue;
        }
        n += 1;
    }
    n
}

/// `test/`, `tests/` ou `*_test.{dart,rs}` (qualquer nível).
fn caminho_e_teste(rel: &str) -> bool {
    let partes: Vec<&str> = rel.split('/').collect();
    if partes.iter().any(|p| *p == "test" || *p == "tests") {
        return true;
    }
    let base = partes.last().unwrap_or(&"");
    let sem_ext = base
        .strip_suffix(".dart")
        .or_else(|| base.strip_suffix(".rs"))
        .unwrap_or(base);
    sem_ext.ends_with("_test")
}

/// Conta `ERROR`/`MISSING` na subárvore (para o `parse-stats`).
fn conta_ruins(raiz: tree_sitter::Node<'_>) -> usize {
    let mut n = 0usize;
    let mut pilha = vec![raiz];
    while let Some(no) = pilha.pop() {
        if no.is_error() || no.is_missing() {
            n += 1;
        }
        let mut cursor = no.walk();
        for filho in no.children(&mut cursor) {
            pilha.push(filho);
        }
    }
    n
}

/// Estatística de parse para o `report parse-stats` (depuração, tarefa 1).
pub struct ParseStats {
    pub lang: Lang,
    pub gramatica: &'static str,
    pub arquivos: usize,
    pub com_erro: usize,
    pub nos_ruins: usize,
    pub elapsed: Duration,
    /// `(caminho, nós ERROR/MISSING)` dos arquivos com erro, ordenados.
    pub erros: Vec<(String, usize)>,
}

/// Parseia cada `.rs`/`.dart` (respeitando `.gitignore` e `general.exclude`)
/// e conta arquivos com `root.has_error()` + nós `ERROR`/`MISSING`.
pub fn parse_stats(root: &Root, cfg: &Config, lang: Lang) -> ParseStats {
    let inicio = Instant::now();
    let gramatica = match lang {
        Lang::Rust => "tree-sitter-rust 0.24.2",
        Lang::Dart => "tree-sitter-dart 0.3.0",
    };
    let mut arquivos = 0usize;
    let mut com_erro = 0usize;
    let mut nos_ruins = 0usize;
    let mut erros = Vec::new();
    for fonte in arquivos_fonte(root, cfg) {
        if fonte.lang != lang {
            continue;
        }
        let Ok(bytes) = std::fs::read(&fonte.abs) else {
            continue;
        };
        arquivos += 1;
        let mut parser = tree_sitter::Parser::new();
        let idioma: tree_sitter::Language = match lang {
            Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
            Lang::Dart => tree_sitter_dart::LANGUAGE.into(),
        };
        if parser.set_language(&idioma).is_err() {
            com_erro += 1;
            erros.push((fonte.rel, 0));
            continue;
        }
        let texto = String::from_utf8_lossy(&bytes);
        let Some(arvore) = parser.parse(texto.as_bytes(), None) else {
            com_erro += 1;
            erros.push((fonte.rel, 0));
            continue;
        };
        let ruins = conta_ruins(arvore.root_node());
        nos_ruins += ruins;
        if arvore.root_node().has_error() {
            com_erro += 1;
            erros.push((fonte.rel, ruins));
        }
    }
    erros.sort();
    ParseStats {
        lang,
        gramatica,
        arquivos,
        com_erro,
        nos_ruins,
        elapsed: inicio.elapsed(),
        erros,
    }
}

/// Converte [`Unit`] para a linha do banco.
fn unidade_gravada(u: &Unit) -> crate::store::UnidadeGravada {
    crate::store::UnidadeGravada {
        hash: u.hash.clone(),
        lang: u.lang.as_str().to_string(),
        path: u.path.clone(),
        name: u.name.clone(),
        kind: u.kind.as_str().to_string(),
        start_line: u.start_line as i64,
        end_line: u.end_line as i64,
        loc: u.loc as i64,
        ast_nodes: u.ast_nodes as i64,
        signature: u.signature.clone(),
        normalized: u.normalized.clone(),
        parent: u.parent.map(|p| p as i64),
        excluded: u.excluded,
        is_test: u.is_test,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminho_de_teste() {
        assert!(caminho_e_teste("test/a_test.dart"));
        assert!(caminho_e_teste("tests/a.rs"));
        assert!(caminho_e_teste("lib/a_test.dart"));
        assert!(caminho_e_teste("rust/src/parser_test.rs"));
        assert!(!caminho_e_teste("lib/a.dart"));
        assert!(!caminho_e_teste("contest/lib.rs"));
    }

    #[test]
    fn loc_pula_branco_e_comentario() {
        let texto = "fn f() {\n  // oi\n\n  /* bloco\n  continua */\n  let x = 1;\n  /// doc\n}";
        // `fn`, `let` e `}`; o resto é vazio ou comentário.
        assert_eq!(conta_loc(texto), 3);
    }

    #[test]
    fn assinatura_colapsa_e_corta() {
        let texto = "pub fn f(\n  a: i32,\n) { corpo }";
        let s = assinatura_de(texto, 0, texto.find('{').unwrap()).unwrap();
        assert_eq!(s, "pub fn f( a: i32, )");
        let longa = "x".repeat(200);
        let s2 = assinatura_de(&longa, 0, longa.len()).unwrap();
        assert_eq!(s2.len(), 160);
    }

    #[test]
    fn folhas_unem_tokens_e_pulam_comentario() {
        let src = "fn f() -> i32 {\n  // dobra\n  1+2\n}\n";
        let mut parser = tree_sitter::Parser::new();
        let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
        parser.set_language(&lang).unwrap();
        let arvore = parser.parse(src, None).unwrap();
        // `function_item` > `body` (`block`).
        let funcao = arvore.root_node().named_child(0).expect("function_item");
        let corpo = funcao.child_by_field_name("body").expect("body");
        let n = normalizar_folhas(&corpo, src, |k| {
            matches!(k, "line_comment" | "block_comment" | "doc_comment")
        });
        assert_eq!(n, "{ 1 + 2 }");
    }
}
