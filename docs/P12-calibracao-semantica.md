# P12 — Calibração: limiar e modelo, com rótulos humanos

## Objetivo

Decidir, com dados do código real, **que modelo** e **que limiar** por linguagem fazem a
duplicação semântica valer a pena. É a "fase 0" da especificação, feita depois do P11
porque precisa do pipeline de embeddings. Tem uma parte humana: o operador rotula pares.

**Quem implementa não rotula os pares nem escolhe o limiar sozinho.** Prepara o
material, para, e espera o operador.

## Comando `calibrate`

```
code-health calibrate sample --model <nome> [--lang dart|rust] [--pairs 40] [--out docs/calibracao/<modelo>-<lang>.md]
code-health calibrate score  --labels docs/calibracao/<arquivo>.md
```

### `sample`

1. Garante unidades e vetores para o modelo (P10, P11).
2. Calcula a similaridade (produto escalar) de todos os pares elegíveis da linguagem,
   **descartando** pares em que uma unidade contém a outra (`parent`), pares no mesmo
   arquivo com faixas sobrepostas e pares já apontados pelo jscpd (P05).
3. Sorteia (semente fixa, gravada no arquivo) `--pairs` pares **estratificados** por
   faixa de similaridade: ¼ em `[0,97; 1]`, ¼ em `[0,94; 0,97)`, ¼ em `[0,90; 0,94)`,
   ¼ em `[0,85; 0,90)`. Faixa sem pares suficientes: completa com a vizinha e anota.
4. Escreve um Markdown para rotular, um par por seção, **sem mostrar a similaridade**
   (para não influenciar o operador; ela fica num comentário HTML no fim da seção):

   ````markdown
   ## Par 7
   rótulo: ?            <!-- escreva: dup | parecido | não -->
   A: lib/x.dart:120 · Foo.bar · `Future<void> bar(int a)`
   ```dart
   ...corpo normalizado, até 40 linhas...
   ```
   B: lib/y.dart:44 · Baz.qux · ...
   ```dart
   ...
   ```
   <!-- sim=0.9431 a=<hash> b=<hash> -->
   ````

   Rótulos: `dup` (duplicação de verdade, vale refatorar), `parecido` (semelhante, mas
   não vale unificar) e `não`.

### `score`

Lê o arquivo rotulado e, para cada limiar de 0,85 a 0,99 em passos de 0,01, calcula
precisão (`dup` / pares com sim ≥ limiar) e quantos `dup` ficariam de fora. Imprime a
tabela e sugere o menor limiar com precisão ≥ 0,7 (o critério de pronto da fase 5 da
especificação é 14 de 20 = 70%). Pares com `?` são ignorados e contados.

## Modelos a comparar

Os que o P01 achou no Ollama, na ordem: `jina-embeddings-v2-base-code` (padrão da
especificação), CodeRankEmbed e, se existir, `jina-code-embeddings` (licença
CC BY-NC 4.0: anote isso, não é impedimento para uso local). **Não baixe** modelos sem
perguntar ao operador (ocupam GB). O `nomic-embed-code` (7B) fica de fora.

Opcional: rodar o `slopo` no crate Rust do `zywny-comum` para comparar os clusters dele
com os nossos (anote se fizer; ele não suporta Dart).

## Roteiro

1. Para cada modelo disponível: `calibrate sample --lang dart --pairs 40` no
   `zywny-aprendizado` e `--lang rust --pairs 20` no `zywny-comum` + `code-health`
   (use `--root`). Os arquivos vão para `docs/calibracao/` **deste** repositório.
2. **Pare.** Peça ao operador para rotular os arquivos (diga quais e quantos pares).
3. Com os rótulos: `calibrate score` em cada arquivo; monte a tabela comparativa nas
   notas (modelo × linguagem → limiar sugerido, precisão, tempo de embedding).
4. Leve a tabela ao operador; ele escolhe o modelo e os limiares. Grave a escolha como
   **padrões** do `Config` (`semantic.model`, `threshold_rust`, `threshold_dart`) e na
   especificação (seção "Duplicação semântica", nova linha "Calibração de <data>").
5. Se nenhuma combinação chegar a 70% de precisão, anote e pergunte ao operador se segue
   para o P13 com a semântica desligada por padrão.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Testes de `sample` e `score` com vetores sintéticos (sem Ollama): a estratificação
   respeita as faixas; a mesma semente dá o mesmo arquivo; pares contidos e pares do
   jscpd não aparecem; `score` lê o Markdown, ignora `?` e calcula a precisão certa num
   caso feito à mão.
3. Os arquivos de calibração existem em `docs/calibracao/`, rotulados pelo operador
   (nenhum `rótulo: ?` restante, ou os restantes explicados nas notas).
4. A tabela comparativa está nas notas, e a escolha do operador está gravada nos padrões
   do `Config` e na especificação.
5. `docs/notas/P12.md`; commit `P12: ...` (com os arquivos de calibração).
