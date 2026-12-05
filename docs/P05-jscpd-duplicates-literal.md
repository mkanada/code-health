# P05 — Coletor jscpd, `duplicates_literal` e o cache de resultados

## Objetivo

Duplicação literal pelo jscpd v5 e a tool `duplicates_literal`. Este passo também cria
o **cache de resultados de coletores** que os passos P06 e P07 reutilizam (coletores
lentos não rodam a cada chamada).

## Cache de resultados (`src/collectors/cache.rs`)

Arquivo por coletor e escopo: `.code-health/cache/<coletor>-<hash do path e dos
parâmetros>.json`:

```json
{ "collector": "jscpd", "params": {...}, "head": "<sha completo>", "worktree": "<hash>",
  "created": "2026-12-04T21:00:00Z", "elapsed_ms": 1234, "data": { ... } }
```

- `worktree` = blake3 da saída de `git status --porcelain=v1 -z` **mais** o `mtime` e
  tamanho de cada arquivo listado ali (assim, editar um arquivo já sujo muda o hash). Sem
  git: blake3 da lista `(caminho, mtime, tamanho)` dos arquivos não ignorados.
  Acrescente `blake3 = "1"` às dependências.
- `Freshness`: `Fresh` (head e worktree iguais), `Stale { age }` (diferentes),
  `Missing`.
- Política, por coletor: `fast` (scc, git, jscpd) roda de novo se não estiver `Fresh`;
  `slow` (clippy, dart analyze, dart_code_linter) **usa o cache mesmo `Stale`**, e a tool
  acrescenta o aviso `aviso: <coletor> de <há 2 h>, código mudou desde então; rode
  snapshot ou passe refresh=true`. Se `Missing`, roda (com timeout).
- Toda tool que usa coletor lento ganha o parâmetro `refresh: Option<bool>` (força rodar).
- Grava de forma atômica (arquivo temporário + `rename`).

Decida se o jscpd é `fast` medindo: se no `zywny-aprendizado` ele leva mais de 15 s,
trate-o como `slow` e anote.

## Coletor (`src/collectors/jscpd.rs`)

```rust
pub struct Fragment { pub path: String, pub start: u32, pub end: u32 }
pub struct Clone { pub a: Fragment, pub b: Fragment, pub tokens: u32, pub lines: u32, pub format: String }
pub struct JscpdReport { pub clones: Vec<Clone>, pub total_lines: u64, pub duplicated_lines: u64, pub percentage: f64 }
```

- Use as flags reais anotadas no P01 (saída JSON, diretório de saída temporário
  `tempfile::TempDir` — **nunca** dentro do repositório analisado —, `min-tokens`,
  padrões de exclusão a partir de `general.exclude`, respeitar `.gitignore`).
- O parse é puro e testado com `tests/fixtures/outputs/jscpd.json`. Pegue as
  estatísticas totais (`statistics.total` ou o nome real) para a porcentagem.
- Ordem: `tokens` desc, depois caminho de `a`, depois linha.
- Guarde no `Ctx`/cache a lista de pares (caminho, faixa) — o P13 vai descartar pares
  semânticos que o jscpd já pegou.

## Tool `duplicates_literal` (teto 1.500 tokens)

Parâmetros: `Common` + `min_tokens: Option<u32>` (padrão `jscpd.min_tokens`) + `lang:
Option<String>`. Texto:

```
Duplicação literal: 3,2% das linhas (1.204 de 37.880) · 57 pares · min_tokens 50
1. lib/a.dart:10-48  ≈  lib/b.dart:200-238   (312 tokens, 39 linhas)
...
```

## Integração com `health_summary`

Acrescente a linha `Duplicação literal: 3,2% (57 pares)`. Se o jscpd não está
disponível, a linha vira um aviso.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Testes do cache: grava e lê; `Fresh` logo depois de gravar; `Stale` depois de editar
   um arquivo rastreado (no `mini` copiado com git), depois de editar de novo o mesmo
   arquivo já sujo e depois de um commit; `Missing` sem arquivo. O arquivo de cache fica
   em `.code-health/cache/`.
3. Teste de parse com a amostra real: número de pares e porcentagem batem com a amostra.
4. Teste no `mini` (`require_tool!("jscpd")`): aparecem os dois pares plantados
   (`rust/src/a.rs` ≈ `rust/src/b.rs` e `dart/lib/a.dart` ≈ `dart/lib/b.dart`) e não
   aparece par envolvendo `model.dart` com `min_tokens` 50.
5. Nenhum arquivo é criado no repositório analisado fora de `.code-health/` (o teste
   compara a lista de arquivos antes e depois, com `git status --porcelain
   --ignored`).
6. Medição real: no `zywny-aprendizado`, `duplicates_literal` cabe em 1.500 tokens; o
   tempo da primeira e da segunda chamada (com cache) vai para as notas.
7. `docs/notas/P05.md` (com a decisão fast/slow do jscpd); commit `P05: ...`.
