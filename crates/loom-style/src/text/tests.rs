use super::*;

/// A label that fits is left alone, and one that does not is cut with "…"
/// and then fits.
#[test]
fn a_long_label_is_cut_to_its_width() {
    assert_eq!(fit_label("Saw", 100.0, 11.0), "Saw");
    let cut = fit_label("Amplifier", 40.0, 11.0);
    assert!(cut.ends_with('…') && cut.len() > "…".len(), "{cut}");
    assert!(text_width(&cut, 11.0) <= 40.0, "{cut}");
}

/// Width grows with the size and with wider letters.
#[test]
fn width_follows_the_size_and_the_letters() {
    assert_eq!(text_width("Saw", 22.0), 2.0 * text_width("Saw", 11.0));
    assert!(text_width("MMM", 11.0) > text_width("iii", 11.0));
    assert_eq!(text_width("", 11.0), 0.0);
}
