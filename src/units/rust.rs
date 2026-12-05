//! Extração de unidades Rust (tabela montada do `node-types.json` do
//! `tree-sitter-rust 0.24.2`, conferida no § tarefa 2 das notas do P10).
//!
//! | Tipo | Nós |
//! |---|---|
//! | Função/método | `function_item` (método quando dentro de `impl_item`) |
//! | Closure | `closure_expression` |
//! | Blocos | `if_expression`, `match_expression`, `for_expression`, `while_expression`, `loop_expression` |
//!
//! Comentários: `line_comment`, `block_comment` (o `doc_comment` é filho do
//! `line_comment` e sai junto).

use crate::units::{Bruta, UnitKind};

/// Nós que viram unidade e o tipo de cada um.
fn classifica(kind: &str) -> Option<UnitKind> {
    match kind {
        "function_item" => Some(UnitKind::Function), // método se em `impl`
        "closure_expression" => Some(UnitKind::Closure),
        "if_expression" | "match_expression" | "for_expression" | "while_expression"
        | "loop_expression" => Some(UnitKind::Block),
        _ => None,
    }
}

fn eh_comentario(kind: &str) -> bool {
    matches!(kind, "line_comment" | "block_comment" | "doc_comment")
}

/// Extrai as brutas de um arquivo Rust (puro; `finalizar` completa).
pub(crate) fn brutas(raiz: &tree_sitter::Node<'_>, texto: &str) -> Vec<Bruta> {
    let mut saida = Vec::new();
    // Pilha: (nó, tipo do `impl` mais próximo, dentro de `mod #[cfg(test)]`).
    let mut pilha: Vec<(tree_sitter::Node<'_>, Option<String>, bool)> = vec![(*raiz, None, false)];
    while let Some((no, tipo_impl, em_teste)) = pilha.pop() {
        let (tipo_impl_filho, em_teste_filho) = atualiza_contexto(&no, texto, tipo_impl, em_teste);
        // Subárvore com ERROR/MISSING: pula a unidade (o arquivo já conta
        // como "com erro"); a descida continua para as unidades limpas.
        if let Some(mut tipo) = classifica(no.kind())
            && !no.has_error()
        {
            // Método = `function_item` dentro de `impl`.
            let mut nome = nome_de(&no, texto);
            if tipo == UnitKind::Function && tipo_impl_filho.is_some() {
                tipo = UnitKind::Method;
                if let Some(n) = nome {
                    nome = Some(format!("{}.{}", tipo_impl_filho.clone().unwrap(), n));
                }
            }
            // Bloco = o nó inteiro (condição + ramos); sem assinatura.
            // Função/closure sem corpo não há o que normalizar (ex.: `extern`).
            let corpo = if tipo == UnitKind::Block {
                Some(no)
            } else {
                corpo_de(&no)
            };
            if let Some(corpo) = corpo {
                let unidade = monta_bruta(&no, texto, tipo, nome, corpo, em_teste_filho);
                saida.push(unidade);
            }
        }
        let mut cursor = no.walk();
        for filho in no.children(&mut cursor) {
            pilha.push((filho, tipo_impl_filho.clone(), em_teste_filho));
        }
    }
    saida
}

/// Ajusta `(tipo do impl, em_teste)` ao descer um nível.
fn atualiza_contexto(
    no: &tree_sitter::Node<'_>,
    texto: &str,
    tipo_impl: Option<String>,
    em_teste: bool,
) -> (Option<String>, bool) {
    let tipo = match no.kind() {
        "impl_item" => no
            .child_by_field_name("type")
            .map(|t| texto[t.start_byte()..t.end_byte()].to_string())
            .or(tipo_impl),
        _ => tipo_impl,
    };
    let teste = em_teste || (no.kind() == "mod_item" && tem_cfg_test(no, texto));
    (tipo, teste)
}

/// `mod m` tem `#[cfg(test)]`: o atributo é **irmão** anterior do `mod_item`
/// (`attribute_item` + `mod_item` lado a lado); varre os irmãos para trás
/// enquanto forem `attribute_item`.
fn tem_cfg_test(mod_item: &tree_sitter::Node<'_>, texto: &str) -> bool {
    let mut atual = mod_item.prev_sibling();
    while let Some(ir) = atual {
        if ir.kind() != "attribute_item" {
            break;
        }
        if texto[ir.start_byte()..ir.end_byte()].contains("cfg(test)") {
            return true;
        }
        atual = ir.prev_sibling();
    }
    false
}

/// Identificador da função (`name:`).
fn nome_de(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String> {
    let nome = no.child_by_field_name("name")?;
    if nome.kind() != "identifier" {
        return None;
    }
    Some(texto[nome.start_byte()..nome.end_byte()].to_string())
}

/// Corpo da unidade (`body:`).
fn corpo_de<'a>(no: &tree_sitter::Node<'a>) -> Option<tree_sitter::Node<'a>> {
    no.child_by_field_name("body")
}

fn monta_bruta(
    no: &tree_sitter::Node<'_>,
    texto: &str,
    kind: UnitKind,
    name: Option<String>,
    corpo: tree_sitter::Node<'_>,
    em_teste: bool,
) -> Bruta {
    let mut ast_nodes = 0u32;
    let mut pilha = vec![*no];
    while let Some(n) = pilha.pop() {
        if n.is_named() {
            ast_nodes += 1;
        }
        let mut cursor = n.walk();
        for filho in n.children(&mut cursor) {
            pilha.push(filho);
        }
    }
    // Closures/blocos sem nome ficam `None` (o relatório nomeia pelo pai).
    Bruta {
        kind,
        name,
        start_byte: no.start_byte(),
        end_byte: no.end_byte(),
        body_start: corpo.start_byte(),
        ast_nodes,
        normalized: crate::units::normalizar_folhas(&corpo, texto, eh_comentario),
        em_teste,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(texto: &str) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
        parser.set_language(&lang).unwrap();
        parser.parse(texto, None).unwrap()
    }

    #[test]
    fn funcao_com_nome_e_corpo() {
        let src = "/// Soma.\npub fn soma(a: i32, b: i32) -> i32 {\n  a + b\n}\n";
        let arvore = parse(src);
        let lista = brutas(&arvore.root_node(), src);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].kind, UnitKind::Function);
        assert_eq!(lista[0].name.as_deref(), Some("soma"));
        assert!(!lista[0].em_teste);
    }

    #[test]
    fn metodo_leva_tipo_do_impl() {
        let src = "struct Ponto;\nimpl Ponto {\n  fn x(&self) -> i32 {\n    self.0\n  }\n}\n";
        let arvore = parse(src);
        let lista = brutas(&arvore.root_node(), src);
        let metodos: Vec<_> = lista
            .iter()
            .filter(|b| b.kind == UnitKind::Method)
            .collect();
        assert_eq!(metodos.len(), 1);
        assert_eq!(metodos[0].name.as_deref(), Some("Ponto.x"));
    }

    #[test]
    fn blocos_e_closure_classificam() {
        let src = "fn f(v: Vec<i32>) -> i32 {\n  let g = |x: i32| x + 1;\n  if v.is_empty() {\n    0\n  } else {\n    match v.len() {\n      1 => g(1),\n      _ => loop {\n        break 2;\n      },\n    }\n  }\n}\n";
        let arvore = parse(src);
        let lista = brutas(&arvore.root_node(), src);
        let tipos: Vec<UnitKind> = lista.iter().map(|b| b.kind).collect();
        assert!(tipos.contains(&UnitKind::Function));
        assert!(tipos.contains(&UnitKind::Closure));
        assert!(tipos.contains(&UnitKind::Block));
        // `if`, `match` e `loop`: 3 blocos (o `if` externo conta 1).
        assert_eq!(tipos.iter().filter(|t| **t == UnitKind::Block).count(), 3);
    }

    #[test]
    fn mod_cfg_test_marca() {
        let src = "#[cfg(test)]\nmod testes {\n  fn ajuda() -> i32 {\n    1\n  }\n}\n";
        let arvore = parse(src);
        let lista = brutas(&arvore.root_node(), src);
        assert_eq!(lista.len(), 1);
        assert!(lista[0].em_teste);
    }
}
