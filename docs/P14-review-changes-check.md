# P14 — `review_changes`, alertas e o modo `check`

## Objetivo

A tool do dia a dia: olhar só o que mudou em relação a uma base e dizer se o código
novo está crescendo como não devia. O mesmo julgamento vira `code-health check`, com
código de saída, para o hook `Stop` e o CI (P15).

## O que mudou (`src/review/diff.rs`)

- `base`: padrão `main`; se não existir, `master`; se não existir, `HEAD~1`. A
  comparação é contra `git merge-base <base> HEAD`, **incluindo** o que não foi
  commitado (working tree) e os arquivos novos não rastreados (`git ls-files --others
  --exclude-standard`).
- `git diff --numstat <merge-base>` + não rastreados (contados inteiros) → linhas
  acrescentadas e removidas por arquivo.
- `git diff -U0 <merge-base>` → as faixas de linhas acrescentadas por arquivo (para
  saber se uma função é **nova** ou **alterada**).
- Arquivos excluídos por `general.exclude` não contam.

## Unidades novas e alteradas

Com o `refresh_units` (P10) sobre o estado atual:

- **Função nova:** não existe, no merge-base, unidade com o mesmo nome no mesmo arquivo
  (para saber, extraia as unidades do arquivo na versão base: `git show
  <merge-base>:<caminho>` passado ao parser, sem gravar no banco).
- **Função alterada:** existe, e a faixa dela tem linhas acrescentadas.
- Função nova ou alterada com `loc > limits.new_function_lines` → alerta.

## Alertas (`src/review/alerts.rs`)

```rust
pub struct Alert { pub kind: AlertKind, pub message: String, pub path: Option<String>, pub line: Option<u32> }
```

| Tipo | Regra (limites do `code-health.toml`) |
|---|---|
| `TotalGrowth` | linhas de código do repositório cresceram mais de `total_growth_pct` desde o último snapshot ancestral (P08). Sem snapshot: não avalia (avisa). |
| `BigNewFile` | arquivo novo com mais de `new_file_lines` linhas de código |
| `BigFunction` | função nova ou alterada com mais de `new_function_lines` |
| `LiteralDupUp` | % de duplicação literal subiu mais de `literal_dup_increase_pts` em relação ao snapshot, **ou** algum par do jscpd tem um lado em linhas acrescentadas |
| `SemanticCluster` | algum cluster aberto (não ignorado) tem membro novo ou alterado |

Arquivos de teste entram nas contagens, mas `BigFunction` não dispara para testes.

Ignorar alerta pontual: comentário `// code-health: ignore <tipo>` (Rust e Dart) na linha
anterior à função ou na primeira linha do arquivo. Documente na saída da tool quando
isso foi usado (`1 alerta ignorado por comentário`).

## Tool `review_changes` (teto 1.500 tokens)

Parâmetros: `Common` + `base: Option<String>` + `refresh: Option<bool>`. Texto:

```
Revisão contra main (merge-base 1a2b3c4) · 7 arquivos · +412/−88
ALERTAS (2)
1. BigFunction  lib/x.dart:120  Foo.build tem 96 linhas (limite 80)
2. SemanticCluster  c3fa91b: lib/novo.dart:10 Foo.parse parece lib/a.dart:120 Bar.read (sim 0,95)
Arquivos alterados (por linhas acrescentadas):
1. lib/novo.dart  +210 (novo)
...
Funções novas: 6 (maior: Foo.parse 42 linhas) · alteradas: 4
Duplicação literal em código novo: nenhuma
```

Sem alertas: `Nenhum alerta.` logo depois do cabeçalho. Os alertas nunca são cortados
pelo orçamento; as listas, sim.

A duplicação semântica aqui usa `scope=changed` (P13) e o cache de vetores: só as
unidades novas vão ao Ollama. Se o Ollama estiver fora, o alerta semântico vira aviso, e
o resto da revisão segue.

## `code-health check`

```
code-health check [--base <ref>] [--hook] [--quiet]
```

- Roda o mesmo julgamento do `review_changes`.
- Saída: **0** sem alertas; **2** com alertas (texto dos alertas no **stderr**, curto, em
  português, terminando com `Corrija ou justifique com // code-health: ignore <tipo>.`);
  **1** erro interno (mensagem no stderr). Nada no stdout com `--quiet`; sem ele, o
  resumo no stdout.
- `--hook` (modo hook `Stop` do Claude Code): lê o JSON do stdin (o Claude Code manda
  `session_id`, `stop_hook_active` etc.; confira o formato atual na documentação de
  hooks do Claude Code). Para não prender o Claude num laço: se `stop_hook_active` é
  `true` **e** o conjunto de alertas é o mesmo do último bloqueio desta sessão (guardado
  em `.code-health/hook-<session_id>.json`), sai com 0 e escreve no stderr que os alertas
  persistem. Assim o Claude é parado uma vez por conjunto de alertas, não para sempre.
- O `check` não roda coletores lentos se o cache existe (usa `Stale` com aviso); deve
  terminar em poucos segundos no caso comum. Meça.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Testes no `mini` com git (commit base e mudanças em cima):
   - acrescentar um arquivo `.dart` novo de 600 linhas → `BigNewFile`;
   - acrescentar uma função Rust de 100 linhas → `BigFunction`; a mesma com o comentário
     `// code-health: ignore BigFunction` → sem alerta e com a menção ao ignorado;
   - copiar `parse_pairs` para um arquivo novo → `LiteralDupUp`;
   - mudança só em teste com função grande → sem `BigFunction`;
   - mudança não commitada e arquivo não rastreado entram na revisão.
3. Testes do `check`: códigos 0, 2 e 1; `--hook` com `stop_hook_active=false` e alertas →
   2; de novo com `stop_hook_active=true` e os mesmos alertas → 0; com alertas diferentes →
   2.
4. **Critério da fase 6 da especificação**, em teste: uma mudança que duplica uma função
   existente (literal no `mini`; semântica com `#[ignore]` e Ollama) faz o `check` sair
   com 2.
5. Medição real no `zywny-aprendizado` com uma mudança pequena não commitada (feita numa
   **cópia** do repositório em `/tmp`, nunca no original): tempo do `check` com cache
   quente (meta: < 5 s) e texto do `review_changes` dentro do teto. Anote.
6. `docs/notas/P14.md`; commit `P14: ...`.
