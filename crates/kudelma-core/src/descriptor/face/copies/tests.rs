//! The copies strip's read-out.

use super::*;

/// What is written is read back, and a read-out nobody wrote has no copy.
#[test]
fn the_words_go_round() {
    let mut now = CopiesNow::default();
    now.copies[0] = CopyNow {
        cents: -14.0,
        level: 1.0,
    };
    now.copies[1] = CopyNow {
        cents: 14.2,
        level: 0.4,
    };
    let mut words = [0; CopiesNow::WORDS];
    assert_eq!(CopiesNow::read(&words), CopiesNow::default());
    now.write(&mut words);
    assert_eq!(CopiesNow::read(&words), now);
}

/// The version moves when a copy moves, and is 0 with none.
#[test]
fn the_version_follows_the_copies() {
    let mut now = CopiesNow::default();
    assert_eq!(now.version(), 0);
    now.copies[0].level = 1.0;
    let one = now.version();
    assert_ne!(one, 0);
    now.copies[0].cents = 0.1;
    assert_ne!(now.version(), one);
}
