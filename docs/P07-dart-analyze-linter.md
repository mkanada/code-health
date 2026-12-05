# P07 — Coletores Dart, `dead_code` e `lint_summary`

## Objetivo

Lints do `dart analyze`, métricas e código sem uso do `dart_code_linter`, e as tools
`dead_code` e `lint_summary` com Rust e Dart juntos. Fecha a fase 2 da especificação.

## Achar os pacotes Dart

`fn dart_packages(root, path) -> Vec<PathBuf>`: diretórios com `pubspec.yaml` sob
`path`, respeitando `.gitignore` e `general.exclude`. Ignore pacotes dentro de
`.dart_tool/`, `build/` e `.pub-cache`.

**Sem `pub get`.** Se o pacote não tem `.dart_tool/package_config.json`, o `dart analyze`
vai reclamar de imports; o coletor roda assim mesmo, e a tool avisa
`aviso: <pacote> sem pub get; resultados do analisador incompletos`. O code-health
nunca roda `pub get`.

## dart analyze (`src/collectors/dart_analyze.rs`)

- `dart analyze --format=json <dir>` com `cwd` no pacote. Política `slow`.
- Mapeie cada diagnóstico para o `LintHit` do P06 (`tool: "dart"`, `rule` = o código do
  diagnóstico, `level` = severidade). Confira os nomes dos campos na amostra
  `dart-analyze.json`.
- O `dart analyze` sai com código != 0 quando há problemas: não é erro.

## dart_code_linter (`src/collectors/dart_linter.rs`)

Isolado neste arquivo (risco de abandono do pacote; ver especificação).

- Use a forma que o P01 descobriu (global, `dart pub global run dart_code_linter:metrics
  ...`, ou `dart run ...` só se o pacote já é dev_dependency do projeto). Se não houver
  forma de rodar sem alterar o projeto, o coletor devolve `Unavailable("dart_code_linter
  não está no projeto; adicione como dev_dependency para ativar")` — e **não** o
  adiciona.
- Três comandos (política `slow`, um cache para cada): `analyze lib` (métricas por
  função: complexidade ciclomática, aninhamento, número de parâmetros, linhas),
  `check-unused-files lib`, `check-unused-code lib`. Confira os nomes e as flags na
  amostra e na ajuda.
- Métricas por função ficam em:

```rust
pub struct FnMetric { pub path: String, pub line: u32, pub name: String, pub cyclomatic: u32, pub nesting: u32, pub params: u32, pub lines: u32 }
```

  Elas entram no `largest_units kind=function` no P10 (como fonte extra para Dart) e no
  `health_summary` agora ("Funções Dart mais complexas", top 5).
- Arquivos e membros sem uso viram `DeadItem::UnusedDartFile` e `UnusedDartMember`.

## Tool `dead_code` (teto 1.000 tokens)

Parâmetros: `Common` + `refresh`. Texto, por seções, cada uma com contagem:

```
Sem uso — 4 itens
Dependências Rust sem uso (2): native/zywny_audio/Cargo.toml: itoa · ...
Dependências Rust no lugar errado (0)
Arquivos .rs fora da árvore de módulos (1): rust/src/orphan.rs
Arquivos Dart sem uso (1): dart/lib/unused.dart
Membros Dart sem uso (0)
obs.: o cargo-shear não vê uso dentro de macros; ...
```

Seção vazia aparece só com `(0)`, numa linha.

## Tool `lint_summary` (teto 1.000 tokens)

Parâmetros: `Common` + `refresh` + `tool: Option<"clippy"|"dart">`. Texto:

```
Lints — 312 ocorrências (clippy 12 · dart 300)
Por regra:
1. dart:prefer_const_constructors  120
2. clippy::too_many_lines  4
...
Arquivos com mais ocorrências:
1. lib/x.dart  31
```

## `health_summary`

Acrescente `Sem uso: N itens (detalhe em dead_code)` e `Lints: N (detalhe em
lint_summary)`. Quando o dado é de um cache `Stale`, vem o aviso de idade do P05.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Testes de parse com as amostras `dart-analyze.json` e as três `dcl-*.json`.
3. Teste no `mini` (`require_tool!("dart")`): `dead_code` lista `dart/lib/unused.dart`
   (se o dart_code_linter estiver disponível; senão, o teste confere o aviso de
   indisponível), `rust/src/orphan.rs` e a dependência sem uso; `lint_summary` cabe no
   teto.
4. Teste de indisponibilidade: com o dart_code_linter inacessível (simulado), `dead_code`
   continua listando o que vem do Rust e mostra o aviso.
5. Medição real no `zywny-aprendizado`: tempo da primeira e da segunda chamada de
   `dead_code` e `lint_summary` (a segunda tem de vir do cache, em menos de 1 s), textos
   dentro dos tetos, e `git status` do `zywny-aprendizado` igual ao de antes.
6. A fase 2 da especificação está cumprida: a falta de **qualquer** ferramenta gera
   aviso em vez de erro em todas as tools (teste com `PATH` mínimo, contendo só `git`).
7. `docs/notas/P07.md`; commit `P07: ...`.
