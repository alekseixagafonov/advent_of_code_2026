# Advent of Code 2026 in Rust

Each puzzle part is a separate Cargo binary. The filename uses `DD_PP.rs`, so `src/bin/01_01.rs` is Day 1 Part 1 and `src/bin/01_02.rs` is Day 1 Part 2. Day 1 has placeholders for both parts.

## Run a puzzle

Save your puzzle input as `inputs/day01.txt` and run either part from the project root. Both parts use the same file by default.

```sh
cargo run --bin 01_01
cargo run --bin 01_02
```

To run with a sample or a file stored elsewhere, pass its path after `--`.

```sh
cargo run --bin 01_01 -- path/to/sample.txt
```

Text files under `inputs/` are ignored by Git.

## Add a solution

Implement `solve` in the corresponding file under `src/bin/`. The runner reads the file as UTF-8 and passes its full contents to `solve` as `&str`. Return `Some(answer)` for a solved part or `None` while it is pending.

For Day 2, add `src/bin/02_01.rs` and `src/bin/02_02.rs` with `inputs/day02.txt` as their default input. Cargo discovers both binaries automatically.

```sh
cargo test
```
# advent_of_code_2026
