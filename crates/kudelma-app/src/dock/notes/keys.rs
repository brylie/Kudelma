//! The note editor's keys (note-editor.md, With the keyboard).

use super::edits::{Below, Hundredths};
use super::{Message, Nudge, Phrase, View, edits, send};
use crate::App;
use kudelma_canvas::{ZoomKey, zoom_key};
use kudelma_core::Note;
use kudelma_ui::{Out, Used};
use kudelma_ui_core::{Key, KeyEvent, Modifiers};
use std::collections::BTreeSet;

/// One key while no drag is on.
pub(super) fn key(app: &App, key: &KeyEvent, out: &mut Out<'_, crate::Message>) -> Used {
    let Some(phrase) = app.phrase() else { return Used::No };
    let view = &app.session.dock.notes;
    match key {
        KeyEvent::Released {
            key: Key::Left | Key::Right | Key::Up | Key::Down,
            ..
        } => {
            send(out, Message::KeyUp);
            Used::No
        }
        KeyEvent::Pressed {
            key,
            modifiers,
            repeat,
            text,
            ..
        } => match message(&phrase, view, key, *modifiers, *repeat, text.as_deref()) {
            Some(message) => {
                send(out, message);
                Used::Yes
            }
            None => Used::No,
        },
        _ => Used::No,
    }
}

/// What a pressed key asks.
fn message(
    phrase: &Phrase,
    view: &View,
    key: &Key,
    modifiers: Modifiers,
    repeat: bool,
    text: Option<&str>,
) -> Option<Message> {
    let plain = modifiers.none();
    // The canvas's zoom keys, for the time in view.
    match zoom_key(key, modifiers) {
        Some(ZoomKey::In) => return Some(Message::KeyZoom { closer: true }),
        Some(ZoomKey::Out) => return Some(Message::KeyZoom { closer: false }),
        _ => {}
    }
    let adds = text.is_some_and(|text| matches!(text, "+" | "=")) && !modifiers.shortcut();
    match key {
        Key::Escape if plain && view.held => return Some(Message::Hold(false)),
        // A held Space or Enter does its one thing once.
        Key::Space if plain && !repeat => return Some(Message::Play),
        Key::Up | Key::Down if view.below => return raised(view.shows, key, modifiers).map(Message::Nudge),
        Key::Enter if plain && !repeat && !view.below && view.at.is_some() => return Some(Message::Hold(!view.held)),
        Key::Delete | Key::Backspace if plain && !repeat => return Some(Message::Remove),
        _ if adds && !repeat && !view.below => return Some(Message::Add),
        _ => {}
    }
    if view.held
        && let Some(nudge) = nudge(key, modifiers)
    {
        return Some(Message::Nudge(nudge));
    }
    if let Key::Character(letter) = key
        && modifiers == Modifiers::platform_shortcut()
        && let Some(message) = on_the_selection(phrase, view, *letter)
    {
        return (!repeat).then_some(message);
    }
    let to = target(phrase.notes(), view.at, key, modifiers)?;
    // Shift adds to what is chosen.
    let mut notes = BTreeSet::from([to]);
    if modifiers.shift {
        notes.extend(&view.selected);
    }
    // At either end the key stays on its note, which is not struck again.
    let hear = !view.below && view.at != Some(to);
    Some(Message::Select {
        notes,
        at: Some(to),
        hear,
    })
}

/// What a letter does with the shortcut key: selects all, copies, cuts, pastes,
/// and repeats.
fn on_the_selection(phrase: &Phrase, view: &View, letter: char) -> Option<Message> {
    Some(match letter.to_ascii_lowercase() {
        'a' => Message::Select {
            notes: (0..phrase.notes().len()).collect(),
            at: view.at.or_else(|| edits::in_time(phrase.notes()).first().copied()),
            hear: false,
        },
        'c' => Message::Copy(false),
        'x' => Message::Copy(true),
        'v' => Message::Paste,
        'd' => Message::Repeat,
        _ => return None,
    })
}

/// What an arrow key does to the notes it holds.
fn nudge(key: &Key, modifiers: Modifiers) -> Option<Nudge> {
    if modifiers.control || modifiers.meta {
        return None;
    }
    let fine = modifiers.shift;
    Some(match key {
        Key::Left | Key::Right if modifiers.alt => Nudge::Length {
            back: *key == Key::Left,
            fine,
        },
        Key::Left | Key::Right => Nudge::Time {
            back: *key == Key::Left,
            fine,
        },
        Key::Up if modifiers.none() => Nudge::Rows(1),
        Key::Down if modifiers.none() => Nudge::Rows(-1),
        _ => return None,
    })
}

/// What Up and Down do on the bars, which show `of`.
fn raised(of: Below, key: &Key, modifiers: Modifiers) -> Option<Nudge> {
    let by = if modifiers.none() {
        Hundredths::One
    } else if modifiers == Modifiers::SHIFT {
        Hundredths::Tenth
    } else if modifiers == Modifiers::platform_shortcut() {
        Hundredths::Ten
    } else {
        return None;
    };
    Some(Nudge::Share {
        of,
        back: *key == Key::Down,
        by,
    })
}

/// The note a key goes to from the note `at`.
fn target(notes: &[Note], at: Option<usize>, key: &Key, modifiers: Modifiers) -> Option<usize> {
    let order = edits::in_time(notes);
    let (first, last) = (order.first().copied()?, order.last().copied()?);
    let far = modifiers.shortcut() && !modifiers.shift && !modifiers.alt;
    match key {
        Key::Home if modifiers.none() => return Some(first),
        Key::End if modifiers.none() => return Some(last),
        Key::Left if far => return Some(first),
        Key::Right if far => return Some(last),
        _ if modifiers.alt || modifiers.control || modifiers.meta => return None,
        _ => {}
    }
    let Some(now) = at else {
        return matches!(key, Key::Left | Key::Right | Key::Up | Key::Down).then_some(first);
    };
    let place = order.iter().position(|note| *note == now)?;
    // At either end the key stays where it is, and is still used.
    let step = |to: Option<usize>| Some(to.and_then(|to| order.get(to)).copied().unwrap_or(now));
    match key {
        Key::Left => step(place.checked_sub(1)),
        Key::Right => step(Some(place + 1)),
        Key::Up | Key::Down if modifiers.none() => Some(in_chord(notes, now, *key == Key::Up).unwrap_or(now)),
        _ => None,
    }
}

/// The next note up, or down, that sounds while note `at` does.
fn in_chord(notes: &[Note], at: usize, up: bool) -> Option<usize> {
    let now = notes[at];
    let with = notes.iter().enumerate().filter(|(other, note)| {
        let beyond = if up {
            note.pitch > now.pitch
        } else {
            note.pitch < now.pitch
        };
        let together = note.start < now.start + now.length && now.start < note.start + note.length;
        *other != at && beyond && together
    });
    let far = |note: &Note| (note.pitch - now.pitch).abs();
    with.min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))
        .map(|(other, _)| other)
}
