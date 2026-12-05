# P01 — Ambiente: ferramentas, versões e amostras de saída

## Objetivo

Deixar instaladas as ferramentas externas, saber a versão e as flags **reais** de cada
uma e gravar amostras de saída em JSON. Os parsers dos passos seguintes são escritos
contra essas amostras, não contra a memória de quem implementa.

Este passo não escreve código Rust (o crate nasce no P02). Ele cria só
`tests/fixtures/outputs/` e `docs/notas/P01.md`; se o diretório `tests/` ainda não
existir, crie-o.

## Estado conhecido da máquina (04/12/2026)

- Instalados: `cargo`/`rustc` 1.95.0, `dart` 3.13.3, `git`, `claude` 2.1.335.
- Faltam: `scc`, `jscpd`, `cargo-shear`. O `go` não está instalado.
- Ollama: instalado (`~/.ollama/models` existe), serviço `systemd` desabilitado e
  parado.

## Tarefas

### 1. scc (boyter/scc)

Não use `cargo install scc`: esse crate é outra coisa. Baixe o binário do release:

```sh
mkdir -p ~/.local/bin && cd /tmp
curl -sLO https://github.com/boyter/scc/releases/latest/download/scc_Linux_x86_64.tar.gz
tar xzf scc_Linux_x86_64.tar.gz scc && mv scc ~/.local/bin/
scc --version
```

Confira que `~/.local/bin` está no `PATH`.

### 2. jscpd v5 e cargo-shear

```sh
cargo install jscpd
cargo install cargo-shear
rustup component add clippy
jscpd --version && jscpd --help > /tmp/jscpd-help.txt
cargo shear --version && cargo shear --help > /tmp/shear-help.txt
```

Leia as duas ajudas e anote nas notas as flags reais para: saída JSON, onde o
relatório JSON é gravado (arquivo ou stdout), diretório de saída, `min-tokens`,
`ignore`/padrões de exclusão, `--gitignore` (ou equivalente), formatos (linguagens).
A especificação supõe `jscpd ... --reporters json` e `cargo shear --format=json`;
confirme ou corrija.

### 3. dart_code_linter

O pacote (pub.dev, versão 4.4.5 em 04/12/2026) normalmente é dependência de
desenvolvimento do projeto analisado. **O code-health não pode alterar o projeto**,
então descubra se dá para rodar sem mexer nele:

```sh
dart pub global activate dart_code_linter
cd ~/IdeaProjects/zywny-aprendizado
dart pub global run dart_code_linter:metrics analyze lib --reporter=json > /tmp/dcl-metrics.json
dart pub global run dart_code_linter:metrics check-unused-files lib --reporter=json > /tmp/dcl-unused-files.json
dart pub global run dart_code_linter:metrics check-unused-code lib --reporter=json > /tmp/dcl-unused-code.json
```

Confira com `git status` que nada mudou no `zywny-aprendizado`. Se a forma global não
funcionar, teste `dart run dart_code_linter:metrics ...` **num projeto que já tenha o
pacote**, e anote: "precisa de dev_dependency". Nesse caso o coletor do P07 detecta e
avisa, sem instalar nada. Anote também o tempo de cada comando.

### 4. Ollama

```sh
ollama serve > /tmp/ollama.log 2>&1 &   # ou: systemctl --user start / sudo systemctl start ollama
curl -s localhost:11434/api/version
ollama list
```

Procure os nomes exatos, no registro do Ollama (ollama.com/library e busca), dos
modelos candidatos: `jina-embeddings-v2-base-code`, CodeRankEmbed e, se houver,
`jina-code-embeddings`. Baixe o primeiro que existir (`ollama pull <nome>`) e teste:

```sh
curl -s localhost:11434/api/embed -d '{"model":"<nome>","input":["fn a() {}","int b() => 1;"]}' \
  | python3 -c "import json,sys; d=json.load(sys.stdin); v=d['embeddings']; print(len(v), len(v[0]), sum(x*x for x in v[0]))"
```

Anote: nome exato, dimensão do vetor, se a norma ao quadrado dá ~1,0 (se não der, o
P11 normaliza) e o tempo de 1 lote de 32 trechos de ~30 linhas. **Não escolha o modelo
final aqui**; isso é o P12. Se o Ollama não subir, pare e pergunte ao operador.

### 5. Amostras de saída

Grave em `tests/fixtures/outputs/` (o crate ainda não existe; crie as pastas):

| Arquivo | Comando | Onde rodar |
|---|---|---|
| `scc-by-file.json` | `scc --by-file --format json` | `~/IdeaProjects/zywny-comum` |
| `jscpd.json` | o comando de relatório JSON do jscpd com `--min-tokens 50` | `~/IdeaProjects/zywny-comum/lib` |
| `clippy.jsonl` | `cargo clippy --message-format=json -- -W clippy::cognitive_complexity -W clippy::too_many_lines` | `~/IdeaProjects/zywny-comum/native/zywny_audio` (ou um crate pequeno; ver nota) |
| `cargo-shear.json` | `cargo shear --format=json` (ou o equivalente real) | o mesmo crate |
| `dart-analyze.json` | `dart analyze --format=json` | `~/IdeaProjects/zywny-comum` |
| `dcl-metrics.json`, `dcl-unused-files.json`, `dcl-unused-code.json` | os da tarefa 3 | `~/IdeaProjects/zywny-comum` |
| `git-numstat.txt` | `git log --since=90.days --numstat --format='--%H%x09%ct'` | `~/IdeaProjects/zywny-comum` |
| `ollama-embed.json` | o `curl` da tarefa 4 com 2 entradas | — |

Reduza cada amostra para **no máximo ~200 KB**, mantendo a estrutura (corte arrays,
não campos). Se o `cargo clippy` compilar código dentro do repositório medido, use
`CARGO_TARGET_DIR=/tmp/ch-target` para não criar `target/` lá; anote isso, porque o
coletor do P06 fará o mesmo.

Para cada amostra, escreva nas notas um **resumo do esquema**: os campos que o
code-health vai ler (nome, tipo, exemplo). Exemplo do formato esperado:

```
scc-by-file.json: array de linguagens
  Name: string ("Dart"), Code: int, Complexity: int, Count: int (arquivos)
  Files: array de { Location: string (relativo), Filename, Lines, Code, Comment, Blank, Complexity }
```

## Critérios de sucesso

1. `scc --version`, `jscpd --version`, `cargo shear --version`, `cargo clippy --version`
   e `dart --version` funcionam num terminal novo (o `PATH` está certo).
2. `curl -s localhost:11434/api/version` responde, e há ao menos um modelo de
   embedding de código baixado, cujo `/api/embed` devolve vetores.
3. Os 10 arquivos da tabela da tarefa 5 existem em `tests/fixtures/outputs/`, cada um
   não vazio, JSON válido onde é JSON (`python3 -m json.tool` ou, no `.jsonl`, linha a
   linha) e com no máximo ~200 KB.
4. `git status` em `zywny-aprendizado` e `zywny-comum` mostra **o mesmo** estado de
   antes do passo (nenhum arquivo novo ou alterado por causa das ferramentas).
5. `docs/notas/P01.md` tem: versões, flags reais do jscpd e do cargo-shear, o
   resultado do dart_code_linter (global funciona ou precisa de dev_dependency), o
   nome exato e a dimensão de cada modelo testado, os tempos medidos e o resumo do
   esquema de cada amostra.
