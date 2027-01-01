//! The lab owns the string controls. The keyboard adds the room, faders,
//! wheel, model switch and sostenuto. Host automation has separate IDs.
use kudelma_lab::piano::Kind;

pub(crate) const LID: usize = slot("lid");
pub(crate) const SUSTAIN: usize = slot("sustain");
pub(crate) const HARDNESS: usize = slot("hardness");
pub(crate) const SOFT: usize = slot("soft");
pub(crate) const RESONANCE: usize = slot("resonance");
pub(crate) const ACTION: usize = slot("action");
pub(crate) const SEED: usize = slot("seed");
pub(crate) const STRINGS: usize = Kind::Grand.controls().len();

pub(crate) const ROOM: usize = STRINGS;
pub(crate) const VOLUME: usize = ROOM + 1;
pub(crate) const BEND: usize = VOLUME + 1;
pub(crate) const BASS: usize = BEND + 1;
pub(crate) const MODEL: usize = BASS + 1;
pub(crate) const SOSTENUTO: usize = MODEL + 1;

/// The physical centre of each trim, in percent, followed by extra bass gain.
/// Warm follows the lab. Deep changes the hammer, board and balance together.
pub(crate) fn voicing(upright: bool, deep: bool) -> [f32; 6] {
    match (upright, deep) {
        (_, false) => {
            let kind = if upright { Kind::Upright } else { Kind::Grand };
            let d = kind.controls();
            let room = if upright { 27. } else { 46. };
            [
                d[LID].default,
                d[HARDNESS].default,
                d[RESONANCE].default,
                room,
                d[ACTION].default,
                0.,
            ]
        }
        (false, true) => [82., 49., 79., 51., 48., 0.21],
        (true, true) => [69., 46., 72., 36., 48., 0.16],
    }
}

/// Both player and plug-in use the same level taper.
pub(crate) fn gain(level: f64) -> f32 {
    (1.55 * level.clamp(0., 1.).powf(1.39)) as f32
}

/// Keep the worklet's wire order independent of the lab's control order.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) const WORKLET: [usize; 13] = [
    LID,
    SUSTAIN,
    HARDNESS,
    SOFT,
    RESONANCE,
    ACTION,
    SEED,
    ROOM,
    VOLUME,
    BEND,
    BASS,
    MODEL,
    SOSTENUTO,
];

/// Both models must agree on every position in the voice's settings array.
const fn slot(name: &str) -> usize {
    let grand = Kind::Grand.controls();
    let upright = Kind::Upright.controls();
    assert!(grand.len() == upright.len());
    let mut i = 0;
    while i < grand.len() {
        if same_name(grand[i].id, name) {
            assert!(same_name(upright[i].id, name));
            return i;
        }
        i += 1;
    }
    panic!("missing piano control")
}

/// Compare control names during constant evaluation.
const fn same_name(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a.as_bytes()[i] != b.as_bytes()[i] {
            return false;
        }
        i += 1;
    }
    true
}
