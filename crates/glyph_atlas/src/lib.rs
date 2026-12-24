//! **An anti-aliased monospace font, and the arithmetic that turns a character into pixels**:
//! DejaVu Sans Mono at a 14x26 cell, its four faces as coverage tables, and a pure function from
//! `(character, x, y, fg, bg)` to a color.
//!
//! The tables under `coverage/` are the output of `tools/glyph_atlas_generator`, one byte of
//! coverage a pixel, and that generator's test fails unless they are what it makes from
//! `vendor/dejavu`, byte for byte. A font is parsed and rasterized once, on the host, so drawing a
//! glyph here is a lookup and a blend in linear light, with no parser, no float and no dependency.
//! A program that draws text and a test that predicts the picture call the same function and agree
//! to the pixel. The reasons for this design are in
//! [`docs/glyph-atlas.md`](https://github.com/partsfoundry/glyph_atlas/blob/main/docs/glyph-atlas.md).
//!
//! The tables are a rendering of the DejaVu fonts, which have their own license:
//! [`THIRD-PARTY-NOTICES.md`](https://github.com/partsfoundry/glyph_atlas/blob/main/THIRD-PARTY-NOTICES.md).
//! Where the fonts come from is in
//! [`docs/dejavu.md`](https://github.com/partsfoundry/glyph_atlas/blob/main/docs/dejavu.md).
//!
//! # Examples
//!
//! The baseline sits [`ASCENT`] rows down, so an `L`'s foot is the row just above it, and its stem
//! is on the left:
//!
//! ```
//! use glyph_atlas::{ASCENT, CELL_W, REGULAR};
//!
//! let ink = |x: u32, y: u32| REGULAR.coverage('L', x, y) > 128;
//! assert!((0..CELL_W).filter(|&x| ink(x, ASCENT - 1)).count() >= 6, "the foot runs along the baseline");
//! assert!(!ink(CELL_W / 2 + 3, ASCENT - 8), "and above it the right half is empty");
//! assert!(ink(4, ASCENT - 8), "while the stem is on the left");
//! assert!((0..CELL_W).all(|x| !ink(x, ASCENT)), "nothing of an L is below the baseline");
//! ```

//! # BUGS
//!
//! - The repertoire is printable ASCII (American Standard Code for Information Interchange).
//!   Everything else draws the font's own missing-glyph box. A bigger repertoire is a bigger table,
//!   up to the point (all of Unicode) where it is a different design.
//! - A glyph is clipped to its cell. The oblique faces lean up to 1.2 pixels past either side
//!   (`X`, `W`), which a renderer that overdraws the neighboring cells would
//!   show and these tables cut off.
//!
//! Name: provisional, for the crate and every item in it. calef names things.

#![no_std]

mod blend;
mod face;
mod geometry;
mod linear;

pub use blend::blend;
#[cfg(test)]
pub(crate) use blend::to_srgb;
pub use face::{BOLD, BOLD_OBLIQUE, Face, OBLIQUE, REGULAR};
pub use geometry::{
    ASCENT, CELL_H, CELL_W, FACE_BYTES, FIRST, GLYPHS, LAST, PIXELS_PER_EM, STRIKETHROUGH_ROW,
    UNDERLINE_ROW,
};
pub use linear::SRGB_TO_LINEAR;

#[cfg(test)]
mod tests;
