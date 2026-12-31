//! The wind players of the library, with the lab's controls in percent.
//! Keep the scenes and the tuning comparisons on the same voices as a patch.

use crate::instrument::{Control, Play};
use kudelma_dsp::wind::{self, Supply, Technique};

pub(crate) mod bassoon;
pub(crate) mod duduk;
pub(crate) mod flute;
pub(crate) mod horn;
pub(crate) mod oboe;
pub(crate) mod ocarina;
pub(crate) mod pan_flute;
pub(crate) mod piccolo;
pub(crate) mod recorder;
pub(crate) mod reed;
pub(crate) mod saxophone;
pub(crate) mod trombone;
pub(crate) mod trumpet;
pub(crate) mod tuba;

/// What the tongue does on a new attack. A slide keeps the first attack.
pub(crate) const TECHNIQUE: Control = Control::choice(
    "technique",
    "Technique, from the next note",
    &["Tongued", "Soft", "Accent", "Flutter", "Staccato"],
);
/// A finite breath, a drone, or a phase that shapes a held note.
pub(crate) const SUPPLY: Control = Control::choice("supply", "Air supply", &["Breathe", "Endless", "Follow"]);
/// In Follow, an LFO can take the place of the player.
pub(crate) const PHASE: Control = Control::new("phase", "Breath used in Follow", "%", [0.0, 100.0], 50.0);

/// The scene gives the phase in percent and numbers voices from zero.
/// Keep the original stream on the first voice at the usual seed.
#[inline]
pub(crate) fn stroke(note: &Play<'_>, technique: f32, supply: f32, phase: f32, seed: f32) -> wind::Play {
    wind::Play {
        hz: note.hz.clamp(wind::LOWEST_HZ, wind::HIGHEST_HZ),
        velocity: note.velocity,
        strike: note.strike,
        gate: note.gate,
        technique: Technique::ALL[technique as usize],
        supply: match supply as usize {
            1 => Supply::Endless,
            2 => Supply::Follow(f64::from(phase) / 100.0),
            _ => Supply::Turns,
        },
        seed: ((note.voice as u32) << 16) | (seed.round() as u32).saturating_sub(1),
    }
}
