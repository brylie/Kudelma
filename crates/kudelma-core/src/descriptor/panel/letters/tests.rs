use super::*;
use crate::descriptor::fixtures::*;

/// Letters on a module whose picture has no phrases that take turns are refused:
/// they would have nothing to press.
#[test]
fn letters_need_phrases_that_take_turns() {
    let letters = Widget::letters(0, 0, "count");
    assert_eq!(letters.kind, WidgetKind::Letters);
    assert!(!letters.is_control());
    assert!(NAMED.check_letters("count").is_err());
    assert_eq!(NAMED.phrases().map(|(_, count, _)| count), None);
    assert_eq!(NAMED.phrase_count(&[]), 0);
    assert_eq!(NAMED.phrase_of_length("count"), None);
}
