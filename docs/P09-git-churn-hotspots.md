# P09 — Churn pelo git e `hotspots`

## Objetivo

Frequência de alteração por arquivo (churn) e a tool `hotspots`: arquivos ordenados
por complexidade × churn. O churn também entra no `largest_units`.

## Coletor (`src/collectors/git.rs`)

```
git log --since=<N>.days --no-merges --numstat --format=--%H%x09%ct -- <path>
```

com `cwd` na raiz. Parse (testado com `tests/fixtures/outputs/git-numstat.txt`):

- Linha `--<sha>\t<epoch>` abre um commit.
- Linha `<add>\t<del>\t<caminho>` soma ao arquivo; `-\t-\t` (binário) conta o commit mas
  não as linhas.
- Renomeações: `a/{x => y}/b.dart` e `x.dart => y.dart`. Atribua ao **nome novo**
  (implemente a expansão das chaves `{a => b}` e teste).

```rust
pub struct Churn { pub path: String, pub commits: u32, pub added: u64, pub deleted: u64, pub last_epoch: i64 }
```

- `since` aceita `90d`, `12w`, `6m` (30 dias por mês) e `1y`; padrão `hotspots.since`.
  Valor inválido: erro de tool com a lista de formatos.
- Arquivos que não existem mais (apagados) saem do resultado.
- Política de cache: `fast`, mas a chave inclui `since`.
- Repositório sem git: `Unavailable("sem git")`.

## Tool `hotspots` (teto 1.000 tokens)

Parâmetros: `Common` + `since: Option<String>` + `lang: Option<String>`. Pontuação
por arquivo, **dentro de cada linguagem** (a complexidade do scc não se compara entre
linguagens):

```
score = (complexity / max_complexity_da_lang) * (commits / max_commits_da_lang)
```

Só arquivos com `commits >= 2` entram. Texto:

```
Hotspots (complexidade × alterações, últimos 90 dias) — Dart
1. lib/practice/practice_controller.dart  complex. 311 · 42 commits · +3.120/−2.870 · score 0,93
...
Rust
1. ...
```

Se `lang` não foi passado, cada linguagem recebe `top_n` itens, mas o texto todo
respeita o teto (o corte do `budget` faz o resto).

## `largest_units`

A coluna `churn` (commits em `hotspots.since`) entra em `kind=file`:
`N. caminho  código  complexidade  commits`.

## Snapshot

Grava `churn_commits` por arquivo (só os 50 maiores) e `hotspot_top` (o score do
primeiro) no escopo `repo`.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Testes do parse: amostra real (conferir o total de commits contra `git log --oneline
   --since=... | wc -l` anotado nas notas, sem merges); renomeação com chaves; binário;
   `since` com cada formato e com valor inválido.
3. Teste no `mini` com git: três commits que mexem em `rust/src/big.rs` e um em
   `rust/src/a.rs` → `big.rs` é o primeiro hotspot de Rust; `a.rs` não aparece
   (`commits < 2`).
4. Medição real no `zywny-aprendizado` (`since=90d`): tempo, texto dentro do teto e os 5
   primeiros hotspots anotados nas notas, para o operador julgar se fazem sentido.
5. `docs/notas/P09.md`; commit `P09: ...`.
