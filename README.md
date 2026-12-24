# glyph_atlas

An anti-aliased monospace font for code that has no font engine: DejaVu Sans Mono as coverage
tables at a 14x26 cell, and an integer blend in linear light.

| directory | what it holds |
|---|---|
| [crates/glyph_atlas](crates/glyph_atlas/README.md) | the `no_std` library, with no dependencies |
| [tools/glyph_atlas_generator](tools/glyph_atlas_generator/README.md) | the host tool that renders the tables from the fonts |
| `vendor/dejavu` | the four faces and their license |

The design is in [docs/glyph-atlas.md](docs/glyph-atlas.md), and the provenance of the fonts in
[docs/dejavu.md](docs/dejavu.md). Neither package is on crates.io.

## License

The code is licensed under either of the MIT license ([LICENSE-MIT](LICENSE-MIT)) or the Apache
License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), at your option. The fonts, and the tables
rendered from them, are under the license of DejaVu:
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
