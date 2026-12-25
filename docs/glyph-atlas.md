# The design of the coverage tables

`glyph_atlas` holds DejaVu Sans Mono as coverage tables: one byte a pixel, 0 for background and 255
for ink, in a cell 14 pixels wide and 26 high. Each face holds the 95 printable characters of ASCII
(American Standard Code for Information Interchange) and the missing-glyph box of the font, so a
face is 34,944 bytes. There are four faces: regular, bold, oblique and bold oblique.

## The rasterizer runs once, on the host

`tools/glyph_atlas_generator` rasterizes the fonts, and its output is checked in. So drawing a
glyph is a lookup and a blend. A program that draws text, and a test that predicts the picture
pixel for pixel, can each compute it on their own, and neither needs a font engine. The
alternative, a rasterizer at run time, would put an outline parser into every witness of the
picture. It would also turn a difference of one coverage value between two versions into a
mismatch with no obvious cause. With checked-in tables it is a question about one artifact: does
regenerating it give the same bytes? The test in `tests/regenerate.rs` asks exactly that.

## The blend is in linear light

`blend` takes each channel to linear light through `SRGB_TO_LINEAR`, mixes it there, and brings it
back to the nearest sRGB (standard red green blue) code. Mixing the codes directly would make light
text on a dark ground look thinner than its outline, and dark text on light look bolder, because
the codes are not proportional to light. Half coverage of white on black is half the light, which
is code 188. Mixing the codes gives 128, which is too dark.

The arithmetic is integer only. The table is a `const`, and the way back is a search of the same
table, so no second table can disagree with the first.

## Grayscale coverage

The coverage is grayscale, not subpixel. Subpixel rendering lights the red, green and blue stripes
of a panel on their own, so it depends on the order of those stripes, which a framebuffer does not
know. It also leaves colored fringes that a pixel-exact check would have to model.

## Determinism

The outlines come from `skrifa`, unhinted and in font units, and `ab_glyph_rasterizer` draws them.
Neither project promises that its output is stable, so the facts below are measurements.

- `ab_glyph_rasterizer` gave byte-identical raw `f32` coverage on aarch64 and x86_64 hosts, in two
  independent measurements. One covered 95 ASCII characters at nine sizes in four fonts, and one
  hashed 58,708 renderings in fifteen fonts.
- Its raw output is not stable across versions: 0.1.5 removed the cap of 1.0 on a coverage value.
  The same measurement found the 8-bit result unchanged. So [`quantize`] rounds to `u8` at the
  boundary, and no raw `f32` is stored.
- Versions 0.1.4 through 0.1.8 panic with an index out of bounds on some geometry. The pin is
  exactly 0.1.10.
- The pin of `skrifa` is exact too, so only a deliberate change of the pin can move an outline.

`fontdue` was the other rasterizer measured. Its default features compile a vector path on x86
only, and it differed between aarch64 and x86_64 by one 255th in a few pixels. Writing a TrueType
parser instead would cost far more than a dependency that runs only on the host.

The linear table is computed with the `powf` of the host. A host that rounds it differently at one
of the 256 points fails the same test.

[`quantize`]: ../tools/glyph_atlas_generator/src/lib.rs
