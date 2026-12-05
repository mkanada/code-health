# P02 — Esqueleto: crate, linha de comando, configuração e executor de processos

## Objetivo

Criar o crate com a estrutura de módulos definitiva, a linha de comando, a leitura do
`code-health.toml`, os logs em stderr, o executor de comandos externos com timeout e o
repositório de teste `tests/fixtures/mini/`. Nenhuma métrica ainda.

## Crate e dependências

`cargo init --name code-health` na raiz do projeto (binário e biblioteca:
`src/main.rs` e `src/lib.rs`). Edição 2024. Dependências (versões vistas no crates.io
em 04/12/2026; use a mais recente compatível com a mesma *major*):

```toml
[dependencies]
anyhow = "1"
thiserror = "2"
clap = { version = "4.6", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
wait-timeout = "0.2"
ignore = "0.4"

[dev-dependencies]
tempfile = "3"
pretty_assertions = "1"
```

As dependências de MCP, SQLite, tree-sitter etc. entram nos passos que as usam.

## Estrutura de módulos

```
src/
  main.rs            # só a CLI: chama a biblioteca
  lib.rs             # pub mod ...
  cli.rs             # clap: Cli, Command
  config.rs          # Config (code-health.toml) com padrões
  root.rs            # Root: raiz do repo, resolver/validar `path`, dir .code-health
  runner.rs          # run_tool(): processo externo com timeout
  budget.rs          # (P03) orçamento de tokens
  report/            # (P04+) textos das tools
  collectors/        # (P04+) scc.rs, jscpd.rs, clippy.rs, shear.rs, dart_analyze.rs, dart_linter.rs, git.rs
  store/             # (P08) SQLite
  units/             # (P10) tree-sitter
  semantic/          # (P11+) embeddings, vizinhos, clusters
  mcp/               # (P03) servidor e tools
tests/
  fixtures/outputs/  # amostras do P01
  fixtures/mini/     # repositório de teste (este passo)
  common/mod.rs      # utilitários de teste (require_tool!, copiar fixture p/ tempdir)
```

Crie agora só `main`, `lib`, `cli`, `config`, `root` e `runner` (e os testes). Não crie
módulos vazios.

## Linha de comando

```
code-health [--root <dir>] [-v|-vv] <comando>

  serve                       servidor MCP por stdio (P03)
  report <tool> [--json] [args da tool...]   roda uma tool e imprime o texto (P04+)
  check [--base <ref>] [--hook]              alertas; sai 0, 2 ou 1 (P14)
  snapshot [--label <txt>]                    (P08)
  calibrate ...                               (P12)
```

- `--root`: padrão é o diretório atual; sobe até achar `.git` (como `git rev-parse
  --show-toplevel`). Sem `.git`, usa o diretório atual e registra um aviso.
- `-v`/`-vv`: nível de log (`info`/`debug`); padrão `warn`. Também respeita
  `CODE_HEALTH_LOG` (sintaxe do `EnvFilter`).
- Neste passo, `serve`, `report`, `check`, `snapshot` e `calibrate` existem na ajuda,
  e os ainda não feitos saem com código 1 e a mensagem `ainda não implementado (Pxx)`
  no stderr.

## Logs

`tracing_subscriber::fmt().with_writer(std::io::stderr)` sempre, em todos os modos.
Nenhum `println!`/`print!` na biblioteca; o `main` só imprime no stdout o resultado de
`report` (e, no P03, o transporte MCP escreve no stdout).

## Configuração (`code-health.toml`)

Lida de `<raiz>/code-health.toml`, se existir; senão, padrões. Campo desconhecido gera
**aviso** no log, não erro (`#[serde(deny_unknown_fields)]` não; leia como
`toml::Value`, compare com as chaves conhecidas e avise). Estrutura inicial completa
(os passos seguintes só a leem):

```toml
[general]
top_n = 10
timeout_secs = 300                 # por comando externo
exclude = ["build/", "target/", ".dart_tool/", "*.g.dart", "*.freezed.dart", "*.mocks.dart"]

[limits]                           # P14
total_growth_pct = 10.0
new_file_lines = 500
new_function_lines = 80
literal_dup_increase_pts = 1.0

[jscpd]                            # P05
min_tokens = 50

[hotspots]                         # P09
since = "90d"

[semantic]                         # P10–P13
enabled = true
ollama_url = "http://localhost:11434"
model = ""                         # escolhido no P12; vazio = semântica desligada com aviso
batch_size = 32
min_nodes_function = 40
min_nodes_block = 60
threshold_rust = 0.92
threshold_dart = 0.92
excluded_names = ["build", "copyWith", "toJson", "fromJson", "==", "hashCode", "props", "toString", "createState"]
skip_tests = true
```

`Config::load(root) -> (Config, Vec<String> /* avisos */)`.

## Raiz e `.code-health/`

`Root` guarda o caminho canônico da raiz e oferece:

- `resolve(path: Option<&str>) -> Result<PathBuf>`: relativo à raiz; recusa o que, depois
  de canonizar, sai da raiz (mensagem: `caminho fora do repositório: <path>`).
- `rel(p: &Path) -> String`: relativo à raiz, com `/`.
- `data_dir() -> PathBuf`: `<raiz>/.code-health/`, criado sob demanda **com um arquivo
  `.code-health/.gitignore` contendo `*`** (assim o diretório se ignora sozinho e o
  code-health não precisa mexer no `.gitignore` do projeto).

## Executor de processos (`runner.rs`)

```rust
pub struct ToolOutput { pub status: Option<i32>, pub stdout: String, pub stderr: String, pub elapsed: Duration }
pub enum ToolError { NotInstalled(String), Timeout(Duration), Io(std::io::Error) }
pub fn run_tool(program: &str, args: &[&str], cwd: &Path, timeout: Duration, env: &[(&str, &str)]) -> Result<ToolOutput, ToolError>
pub fn which(program: &str) -> Option<PathBuf>
```

- `NotInstalled` quando o spawn falha com `NotFound`.
- Timeout: mata o processo (e não deixa zumbi); devolve `Timeout`.
- Lê stdout e stderr **em threads** enquanto espera (evita travar com saída grande).
- Status diferente de 0 **não é erro** do runner: clippy e dart analyze saem com código
  != 0 quando acham problemas. Quem interpreta é o coletor.
- Registra no log (`debug`) o comando, o cwd e o tempo.

## Repositório de teste `tests/fixtures/mini/`

Pequeno, determinístico e com problemas plantados, usado por todos os passos:

```
mini/
  rust/Cargo.toml            # crate "mini", com uma dependência sem uso (ex.: "itoa")
  rust/src/lib.rs            # mod a; mod b;
  rust/src/a.rs              # fn parse_pairs (~30 linhas)
  rust/src/b.rs              # cópia literal de parse_pairs com outro nome (duplicação literal)
                             # + fn sum_even escrita com laço
  rust/src/c.rs              # sum_even escrita com iterador (duplicação semântica) — ver nota
  rust/src/orphan.rs         # arquivo fora da árvore de módulos
  rust/src/big.rs            # uma função de ~120 linhas, com muitos if/match
  dart/pubspec.yaml          # pacote "mini", sem dependências externas
  dart/lib/main.dart         # importa a.dart
  dart/lib/a.dart            # função parseLines (~30 linhas)
  dart/lib/b.dart            # cópia literal de parseLines
  dart/lib/unused.dart       # arquivo que ninguém importa
  dart/lib/model.dart        # classe com copyWith/==/hashCode (o boilerplate que não pode virar cluster)
  README.md                  # descreve cada problema plantado e qual passo o detecta
```

- `c.rs` é incluído em `lib.rs` (`mod c;`), para que só o `orphan.rs` fique fora.
- O `README.md` do fixture lista o "gabarito": quais duplicações, quais arquivos
  mortos, qual a maior função. Os testes dos passos seguintes usam esse gabarito.
- Nenhum `target/`, `.dart_tool/` nem `pubspec.lock` no git (crie um
  `tests/fixtures/mini/.gitignore`).

`tests/common/mod.rs`:

- `copy_mini() -> TempDir`: copia o fixture para um diretório temporário e roda
  `git init`, `git add .`, `git commit` lá (com autor fixo e data fixa via
  `GIT_AUTHOR_DATE`/`GIT_COMMITTER_DATE`), para testes que precisam de git.
- `require_tool!("scc")`: se `which` não achar, imprime `pulando: scc ausente` no
  stderr e retorna do teste (não falha).

## Critérios de sucesso

1. `cargo build` e o portão de qualidade (`fmt`, `clippy -D warnings`, `test`) passam.
2. `code-health --help` lista `serve`, `report`, `check`, `snapshot` e `calibrate`;
   `code-health serve` (ainda) sai com 1 e `ainda não implementado (P03)` no stderr, e
   **nada** no stdout (teste com `assert_cmd` ou `std::process::Command`).
3. Testes de `config`: sem arquivo dá os padrões acima; arquivo parcial mistura com os
   padrões; chave desconhecida gera um aviso e não um erro; TOML inválido gera erro com
   o nome do arquivo.
4. Testes de `root`: `resolve("../x")` e um absoluto fora da raiz são recusados;
   `resolve(None)` dá a raiz; `rel` usa `/`; `data_dir()` cria `.code-health/.gitignore`
   com `*`.
5. Testes de `runner`: programa inexistente dá `NotInstalled`; `sleep 5` com timeout de
   200 ms dá `Timeout` em menos de 1 s e o processo não fica vivo (`ps`); saída de 5 MB
   (`head -c 5000000 /dev/zero | base64`) volta inteira sem travar; código de saída 3
   volta como `status: Some(3)` sem erro.
6. `tests/fixtures/mini/README.md` descreve todos os problemas plantados, e
   `cargo check --manifest-path tests/fixtures/mini/rust/Cargo.toml` compila (com o
   `CARGO_TARGET_DIR` temporário, para não sujar o fixture).
7. `docs/notas/P02.md` escrito; commit `P02: ...`.
