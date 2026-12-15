//! Tests for `loom picture`, run on the built binary.

use loom_test::TempDir;
use std::process::Command;

/// The command writes the picture, titled with the patch's name, and prints
/// its description.
#[test]
fn picture_writes_a_titled_svg() {
    let temp = TempDir::new("cli-picture");
    let out = temp.path().join("picture.svg");
    let patch = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../patch-library/patches/analog-taps.ron"
    );
    let run = |out: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_loom"))
            .args(["picture", patch, "-o"])
            .arg(out)
            .output()
            .unwrap()
    };
    let done = run(&out);
    let stdout = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let svg = std::fs::read_to_string(&out).unwrap();
    assert!(
        svg.starts_with("<svg ") && svg.contains("<title id=\"title\">"),
        "{svg}"
    );
    assert!(
        stdout.contains(" to Audio Out.") && svg.contains(stdout.trim()),
        "{stdout}"
    );

    let missing = temp.path().join("no-folder/picture.svg");
    assert!(!run(&missing).status.success());
}
