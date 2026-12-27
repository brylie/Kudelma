//! What a screen reader meets on the letters of phrases: a toolbar with
//! previous and next, a button for each phrase, and "+" (panel-widgets.md,
//! Letters).

use super::{Access, Action, Detail, Role, States};
use kudelma_canvas::{ADD_PHRASE, LetterPart, LettersView, NEXT_PHRASE, PREVIOUS_PHRASE};

/// The whole widget. It says when the next phrase comes.
pub(super) fn toolbar(detail: &Detail) -> Access {
    let access = Access::new(Role::Toolbar, "Phrases");
    match detail.letters.as_ref().filter(|letters| !letters.words.is_empty()) {
        Some(letters) => access.description(letters.words.clone()),
        None => access,
    }
}

/// The button of `number`.
pub(super) fn button(view: LettersView, detail: &Detail, number: usize) -> Access {
    let button = |name: String| Access::new(Role::Button, name).action(Action::Click);
    match view.part(number) {
        LetterPart::Previous => button(PREVIOUS_PHRASE.to_string()),
        LetterPart::Next => button(NEXT_PHRASE.to_string()),
        LetterPart::Phrase(phrase) => {
            let says = detail.letters.as_ref().and_then(|letters| letters.says.get(phrase));
            button(says.cloned().unwrap_or_default())
        }
        LetterPart::Add if view.has_room() => button(ADD_PHRASE.to_string()),
        LetterPart::Add => Access::new(Role::Button, ADD_PHRASE)
            .states(States {
                disabled: true,
                ..States::default()
            })
            .description(kudelma_canvas::most_phrases(view.most)),
    }
}
