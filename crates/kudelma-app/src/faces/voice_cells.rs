//! The voice cells' picture, live marks, and words, from their module's
//! read-out (module-faces.md, The voice cells; telemetry.md, Module
//! read-outs). Voice Merge draws them, and Voice Assigner and MIDI Note with
//! each voice's note.

use kudelma_canvas::{FacePicture, FaceValue, MAX_VOICE_CELLS, VoiceMark, VoicesLive, VoicesPicture};
use kudelma_core::{Controller, FaceDraw, FaceSpec, Followed, MAX_READOUT, ModuleId, VoiceCell, VoiceCells};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

/// The voices module `id`'s face reads now, or none when the module has not
/// run yet.
pub(crate) fn read_now(controller: &Controller, id: ModuleId, face: &FaceSpec) -> VoiceCells {
    let FaceDraw::Voices(draw) = face.draws else {
        return VoiceCells::default();
    };
    let mut words = vec![0; draw.words.min(MAX_READOUT)];
    controller.readout(id, &mut words);
    (draw.read)(&words)
}

/// What one module's cells show, kept between two wakes of the light
/// thread: the voices as last read, and which had a new note then.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Shown {
    /// The voices, as last read.
    pub cells: VoiceCells,
    /// When each voice's ring started, while it has one.
    rung: [Option<Instant>; MAX_VOICE_CELLS],
}

impl Shown {
    /// The voices alone, as before the light thread has said anything: no
    /// ring, since nothing says that a note is new.
    pub fn first(cells: VoiceCells) -> Self {
        Self {
            cells,
            rung: [None; MAX_VOICE_CELLS],
        }
    }

    /// Takes the voices as read at `now`. A voice whose count of starts
    /// moved since the last read gets a ring for `hold`. `settled` takes
    /// off every older ring, whatever this clock says: nothing changed for
    /// that long, and nothing else would wake the app to take it off.
    pub fn step(&mut self, cells: VoiceCells, now: Instant, hold: Duration, settled: bool) {
        for (voice, rung) in self.rung.iter_mut().enumerate() {
            let VoiceCell { starts, .. } = cells.cells[voice];
            if starts != 0 && starts != self.cells.cells[voice].starts {
                *rung = Some(now);
            } else if starts == 0 || settled || rung.is_some_and(|at| now.saturating_duration_since(at) >= hold) {
                *rung = None;
            }
        }
        self.cells = cells;
    }

    /// Whether voice `voice` has a ring.
    pub fn rings(&self, voice: usize) -> bool {
        self.rung[voice].is_some()
    }
}

/// The words at the face's bottom right: what goes to the output.
fn out_words(cells: &VoiceCells) -> String {
    match cells.followed {
        Followed::None => String::new(),
        Followed::One(voice) => format!("Out: voice {}", voice + 1),
        Followed::Sum => "Out: sum".to_string(),
        Followed::Average => "Out: average".to_string(),
    }
}

/// The spoken sentences that move with the voices: what goes to the output,
/// and how many notes are held, if any is.
pub(crate) fn live_words(cells: &VoiceCells) -> String {
    let out = match cells.followed {
        Followed::None => String::new(),
        Followed::One(voice) => format!("Out follows voice {}.", voice + 1),
        Followed::Sum => "Out is the sum.".to_string(),
        Followed::Average => "Out is the average.".to_string(),
    };
    let held = match cells.held() {
        0 => String::new(),
        held => format!("{held} held."),
    };
    [out, held]
        .into_iter()
        .filter(|said| !said.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether `face` names each voice's note.
pub(crate) fn names_notes(face: &FaceSpec) -> bool {
    matches!(face.draws, FaceDraw::Voices(draw) if draw.notes)
}

/// The name of `cell`'s note, or nothing before its first one.
fn note_name(cell: &VoiceCell) -> String {
    cell.pitch.map_or_else(String::new, kudelma_core::note_text)
}

/// The spoken sentence of cells that name their notes: how many notes are
/// held, then each name once, in the cells' order, or nothing with none held
/// (module-faces.md, Note names in the voice cells).
pub(crate) fn note_words(cells: &VoiceCells) -> String {
    let mut names: Vec<String> = Vec::new();
    for name in cells.voices().iter().filter(|cell| cell.held).map(note_name) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        String::new()
    } else {
        format!("{} held: {}.", cells.held(), names.join(", "))
    }
}

/// [`live`] for a module that names each voice's note. The cells say it all,
/// so it has no words under them.
pub(crate) fn live_notes(shown: &Shown) -> VoicesLive {
    VoicesLive {
        names: shown.cells.voices().iter().map(note_name).collect(),
        ..live(shown)
    }
}

/// The live marks and words of `shown`. A note shorter than the time between
/// two readings has its cell for as long as its ring.
pub(crate) fn live(shown: &Shown) -> VoicesLive {
    let mut voices = [VoiceMark::default(); MAX_VOICE_CELLS];
    for (voice, (mark, cell)) in voices.iter_mut().zip(shown.cells.voices()).enumerate() {
        let new = shown.rings(voice);
        if cell.held || new {
            *mark = VoiceMark {
                shown: true,
                new,
                carried: shown.cells.followed.carries(voice),
            };
        }
    }
    VoicesLive {
        voices,
        names: (1..=shown.cells.voices().len())
            .map(|voice| voice.to_string())
            .collect(),
        words: out_words(&shown.cells),
    }
}

/// The still picture for `count` voices, under the stable name `name`. Its
/// key moves only with those two.
pub(crate) fn value(name: String, count: usize) -> FaceValue {
    let mut hasher = std::hash::DefaultHasher::new();
    (&name, count).hash(&mut hasher);
    FaceValue {
        line: name.clone(),
        key: hasher.finish(),
        parts: vec![name],
        picture: FacePicture::Voices(VoicesPicture { count }),
        ..FaceValue::default()
    }
}

#[cfg(test)]
mod tests;
