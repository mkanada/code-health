//! Extração de unidades Dart (tabela montada do `node-types.json` do
//! `tree-sitter-dart 0.3.0`, conferida no § tarefa 2 das notas do P10).
//!
//! | Tipo | Nós |
//! |---|---|
//! | Função | `function_declaration`, `local_function_declaration` |
//! | Método | `method_declaration` |
//! | Closure | `function_expression` |
//! | Blocos | `if_statement`, `switch_statement`, `switch_expression`, |
//! | | `for_statement`, `while_statement`, `do_statement` |
//!
//! Assinatura e corpo são **irmãos** (`function_signature`/`method_signature`
//! + `function_body`).
//!
//! O corpo sai do campo `body` (ou do filho `function_body`).
//!
//! Comentários: `comment`, `block_comment`, `documentation_comment`,
//! `documentation_block_comment`.
//!
//! Construtor `const` sem corpo (`constant_constructor_signature` direto no
//! `member_declaration`) não vira unidade: sem corpo não há o que
//! normalizar.

use crate::units::{Bruta, UnitKind};

fn classifica(kind: &str) -> Option<UnitKind> {
    match kind {
        "function_declaration" | "local_function_declaration" => Some(UnitKind::Function),
        "method_declaration" => Some(UnitKind::Method),
        "function_expression" => Some(UnitKind::Closure),
        "if_statement" | "switch_statement" | "switch_expression" | "for_statement"
        | "while_statement" | "do_statement" => Some(UnitKind::Block),
        _ => None,
    }
}

fn eh_comentario(kind: &str) -> bool {
    matches!(
        kind,
        "comment" | "block_comment" | "documentation_comment" | "documentation_block_comment"
    )
}

/// Ancestral que dá o `Tipo` do `Tipo.metodo`.
fn eh_tipo(kind: &str) -> bool {
    matches!(
        kind,
        "class_declaration"
            | "enum_declaration"
            | "mixin_declaration"
            | "extension_declaration"
            | "extension_type_declaration"
    )
}

/// Extrai as brutas de um arquivo Dart (puro; `finalizar` completa).
pub(crate) fn brutas(raiz: &tree_sitter::Node<'_>, texto: &str) -> Vec<Bruta> {
    let mut saida = Vec::new();
    // Pilha: (nó, nome do tipo mais próximo).
    let mut pilha: Vec<(tree_sitter::Node<'_>, Option<String>)> = vec![(*raiz, None)];
    while let Some((no, tipo)) = pilha.pop() {
        let tipo_filho = if eh_tipo(no.kind()) {
            nome_do_tipo(&no, texto).or(tipo)
        } else {
            tipo
        };
        // Subárvore com ERROR/MISSING: pula a unidade (o arquivo já conta
        // como "com erro"); a descida continua para as unidades limpas.
        if let Some(kind) = classifica(no.kind())
            && !no.has_error()
        {
            let nome = nome_de(&no, texto, kind, tipo_filho.as_deref());
            // Bloco = o nó inteiro (condição + ramos); sem assinatura.
            let corpo = if kind == UnitKind::Block {
                Some(no)
            } else {
                corpo_de(&no)
            };
            if let Some(corpo) = corpo {
                let unidade = monta_bruta(&no, texto, kind, nome, corpo);
                saida.push(unidade);
            }
        }
        let mut cursor = no.walk();
        for filho in no.children(&mut cursor) {
            pilha.push((filho, tipo_filho.clone()));
        }
    }
    saida
}

fn nome_do_tipo(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String> {
    let nome = no.child_by_field_name("name")?;
    Some(texto[nome.start_byte()..nome.end_byte()].to_string())
}

/// Nome da unidade (`Tipo.metodo` para método com tipo por perto).
fn nome_de(
    no: &tree_sitter::Node<'_>,
    texto: &str,
    kind: UnitKind,
    tipo: Option<&str>,
) -> Option<String> {
    match kind {
        UnitKind::Closure | UnitKind::Block => None,
        UnitKind::Function => assinatura_interna(no).and_then(|s| nome_simples(&s, texto)),
        UnitKind::Method => {
            let interna = assinatura_interna(no)?;
            let base = nome_metodo(&interna, texto)?;
            Some(match tipo {
                Some(t) if !base.starts_with(&format!("{t}.")) && base != t => {
                    format!("{t}.{base}")
                }
                _ => base,
            })
        }
    }
}

/// A assinatura interna: `function_signature` (função) ou o conteúdo do
/// `method_signature` (método).
fn assinatura_interna<'a>(no: &tree_sitter::Node<'a>) -> Option<tree_sitter::Node<'a>> {
    // `function_declaration`/`local`: `function_signature` filho.
    // `method_declaration`: `method_signature` filho; o nome está dentro dela.
    let mut cursor = no.walk();
    for filho in no.children(&mut cursor) {
        match filho.kind() {
            "function_signature" => return Some(filho),
            "method_signature" => return Some(filho),
            _ => {}
        }
    }
    // `function_expression` não tem nome (closure).
    None
}

/// Nome simples de uma assinatura (`function_signature` etc.).
fn nome_simples(sig: &tree_sitter::Node<'_>, texto: &str) -> Option<String> {
    if let Some(nome) = sig.child_by_field_name("name") {
        return Some(texto[nome.start_byte()..nome.end_byte()].to_string());
    }
    None
}

/// Nome de método: `function_signature`/`getter`/`setter`/`constructor` dão o
/// `name`; `operator_signature` dá o operador; `factory` pode ter dois nomes
/// (`Modelo.fromJson`).
fn nome_metodo(sig: &tree_sitter::Node<'_>, texto: &str) -> Option<String> {
    // Direto (construtor sem `method_signature`? não acontece; por segurança).
    if sig.kind() != "method_signature" {
        return nome_simples(sig, texto);
    }
    let mut cursor = sig.walk();
    for filho in sig.children(&mut cursor) {
        match filho.kind() {
            "function_signature"
            | "getter_signature"
            | "setter_signature"
            | "constructor_signature"
            | "constant_constructor_signature" => {
                return nome_simples(&filho, texto);
            }
            "operator_signature" => {
                if let Some(op) = filho.child_by_field_name("operator") {
                    return Some(texto[op.start_byte()..op.end_byte()].to_string());
                }
                return None;
            }
            "factory_constructor_signature" | "redirecting_factory_constructor_signature" => {
                // O `.` entre os nomes também carrega o campo `name`
                // (anônimo); só identificadores interessam.
                let mut cursor_nomes = filho.walk();
                let nomes: Vec<String> = filho
                    .children_by_field_name("name", &mut cursor_nomes)
                    .filter(|n| n.kind() == "identifier")
                    .map(|n| texto[n.start_byte()..n.end_byte()].to_string())
                    .collect();
                if nomes.is_empty() {
                    return None;
                }
                return Some(nomes.join("."));
            }
            "primary_constructor_body_signature" => return None,
            _ => {}
        }
    }
    None
}

/// Corpo da unidade (`body:` ou o filho `function_body`).
fn corpo_de<'a>(no: &tree_sitter::Node<'a>) -> Option<tree_sitter::Node<'a>> {
    if let Some(corpo) = no.child_by_field_name("body") {
        return Some(corpo);
    }
    let mut cursor = no.walk();
    no.children(&mut cursor)
        .find(|filho| filho.kind() == "function_body" || filho.kind() == "function_expression_body")
}

fn monta_bruta(
    no: &tree_sitter::Node<'_>,
    texto: &str,
    kind: UnitKind,
    name: Option<String>,
    corpo: tree_sitter::Node<'_>,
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
    Bruta {
        kind,
        name,
        start_byte: no.start_byte(),
        end_byte: no.end_byte(),
        body_start: corpo.start_byte(),
        ast_nodes,
        normalized: crate::units::normalizar_folhas(&corpo, texto, eh_comentario),
        em_teste: false, // Dart marca teste pelo caminho (ver `finalizar`)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(texto: &str) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        let lang: tree_sitter::Language = tree_sitter_dart::LANGUAGE.into();
        parser.set_language(&lang).unwrap();
        parser.parse(texto, None).unwrap()
    }

    #[test]
    fn funcao_livre_com_nome() {
        let src = "Map<String, String> parseLines(String texto) {\n  return {};\n}\n";
        let arvore = parse(src);
        assert!(!arvore.root_node().has_error());
        let lista = brutas(&arvore.root_node(), src);
        let funcoes: Vec<_> = lista
            .iter()
            .filter(|b| b.kind == UnitKind::Function)
            .collect();
        assert_eq!(funcoes.len(), 1);
        assert_eq!(funcoes[0].name.as_deref(), Some("parseLines"));
    }

    #[test]
    fn metodo_com_classe_operador_e_fabrica() {
        let src = "class Modelo {\n  Modelo copyWith() => Modelo();\n  bool operator ==(Object o) => true;\n  factory Modelo.fromJson(Map m) => Modelo();\n}\n";
        let arvore = parse(src);
        assert!(!arvore.root_node().has_error());
        let lista = brutas(&arvore.root_node(), src);
        let mut nomes: Vec<_> = lista
            .iter()
            .filter(|b| b.kind == UnitKind::Method)
            .filter_map(|b| b.name.clone())
            .collect();
        nomes.sort();
        assert_eq!(
            nomes,
            vec!["Modelo.==", "Modelo.copyWith", "Modelo.fromJson"]
        );
    }

    #[test]
    fn blocos_e_closure() {
        let src = "int f(List<int> v) {\n  var g = (int x) => x + 1;\n  if (v.isEmpty) {\n    return 0;\n  }\n  while (v.length > 1) {\n    v.removeLast();\n  }\n  return g(1);\n}\n";
        let arvore = parse(src);
        assert!(!arvore.root_node().has_error());
        let lista = brutas(&arvore.root_node(), src);
        let tipos: Vec<UnitKind> = lista.iter().map(|b| b.kind).collect();
        assert!(tipos.contains(&UnitKind::Function));
        assert!(tipos.contains(&UnitKind::Closure));
        assert_eq!(tipos.iter().filter(|t| **t == UnitKind::Block).count(), 2);
    }

    #[test]
    fn construtor_const_sem_corpo_nao_vira_unidade() {
        let src =
            "class Modelo {\n  const Modelo({required this.nome});\n  final String nome;\n}\n";
        let arvore = parse(src);
        assert!(!arvore.root_node().has_error());
        let lista = brutas(&arvore.root_node(), src);
        assert!(lista.is_empty(), "só há o construtor sem corpo: {lista:?}");
    }
}
