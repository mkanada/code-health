# code-health — o plano de implementação

Este diretório é o roteiro para implementar o `code-health`, um servidor MCP local
(e uma linha de comando) que mede a saúde de um repositório Rust e Dart/Flutter. A
especificação está em [`00-especificacao.md`](00-especificacao.md); os passos abaixo a
implementam em ordem. **Cada passo é um arquivo, e cada um só termina quando todos os
critérios de sucesso dele forem verdadeiros.**

## Os passos

| Passo | Arquivo | Entrega | Depende de |
|---|---|---|---|
| P01 | [P01-ambiente.md](P01-ambiente.md) | Ferramentas instaladas, versões e amostras de saída gravadas | — |
| P02 | [P02-esqueleto.md](P02-esqueleto.md) | Crate, CLI (`serve`/`report`/`check`), config, logs, executor de processos, repositório de teste | P01 |
| P03 | [P03-servidor-mcp.md](P03-servidor-mcp.md) | Servidor MCP stdio com `rmcp`, orçamento de tokens, teste ponta a ponta | P02 |
| P04 | [P04-scc-health-summary.md](P04-scc-health-summary.md) | Coletor `scc`, `health_summary` (tamanho e complexidade), `largest_units kind=file` | P03 |
| P05 | [P05-jscpd-duplicates-literal.md](P05-jscpd-duplicates-literal.md) | Coletor `jscpd`, `duplicates_literal`, cache de resultados | P04 |
| P06 | [P06-rust-clippy-shear.md](P06-rust-clippy-shear.md) | Coletores `clippy` e `cargo-shear` | P05 |
| P07 | [P07-dart-analyze-linter.md](P07-dart-analyze-linter.md) | Coletores `dart analyze` e `dart_code_linter`; `dead_code`, `lint_summary` | P06 |
| P08 | [P08-historico-sqlite.md](P08-historico-sqlite.md) | SQLite, `snapshot`, `trend`, variação no `health_summary` | P07 |
| P09 | [P09-git-churn-hotspots.md](P09-git-churn-hotspots.md) | Churn pelo git, `hotspots`, churn no `largest_units` | P08 |
| P10 | [P10-tree-sitter.md](P10-tree-sitter.md) | Extração de unidades Rust e Dart, tabela `units`, `largest_units kind=function` | P08 |
| P11 | [P11-embeddings-ollama.md](P11-embeddings-ollama.md) | Cliente do Ollama, cache de vetores | P10 |
| P12 | [P12-calibracao-semantica.md](P12-calibracao-semantica.md) | Comando `calibrate`, rótulos humanos, limiar e modelo escolhidos | P11 |
| P13 | [P13-clusters-semanticos.md](P13-clusters-semanticos.md) | `duplicates_semantic`, `cluster_detail`, `ignore_cluster` | P12 |
| P14 | [P14-review-changes-check.md](P14-review-changes-check.md) | `review_changes`, alertas, `check` com códigos de saída | P13, P09 |
| P15 | [P15-registro-hook-ci.md](P15-registro-hook-ci.md) | Instalação, registro no Claude Code, hook `Stop`, CI, trecho do `CLAUDE.md` | P14 |

P09 e P10 podem ser feitos em qualquer ordem entre si.

## Como trabalhar (vale para todo passo)

Estas regras estão repetidas no `AGENTS.md` da raiz.

1. **Leia o passo inteiro antes de começar**, e a seção da especificação que ele cita.
2. **Faça só o que o passo pede.** Não adiante tools de passos seguintes; deixe um
   `todo!()` só se o passo mandar.
3. **Confirme as APIs na versão instalada.** As versões dos crates estão no P02. Antes
   de usar uma macro ou função de um crate (principalmente `rmcp`, `tree-sitter`,
   `rusqlite`, `reqwest`), confira em `~/.cargo/registry/src/*/<crate>-<versão>/` ou em
   docs.rs **da mesma versão**. Não escreva de memória.
4. **Confirme a saída das ferramentas externas** contra as amostras gravadas em
   `tests/fixtures/outputs/` (P01). Se o formato real difere do que o passo descreve,
   vale o real: adapte o parser e escreva a diferença nas notas do passo.
5. **Notas de execução:** ao fim de cada passo, crie `docs/notas/Pxx.md` com: o que foi
   feito, desvios do passo e por quê, decisões tomadas, números medidos (tempos,
   tokens, contagens) e o que ficou pendente. Os passos seguintes leem essas notas.
6. **O portão de qualidade** (todo passo, antes de dizer que terminou):
   ```sh
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   Os três sem erro. Teste que depende de ferramenta externa ausente **pula com
   mensagem** (ver P02, `require_tool!`), nunca falha nem passa em silêncio.
7. **Commit:** um commit por passo, no `main`, com a mensagem `Pxx: <resumo>`, só
   depois do portão de qualidade. Nada de branch.
8. **Na dúvida, pare e pergunte ao operador.** Não invente número, nome de modelo ou
   flag de ferramenta: verifique, ou pergunte.

## Convenções do código

- **Idioma:** identificadores em inglês; textos que a tool devolve ao Claude e
  mensagens ao usuário em português; comentários em português.
- **Erros:** `anyhow::Result` nas bordas (CLI, tools), `thiserror` nos módulos. Uma
  tool MCP **nunca** devolve erro de protocolo por causa de um coletor: devolve texto
  com a parte que funcionou e uma linha `aviso: <coletor> não disponível (<motivo>)`.
- **stdout é sagrado no modo `serve`:** nenhum `println!` fora do transporte MCP. Log
  com `tracing` para stderr. Os testes do P03 conferem isso.
- **Somente leitura:** o programa nunca escreve no repositório analisado fora de
  `<raiz>/.code-health/`, nunca roda `--fix`, `cargo fix`, `dart fix`, `pub get`,
  `pub add` nem `git` que mude estado (só `git log`, `git diff`, `git rev-parse`,
  `git status`, `git ls-files`, `git merge-base`).
- **Caminhos:** toda saída usa caminho relativo à raiz, com `/`. Um `path` de entrada
  que sai da raiz (`..`, absoluto fora dela) é recusado com mensagem.
- **Determinismo:** ordenações com critério de desempate (caminho, depois linha), para
  que a mesma entrada dê o mesmo texto. Os testes comparam texto.

## Repositórios usados para medir

- `tests/fixtures/mini/` — o repositório de teste, criado no P02 (Rust e Dart, com
  duplicações e código morto plantados).
- `~/IdeaProjects/zywny-aprendizado` — Dart/Flutter grande (o alvo principal).
- `~/IdeaProjects/zywny-comum` — Dart com um crate Rust (`native/zywny_audio`).
- O próprio `code-health` — Rust.

Nunca altere esses repositórios. Os critérios que citam números ("cabe em 1.500
tokens no zywny-aprendizado") são medidos neles.
