# glyph_atlas

[![check](https://github.com/partsfoundry/glyph_atlas/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/glyph_atlas/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/glyph_atlas/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/glyph_atlas/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/glyph_atlas#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](https://github.com/partsfoundry/glyph_atlas/blob/main/crates/glyph_atlas/Cargo.toml)

An anti-aliased monospace font as coverage tables, for code that has no font engine.

The crate holds DejaVu Sans Mono in four faces (regular, bold, oblique and bold oblique) at a
14x26 cell, one byte of coverage a pixel. It blends a foreground over a background in linear light
with integer arithmetic. It is `no_std`, has no dependencies and uses no floating point.

The tables are a rendering of the DejaVu fonts, which have their own license:
[`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md). Read it before you ship them. See also
[the provenance of the fonts](../../docs/dejavu.md) and
[the design](../../docs/glyph-atlas.md).

## EXAMPLES

Paint one character, light on dark, into a cell of `0x00RRGGBB` pixels:

```rust
use glyph_atlas::{CELL_H, CELL_W, REGULAR};

let mut cell = [0u32; (CELL_W * CELL_H) as usize];
for y in 0..CELL_H {
    for x in 0..CELL_W {
        cell[(y * CELL_W + x) as usize] = REGULAR.cell_pixel('A', x, y, 0x00ee_e8d5, 0x0000_2b36);
    }
}
```

## Building and testing

Run these in this directory. The crate has no proof harnesses.

```sh
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

## BUGS

- The repertoire is printable ASCII (American Standard Code for Information Interchange). Every
  other character draws the missing-glyph box of the font.
- There is one cell size, 14x26.
- A glyph does not reach past its cell. The oblique faces lean up to 1.2 pixels past either side
  (`X`, `W`), and the tables do not hold that part.

## Minimum Rust version

Rust 1.85. Check it with `rustup toolchain install 1.85 --profile minimal`, then
`cargo +1.85 test`.

## License

The code is licensed under either of the MIT license (`LICENSE-MIT`) or the Apache License,
Version 2.0 (`LICENSE-APACHE`), at your option.

The coverage tables are rendered from the DejaVu fonts and are under the license of those fonts,
not under the two above: [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md). Keep that notice
with every copy of the tables. [The provenance of the fonts](../../docs/dejavu.md) lists the
conditions.
