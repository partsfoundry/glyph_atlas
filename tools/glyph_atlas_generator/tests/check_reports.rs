//! `check` names each kind of difference: a missing file, a changed length, a changed linear
//! table, a changed pixel, and a changed missing-glyph box.

use std::path::Path;

use glyph_atlas::{CELL_H, CELL_W, GLYPHS};
use glyph_atlas_generator::{LINEAR_PATH, check, outputs};

const REGULAR: &str = "crates/glyph_atlas/coverage/regular.coverage";

#[test]
#[cfg_attr(miri, ignore = "reads files, which Miri isolation refuses")]
fn check_names_what_differs() {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join("check_names_what_differs");
    let put = |path: &str, bytes: &[u8]| {
        let file = at.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    };
    let all = outputs();
    for (path, bytes) in &all {
        put(path, bytes);
    }
    assert_eq!(check(&at), None);

    let regular = &all.iter().find(|(path, _)| *path == REGULAR).unwrap().1;
    let cell = (CELL_W * CELL_H) as usize;
    // Column 3, row 2 of the second glyph, `!`, and of the last, the missing-glyph box.
    let pixel = (2 * CELL_W + 3) as usize;
    for (glyph, name) in [(1, "'!'"), (GLYPHS - 1, "the missing-glyph box")] {
        let mut changed = regular.clone();
        let i = glyph * cell + pixel;
        changed[i] ^= 0xff;
        put(REGULAR, &changed);
        assert_eq!(
            check(&at),
            Some(format!(
                "{REGULAR}: {name} differs at (3, 2): checked in {}, generated {}",
                changed[i], regular[i]
            ))
        );
    }

    put(REGULAR, &regular[1..]);
    assert_eq!(
        check(&at),
        Some(format!(
            "{REGULAR}: {} bytes checked in, the generator makes {}",
            regular.len() - 1,
            regular.len()
        ))
    );

    std::fs::remove_file(at.join(REGULAR)).unwrap();
    assert!(check(&at).unwrap().starts_with(&format!("{REGULAR}: ")));

    put(REGULAR, regular);
    put(LINEAR_PATH, b"");
    assert_eq!(
        check(&at),
        Some(format!(
            "{LINEAR_PATH}: differs from what the generator writes"
        ))
    );
}
