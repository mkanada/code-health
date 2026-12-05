# Fixture `mini`: repositório de teste

Pequeno, determinístico, com problemas plantados. Usado por todos os passos.

## Rust (`rust/`, crate `mini`)

- `src/a.rs::parse_pairs` (~30 linhas): função normal de referência.
- `src/b.rs::parse_pairs_copia`: **cópia literal** de `parse_pairs` com outro nome
  → detectada pelo jscpd no **P05** (`duplicates_literal`).
- `src/b.rs::sum_even` (laço) × `src/c.rs::sum_even_iter` (iterador): fazem a
  mesma coisa de outro jeito → **duplicação semântica** no **P13**
  (`duplicates_semantic`).
- `src/orphan.rs`: **fora da árvore de módulos** (`lib.rs` não o declara)
  → `cargo-shear` no **P06** (`dead_code`).
- `Cargo.toml` depende de `itoa` **sem uso** → `cargo-shear` no **P06**.
- `src/big.rs::classifica` (~120 linhas, muitos `if`/`match`): maior função,
  mais complexa → topo de `largest_units` (**P04**) e alvo do clippy
  (`cognitive_complexity`, **P06**).

`lib.rs` declara `mod a; mod b; mod c; mod big;` — só `orphan.rs` fica fora.

## Dart (`dart/`, pacote `mini`, sem dependências externas)

- `lib/a.dart::parseLines` (~30 linhas): função normal de referência.
- `lib/b.dart::parseLinesCopia`: **cópia literal** → **P05**.
- `lib/main.dart`: importa `a.dart` (prova que `a.dart` está vivo).
- `lib/unused.dart`: **ninguém importa** → `check-unused-files` no **P07**
  (`dead_code`).
- `lib/model.dart`: `copyWith`/`==`/`hashCode`/`toJson`/`fromJson`/`toString` —
  boilerplate que **parece** duplicação mas não é → **P12/P13** devem ignorar
  (nomes excluídos, limiar por linguagem).

## Gabarito (para os testes dos próximos passos)

- Duplicações literais: `rust a.rs↔b.rs`, `dart a.dart↔b.dart`.
- Duplicação semântica: `rust b.rs::sum_even ↔ c.rs::sum_even_iter`.
- Arquivos mortos: `rust orphan.rs` (+ dependência `itoa`), `dart unused.dart`.
- Maior função: `rust big.rs::classifica` (~120 linhas).
