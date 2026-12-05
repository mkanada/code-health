# P04 — Coletor scc, `health_summary` e `largest_units` por arquivo

## Objetivo

Primeira métrica real: tamanho e complexidade pelo `scc`. Duas tools:
`health_summary` (por enquanto só tamanho e complexidade) e `largest_units` com
`kind=file`. A CLI ganha `report`.

## Coletor (`src/collectors/scc.rs`)

```rust
pub struct FileStat { pub path: String /* relativo, com / */, pub lang: String, pub lines: u64, pub code: u64, pub comment: u64, pub blank: u64, pub complexity: u64 }
pub struct SccReport { pub files: Vec<FileStat> }
pub fn collect(root: &Root, path: &Path, cfg: &Config) -> Result<SccReport, CollectError>
pub fn parse(json: &str, base: &Path, root: &Root) -> Result<SccReport>   // puro, testável
```

- Comando: `scc --by-file --format json` com `cwd = path`. Exclusões: passe os padrões de
  `general.exclude` pelas flags reais do scc (confira `scc --help`: `--exclude-dir`,
  `--not-match` etc.); o que não der para passar por flag, filtre no parse. O `scc` já
  respeita `.gitignore`; confirme.
- `Location` no JSON pode vir relativo ao cwd: converta para relativo à raiz.
- `CollectError::Unavailable(motivo)` para `NotInstalled`/`Timeout`; JSON inválido também
  vira `Unavailable("saída inesperada do scc: ...")` com os primeiros 200 caracteres no log.
- O parse usa a amostra `tests/fixtures/outputs/scc-by-file.json` como teste.

**Pacotes/crates:** para os totais "por crate/pacote", um arquivo pertence ao
diretório mais profundo acima dele que tenha `Cargo.toml` (crate) ou `pubspec.yaml`
(pacote). Implemente `fn package_of(root, rel_path) -> Option<String>` com cache dos
diretórios já vistos (use `ignore::WalkBuilder` uma vez para achar os manifestos,
respeitando o `.gitignore`). O nome do pacote é o `name` do manifesto; se não der para
ler, o caminho do diretório.

## Tool `health_summary` (teto 1.500 tokens)

Parâmetros: `Common`. Texto:

```
code-health · <nome da raiz> @ <commit curto> (sujo: N arquivos | limpo)
Escopo: <path ou "repositório inteiro">
Totais por linguagem: Dart 812 arq · 98.431 código · complexidade 7.102 | Rust 9 arq · ...
Por pacote/crate (top_n por código): zywny_comum (lib) 41.230 · score_bridge 12.004 · ...
Maiores arquivos (código):
1. lib/x.dart  1.842
...
Mais complexos (complexidade scc; não compare entre linguagens):
1. lib/y.dart  311  (1.120 linhas)
...
Duplicação literal: (P05)  ·  Sem uso: (P07)  ·  Variação desde o último snapshot: (P08)
```

- Commit e "sujo": `git rev-parse --short HEAD` e `git status --porcelain` (contagem). Sem
  git: `sem git`.
- As linhas "(P05)", "(P07)", "(P08)" **não** aparecem: só entram quando o passo dono as
  implementar. Deixe um ponto de extensão (a função monta seções a partir de uma lista
  de fontes).
- Números com separador de milhar `.` (formato brasileiro).

## Tool `largest_units` (teto 1.000 tokens)

Parâmetros: `Common` + `kind: "file" | "function"` (padrão `file`) + `lang: Option<String>`
(filtro, ex. `dart`). Neste passo só `file`; `function` devolve
`ainda não disponível: extração de funções chega no P10`. Lista:
`N. caminho  código  complexidade` (a coluna churn entra no P09).

## CLI `report`

`code-health report health_summary [--path x] [--top-n 5]`,
`code-health report largest_units --kind file`. Imprime o mesmo texto da tool MCP. Com
`--json`, imprime a estrutura de dados (o `SccReport` filtrado) em vez do texto; útil para
depurar. Use subcomandos do clap por tool, com os mesmos nomes dos parâmetros.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Teste de `parse` com a amostra real: número de arquivos e soma de `code` batem com os
   totais por linguagem que a própria amostra traz.
3. Teste no fixture `mini` (com `require_tool!("scc")`): `big.rs` é o primeiro em
   complexidade entre os `.rs`; `package_of` dá `mini` para `rust/src/a.rs` e para
   `dart/lib/a.dart`; caminhos com `/` e relativos à raiz.
4. Teste com `scc` ausente (simule com `PATH` vazio no processo filho, ou injetando o nome
   do programa): `health_summary` devolve texto com `aviso: scc não disponível` e não
   erro.
5. Medição real, anotada nas notas: `code-health --root ~/IdeaProjects/zywny-aprendizado
   report health_summary` termina em menos de 10 s, e o texto tem
   `estimate_tokens <= 1500`. O mesmo com `largest_units` e `<= 1000`.
6. Pelo MCP (teste ponta a ponta do P03 estendido): `tools/list` traz `health_summary` e
   `largest_units`; chamar `health_summary` no `mini` devolve texto com `Totais por
   linguagem`.
7. `docs/notas/P04.md`; commit `P04: ...`.
