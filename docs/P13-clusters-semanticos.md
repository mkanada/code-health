# P13 — Clusters semânticos: `duplicates_semantic`, `cluster_detail`, `ignore_cluster`

## Objetivo

As etapas 6 a 9 do pipeline da especificação (vizinhos, filtro, agrupamento, triagem)
e as três tools da duplicação semântica.

## Vizinhos e filtro (`src/semantic/neighbors.rs`)

- Carrega os vetores das unidades elegíveis (modelo da config) numa matriz contígua de
  `f32` (`Vec<f32>` de `n × dim`).
- **Todos contra todos** com rayon, por linguagem (Rust não se compara com Dart), até
  `n = 30.000` por linguagem. Para cada `i`, os `j > i` com `dot >= limiar_da_lang`.
  Acima de 30.000: devolva aviso `muitas unidades (n); índice aproximado não
  implementado` e use só as unidades dos arquivos alterados contra todas (é o caso
  `scope=changed`). HNSW fica como pendência anotada, não implemente agora.
- Filtros (iguais aos do P12; extraia a função comum): descarta pares em que uma unidade
  contém a outra, faixas sobrepostas no mesmo arquivo, pares cobertos pelo jscpd (o par
  semântico cujas duas faixas se sobrepõem, cada uma, a um fragmento do mesmo clone
  literal).
- Meça o tempo e anote; com 20.000 unidades de dimensão 768 são ~1,5·10¹¹ operações de
  ponto flutuante: se passar de 60 s, use blocos (tiling) e `f32::mul_add`, e anote.

## Agrupamento (`src/semantic/clusters.rs`)

- Union-find sobre os pares → componentes com 2 ou mais membros.
- Cluster: membros (unidade: hash, caminho, linha, nome, assinatura, loc), similaridade
  média dos pares internos, `members_key` = blake3 da lista **ordenada** de hashes dos
  membros.
- Ordem: `membros × loc médio` desc, depois `members_key`.
- **Ids estáveis:** o id mostrado ao Claude é `c` + os 6 primeiros caracteres do
  `members_key` (ex.: `c3fa91b`). Um id curto colidindo: use 8.
- Grava em `clusters`/`cluster_members` no `snapshot` (com o `snapshot_id`). As tools
  sem snapshot recalculam na hora (com os vetores em cache é rápido) sem gravar.

## Triagem

- `ignore_cluster(cluster_id, reason)` grava `status='ignorado'` e `reason` para o
  `members_key`.
- Um cluster calculado depois **não aparece** se: tem o mesmo `members_key` de um
  ignorado, **ou** ≥ 80% dos seus hashes estão num cluster ignorado e ele não ganhou
  membro de outro arquivo (código que "mudou pouco"; a especificação pede que não volte).
- `status='resolvido'`: um cluster aberto do snapshot anterior que não existe mais no
  atual (ninguém marca à mão).

## Tool `duplicates_semantic` (teto 2.000 tokens)

Parâmetros: `Common` + `threshold: Option<f32>` (sobrescreve o da linguagem) + `scope:
Option<"all"|"changed">` (padrão `all`; `changed` = clusters com ao menos um membro em
arquivo alterado em relação a HEAD, ou a `base` se passado) + `base: Option<String>` +
`lang`. **Sem corpo de código.** Texto:

```
Duplicação semântica — 14 clusters (modelo jina..., limiar dart 0,93 / rust 0,92)
c3fa91b · 3 membros · sim 0,95 · ~34 linhas
  lib/a.dart:120  Foo.parse  `List<Item> parse(String s)`
  lib/b.dart:88   Bar.read   `List<Item> read(String raw)`
  lib/c.dart:12   <closure em load>
...
Para ver o código: cluster_detail(cluster_id). Para descartar: ignore_cluster(cluster_id, reason).
```

Semântica desligada (sem modelo, Ollama fora): só o aviso, com a dica de como ligar.

## Tool `cluster_detail` (teto definido por `max_lines`)

Parâmetros: `cluster_id: String`, `max_lines: Option<u32>` (padrão 40, por membro).
Devolve o código **original** de cada membro (lido do arquivo agora, sem comentários —
use o tree-sitter para tirar os nós de comentário —, cortado em `max_lines` com
`… (+N linhas)`), com cabeçalho `arquivo:linha nome`. Se o arquivo mudou e a unidade não
existe mais com aquele hash, diz isso naquele membro. Id desconhecido: erro de tool.

## Tool `ignore_cluster` (teto 100 tokens)

Parâmetros: `cluster_id`, `reason` (obrigatório, não vazio). Devolve
`cluster c3fa91b ignorado: "<reason>"`. É a única tool que escreve algo por pedido do
Claude, e escreve só em `.code-health/health.db`.

## `health_summary` e snapshot

`health_summary` ganha `Duplicação semântica: N clusters abertos (duplicates_semantic)`.
`snapshot` grava `clusters_open`.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Testes com vetores sintéticos: union-find (pares a-b, b-c, d-e → dois clusters),
   ordem, `members_key` independente da ordem, filtros (contido, sobreposto, jscpd), id
   curto estável entre duas execuções.
3. Testes de triagem: ignorado não volta; com um membro a mais do mesmo arquivo continua
   escondido; com membro novo de outro arquivo volta; cluster que sumiu vira `resolvido`
   no snapshot seguinte.
4. Teste no `mini` (`#[ignore]`, com Ollama): o par `sum_even` (laço em `b.rs` ×
   iterador em `c.rs`) aparece num cluster; o `copyWith` de `model.dart` não aparece;
   `cluster_detail` mostra o código sem comentários.
5. **Critério da fase 5 da especificação:** no `zywny-aprendizado`, o operador avalia os
   20 primeiros clusters de `duplicates_semantic` e **ao menos 14** são duplicação de
   verdade. Gere a lista em `docs/calibracao/clusters-<data>.md` (formato de rótulo do
   P12), **pare** e peça a avaliação. Se der menos de 14, volte ao P12 com os rótulos
   novos (ajustar limiar ou nomes excluídos) e repita.
6. Tempos medidos (vizinhos, agrupamento, tool sem snapshot) nas notas.
7. `docs/notas/P13.md`; commit `P13: ...`.
