# P06 — Coletores Rust: clippy e cargo-shear

## Objetivo

Lints de Rust pelo clippy e dependências/arquivos sem uso pelo cargo-shear. Os dados
alimentam `lint_summary` e `dead_code`, que nascem no P07 junto com os de Dart; aqui
os coletores ficam prontos, testados e expostos por `report` (`--json`).

## Achar os crates

`fn rust_workspaces(root, path) -> Vec<PathBuf>`: os `Cargo.toml` sob `path` (respeitando
`.gitignore` e `general.exclude`). Se um `Cargo.toml` tem `[workspace]`, ele é o
workspace e os membros dele não rodam à parte. Um crate solto roda sozinho. Sem nenhum
`Cargo.toml`: os coletores devolvem "sem crates Rust" (não é aviso, é informação, e não
aparece no texto das tools).

## clippy (`src/collectors/clippy.rs`)

Comando, por workspace:

```
cargo clippy --all-targets --message-format=json --quiet -- \
  -W clippy::cognitive_complexity -W clippy::too_many_lines
```

- `CARGO_TARGET_DIR=<raiz>/.code-health/target` (o `cargo` compila; não pode criar
  `target/` no repositório se ele não existia, e não deve misturar com o `target/` do
  usuário). Confirme nas notas o tamanho que isso ocupa.
- **Não** use `--fix`. Não use `--offline` por padrão, mas se a compilação falhar por
  rede, tente de novo com `--offline` e avise.
- Leia o stdout linha a linha; interesse só nas mensagens `reason == "compiler-message"`
  com `message.code.code` começando por `clippy::` (lint do clippy) ou nível `warning`
  do rustc. Extraia: regra (`clippy::too_many_lines` ou o código do rustc), nível,
  arquivo e linha do `spans` primário (relativos à raiz), e para `too_many_lines` e
  `cognitive_complexity` o número que vem na mensagem (ex.: "this function has too many
  lines (120/100)") — guarde como `value`.
- Erro de compilação (`level == "error"`, sem clippy): o coletor devolve os resultados
  que tiver mais o aviso `aviso: o crate <x> não compila; lints parciais`.
- Política do cache (P05): `slow`.

```rust
pub struct LintHit { pub tool: &'static str /* "clippy" | "dart" */, pub rule: String, pub level: String, pub path: String, pub line: u32, pub value: Option<u32> }
```

O mesmo `LintHit` serve para o `dart analyze` no P07.

## cargo-shear (`src/collectors/shear.rs`)

- Comando real anotado no P01 (provavelmente `cargo shear --format=json`), por
  workspace, com o mesmo `CARGO_TARGET_DIR`. **Nunca** `--fix`.
- Saída mapeada para:

```rust
pub enum DeadItem {
  UnusedDependency { manifest: String, name: String },
  MisplacedDependency { manifest: String, name: String, should_be: String },
  OrphanFile { path: String },                 // .rs fora da árvore de módulos
  UnusedDartFile { path: String },             // P07
  UnusedDartMember { path: String, line: u32, name: String, kind: String }, // P07
}
```

- Se o cargo-shear sair com código != 0 só porque achou problemas, isso não é erro
  (confira na ajuda qual código ele usa).
- Aviso fixo no texto quando há `UnusedDependency`: `obs.: o cargo-shear não vê uso
  dentro de macros; confira antes de remover (ou liste em
  [package.metadata.cargo-shear] ignored)`. Confira o nome real dessa chave na ajuda do
  cargo-shear.

## CLI

`code-health report clippy --json` e `code-health report shear --json` (comandos de
depuração; não são tools MCP).

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Teste de parse do clippy com `tests/fixtures/outputs/clippy.jsonl`: conta de
   `LintHit` por regra igual à que um `grep`/`python` sobre a amostra dá (escreva a
   conta esperada no teste e, nas notas, como foi obtida).
3. Teste de parse do cargo-shear com a amostra.
4. Teste no `mini` (`require_tool!("cargo")` e `require_tool!("cargo-shear")`):
   `too_many_lines` aponta `rust/src/big.rs`; o shear aponta a dependência sem uso
   plantada e `rust/src/orphan.rs`.
5. Depois dos testes, `tests/fixtures/mini/rust/` não tem `target/` nem `Cargo.lock`
   novos (o teste roda na cópia temporária, e a cópia tem `.code-health/target`).
6. Medição real no `zywny-comum` (crate `native/zywny_audio`): tempo da primeira e da
   segunda execução do clippy (cache), e a confirmação de que `git status` do
   `zywny-comum` não mudou. Anote.
7. `docs/notas/P06.md`; commit `P06: ...`.
