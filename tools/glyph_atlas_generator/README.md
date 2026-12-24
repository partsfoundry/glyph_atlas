# glyph_atlas_generator

[![check](https://github.com/partsfoundry/glyph_atlas/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/glyph_atlas/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/glyph_atlas/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/glyph_atlas/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/glyph_atlas#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](https://github.com/partsfoundry/glyph_atlas/blob/main/tools/glyph_atlas_generator/Cargo.toml)

The host tool that renders the coverage tables of `glyph_atlas` from the DejaVu Sans Mono faces.

It reads `vendor/dejavu` and writes the four tables in `crates/glyph_atlas/coverage` and the file
`crates/glyph_atlas/src/linear.rs`. You need it only to change a font, the cell or the tool itself.
The repository holds the output, and the test of this package fails if it differs from what the
tool makes.
The fonts have their own license: [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md).

## EXAMPLES

From the root of the repository:

```sh
cargo run -p glyph_atlas_generator             # write the tables
cargo run -p glyph_atlas_generator -- --check  # compare only
```

## Building and testing

```sh
cargo test -p glyph_atlas_generator
```

The tool runs on the host only. It has no proof harnesses.

## BUGS

- Neither `skrifa` nor `ab_glyph_rasterizer` promises stable output. The pins are exact, and a
  difference fails the test. See [the design](../../docs/glyph-atlas.md).
- The linear table uses the `powf` of the host, which a platform may round differently.
- The tool finds the repository from the location of its own package at build time, so an
  installed copy of the program does not work elsewhere.

## Minimum Rust version

Rust 1.85. Check it with `rustup toolchain install 1.85 --profile minimal`, then
`cargo +1.85 test -p glyph_atlas_generator`.

## License

Licensed under either of the MIT license (`LICENSE-MIT`) or the Apache License, Version 2.0
(`LICENSE-APACHE`), at your option.
