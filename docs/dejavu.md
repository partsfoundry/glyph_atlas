# DejaVu Sans Mono 2.37

The four faces the coverage tables are drawn from are in `vendor/dejavu`: `DejaVuSansMono.ttf`,
`-Bold`, `-Oblique` and `-BoldOblique`, byte for byte as DejaVu 2.37 ships them, with the
`LICENSE` of that release. They are inputs to a build-time tool, not code.
`tools/glyph_atlas_generator` rasterizes them into the tables under
`crates/glyph_atlas/coverage`, and its test fails if the tables are not exactly what it makes from
these files. The tables are what a program ships, so a program that uses `glyph_atlas` carries a
rendering of these fonts. The dependency graph of Cargo does not show them.

## Why this font

DejaVu Sans Mono is the ancestor of Menlo, the monospace font of macOS, and it is the last point in
that line where the outlines are freely licensed. Its license reserves the names "Bitstream",
"Vera", "Tavmjong Bah" and "Arev", and does not reserve "DejaVu", so a glyph can be fixed later
without a rename. It has no true italic, so the italic table is its Oblique face.

## License

The license is Bitstream Vera's (the outlines), Arev's (glyphs that Tavmjong Bah added), and the
public domain (the changes that DejaVu made). It is permissive, with these conditions:

- Every copy of a typeface carries the copyright and trademark notices and the permission notice.
- A typeface may be sold as part of a larger software package, but not by itself.
- A modified font may not have "Bitstream", "Vera", "Tavmjong Bah" or "Arev" in its name.
- The names of Gnome, the Gnome Foundation, Bitstream Inc. and Tavmjong Bah may not be used to
  advertise or otherwise promote the fonts without prior written permission.

The tables are a rendering of the fonts, and none of those names is in the name of a table. This
repository keeps the notices with the tables all the same, and a program that ships the tables
should too. The full text, which governs, is in
[THIRD-PARTY-NOTICES.md](../THIRD-PARTY-NOTICES.md).

## Checksums

The `name` table of each file holds the version string `Version 2.37`.

| file | SHA-256 |
|---|---|
| `DejaVuSansMono.ttf` | `b4a6c3e4faab8773f4ff761d56451646409f29abedd68f05d38c2df667d3c582` |
| `DejaVuSansMono-Bold.ttf` | `bce60f1b4421acd9ea51ba6623d7024ecbe6817a953e3654df62a5e6bdf8f769` |
| `DejaVuSansMono-Oblique.ttf` | `742097840c541870e8d6dc5c9b37bb1ceeea6c0dedd1d475faf903ef9df734b0` |
| `DejaVuSansMono-BoldOblique.ttf` | `91713a71d550bba22c2a6b2bb2a9ad8f9a159e12e4e9f0a5b2677998ba21213e` |

## Divergence

There is none. To change the font, replace the files, run the generator, and commit the tables with
the reason.

## BUGS

- Nothing checks these files against the release that DejaVu published. They are copies from a
  distribution that bundles DejaVu 2.37, not from the `dejavu-fonts-ttf-2.37` archive. The hashes
  above are what this repository holds, not what upstream published. A font is data, so the worst
  case is a wrong picture that the test of the generator would still call consistent.
- Nothing checks the table of hashes above against the files. A replaced font with regenerated
  tables passes every test and leaves the table stale, and only a review of the change sees it.
- The fonts carry far more glyphs than the tables hold (3,377 in the regular face against the 96
  cells of a table). The files are whole rather than subset, because a subset is a modified font
  with its own provenance question, and 1.2 MB of input is cheaper than that.
