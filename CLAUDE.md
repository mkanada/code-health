# Regras para quem implementa o code-health

O plano está em `docs/README.md`, a especificação em `docs/00-especificacao.md` e cada
passo em `docs/Pxx-*.md`. Trabalhe **um passo por vez**, na ordem.

- Leia o passo inteiro e as notas dos passos anteriores (`docs/notas/`) antes de
  escrever código.
- Faça só o que o passo pede. Um passo termina quando **todos** os critérios de
  sucesso dele são verdadeiros; confira um por um e diga como conferiu.
- Antes de usar uma API de crate, confira na versão que está no `Cargo.lock`
  (`~/.cargo/registry/src/`). Antes de ler a saída de uma ferramenta externa, confira
  a amostra em `tests/fixtures/outputs/`. Não escreva de memória.
- Portão de qualidade em todo passo: `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings` e `cargo test`, os três limpos.
- No modo `serve`, nada vai para o stdout além do protocolo MCP; logs vão para o
  stderr (`tracing`).
- O programa é **somente leitura** no repositório analisado: escreve só em
  `<raiz>/.code-health/`; nunca `--fix`, `pub get`, `pub add`, `cargo fix` nem `git`
  que mude estado.
- Ao terminar, escreva `docs/notas/Pxx.md` (feito, desvios, decisões, números,
  pendências) e faça um commit no `main`: `Pxx: <resumo>`. Nada de branch.
- Não altere os repositórios usados para medir (`zywny-aprendizado`, `zywny-comum`).
- Na dúvida (nome de modelo, flag, número de limite), pare e pergunte ao operador.
