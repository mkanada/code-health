# P10 — Extração de unidades com tree-sitter (Rust e Dart)

## Objetivo

Extrair funções, métodos, closures grandes e blocos (`if`, `match`/`switch`, laços) de
`.rs` e `.dart`, normalizar, calcular o hash e guardar na tabela `units`. A extração é
incremental (só arquivos alterados). `largest_units kind=function` passa a funcionar.
Esta é a base da duplicação semântica (P11–P13).

## Dependências

```toml
tree-sitter = "0.27"
tree-sitter-rust = "0.24"
tree-sitter-dart = "0.3"          # testar
tree-sitter-dart-orchard = "0.7"  # testar
rayon = "1"
```

As duas gramáticas Dart entram neste passo **para comparar** (tarefa 1). A perdedora
sai do `Cargo.toml` no fim do passo. Confira a compatibilidade de ABI: cada gramática
declara a versão do `tree-sitter` com que funciona (`LANGUAGE`/`language()` e o
`tree-sitter-language`); se uma não carregar com o `tree-sitter` 0.27, anote e use a que
carrega.

## Tarefa 1 — Escolher a gramática Dart

Comando de depuração `code-health report parse-stats --lang dart [--grammar
dart|orchard]`: para cada `.dart` (respeitando `.gitignore` e `general.exclude`),
analisa e conta arquivos com `root.has_error()`, nós `ERROR`/`MISSING` e o tempo total.
Rode no `zywny-aprendizado` e no `zywny-comum` com as duas gramáticas e escolha a de
menor taxa de erro (empate: a mais rápida). Registre a tabela nas notas.

## Tarefa 2 — Os tipos de nó

Para cada gramática escolhida, abra o `node-types.json` (no pacote do crate, em
`src/node-types.json`) e monte a tabela de nós de unidade **a partir dele**, não de
memória. Ponto de partida a conferir:

| Linguagem | Função/método | Closure | Blocos |
|---|---|---|---|
| Rust | `function_item` (inclui métodos em `impl`) | `closure_expression` | `if_expression`, `match_expression`, `for_expression`, `while_expression`, `loop_expression` |
| Dart | o nó da declaração de função/método com corpo (no tree-sitter-dart a assinatura e o corpo podem ser **irmãos**: `function_signature`/`method_signature` + `function_body`; junte os dois) | `function_expression` | `if_statement`, `switch_statement`/`switch_expression`, `for_statement`, `while_statement`, `do_statement` |

Escreva a tabela final num módulo por linguagem (`src/units/rust.rs`, `src/units/dart.rs`)
e nas notas.

## Unidade

```rust
pub struct Unit {
    pub lang: Lang, pub kind: UnitKind /* Function | Method | Closure | Block */,
    pub path: String, pub name: Option<String>, pub signature: Option<String>,
    pub start_line: u32, pub end_line: u32, pub loc: u32, /* linhas não vazias e não só comentário */
    pub ast_nodes: u32, /* nós nomeados da subárvore */
    pub normalized: String, pub hash: String /* blake3 hex do normalized */,
    pub parent: Option<usize> /* índice da unidade que contém esta, no mesmo arquivo */,
}
```

- **Nome:** o identificador da função/método; para método, `Tipo.metodo` (o `impl`/classe
  mais próximo). Closures e blocos: `None` (o relatório mostra `<closure em fn_x>` /
  `<if em fn_x>`).
- **Assinatura:** o texto do início da unidade até o começo do corpo, em uma linha,
  espaços colapsados, no máximo 160 caracteres.
- **Normalização** (o que vai para o hash e para o vetor): o texto do **corpo**
  (sem a assinatura), sem comentários (nós `line_comment`, `block_comment`, `comment`,
  `documentation_comment` — confira os nomes), com espaços em branco colapsados em um
  espaço e linhas vazias removidas. Identificadores e literais **ficam** (o modelo de
  embedding usa os nomes; não renomeie variáveis).
- **Mínimos:** descarte função/método/closure com `ast_nodes < semantic.min_nodes_function`
  e bloco com `< semantic.min_nodes_block`.
- **Nomes excluídos:** unidades cujo nome (sem o tipo) está em `semantic.excluded_names`
  são marcadas `excluded` (ficam na tabela, para o `largest_units`, mas não vão ao
  embedding).
- **Testes:** com `semantic.skip_tests`, arquivos em `test/`, `tests/`, `*_test.dart`,
  `*_test.rs` e módulos `#[cfg(test)]` são extraídos com a marca `test` e não vão ao
  embedding.
- Arquivo com erro de parse: extraia mesmo assim as unidades cujas subárvores **não**
  contêm `ERROR`; conte o arquivo como "com erro".

## Incremental

Tabela `file_hashes` (P08): para cada arquivo, o blake3 do conteúdo. Na extração:
arquivo com o mesmo hash → mantém as unidades; mudou → apaga as linhas de `units`
daquele `path` e insere as novas; sumiu → apaga. Paralelo com rayon (parse por
arquivo), gravação numa transação só. Função pública:

```rust
pub fn refresh_units(root: &Root, cfg: &Config, store: &Store) -> Result<ExtractStats>
// ExtractStats { files_seen, files_parsed, files_with_errors, units, elapsed }
```

## `largest_units kind=function`

Funções e métodos (sem closures e blocos), por `loc` desc:
`N. caminho:linha  Tipo.metodo  loc  nós  [teste]`. Para Dart, se houver métricas do
dart_code_linter (P07) para a mesma função (mesmo arquivo e linha ±2), mostre a
complexidade ciclomática; para Rust, o `value` do clippy `cognitive_complexity`
quando houver. Antes de listar, chama `refresh_units`.

## Snapshot

`snapshot` chama `refresh_units` e grava `fn_max_lines` e `fns_over_limit` (funções com
`loc > limits.new_function_lines`) por `repo` e `lang`.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Tabela de gramáticas Dart nas notas e a escolhida no `Cargo.toml` (a outra removida).
3. **Critério da fase 4 da especificação:** menos de 1% dos arquivos `.dart` e `.rs` com
   erro de parse no `zywny-aprendizado`, no `zywny-comum` e no próprio `code-health`.
   Se a melhor gramática Dart passar de 1%, pare e mostre ao operador a lista dos
   arquivos com erro e o recurso da linguagem que falha.
4. Testes no `mini`: `parse_pairs` (Rust) e `parseLines` (Dart) extraídos com nome,
   assinatura e linhas certas; `big.rs` tem a maior função; o `copyWith` de `model.dart`
   sai marcado `excluded`; comentários não estão no `normalized`; duas funções que só
   diferem em comentários e espaços têm o **mesmo** hash.
5. Teste incremental: segunda chamada sem mudanças tem `files_parsed == 0`; editar um
   arquivo faz `files_parsed == 1`; apagar um arquivo remove as unidades dele.
6. Medição real: tempo da primeira e da segunda extração no `zywny-aprendizado`, número
   de unidades por tipo, e `largest_units kind=function` dentro de 1.000 tokens. Anote.
7. `docs/notas/P10.md`; commit `P10: ...`.
