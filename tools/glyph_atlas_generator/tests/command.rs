//! The command's exit status and what it prints for each argument that writes nothing.

use std::process::Command;

#[test]
#[cfg_attr(miri, ignore = "starts a process, which Miri cannot")]
fn the_command_reports_by_its_exit_status() {
    let run = |argument: &str| {
        Command::new(env!("CARGO_BIN_EXE_glyph_atlas_generator"))
            .arg(argument)
            .output()
            .unwrap()
    };
    assert!(run("--check").status.success());
    let refused = run("--other");
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("usage: glyph_atlas_generator"));
}
