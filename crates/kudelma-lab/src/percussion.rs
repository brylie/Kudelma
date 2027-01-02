//! The ringing bodies behind the four short percussion modules.

use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::percussion::{Body, Strike, Voice};

const HARDNESS: Control = Control::new("hardness", "Hardness", "%", [0.0, 100.0], 50.0);
const BELL: Control = Control::choice("bell", "Bell", &["Low", "High"]);
const MUTE: Control = Control::new("mute", "Mute", "%", [0.0, 100.0], 0.0);
const PAIR: Control = Control::choice("pair", "Pair", &["I", "II"]);
const POSITION: Control = Control::new("position", "Position", "%", [0.0, 100.0], 50.0);

/// A lab note sets Tune. Only the agogô has two independently ringing bodies.
macro_rules! entry {
    ($id:literal, $name:literal, $voice:ident, $control:ident, $count:literal, $tuned:expr) => {{
        const HZ: f32 = Voice::$voice.tune();
        Entry {
            id: $id,
            name: $name,
            sketch: false,
            source: "Damped modes (OpenStax, University Physics I, 2016, §15.5). Fits to VCSL strikes (2027).",
            struck: true,
            pitches: &[HZ * 0.5, HZ, HZ * 2.0],
            tuned: $tuned,
            controls: &[HARDNESS, $control],
            make: |rate| {
                Box::new(Played {
                    voice: Voice::$voice,
                    bodies: [Body::new(rate); $count],
                })
            },
        }
    }};
}

/// A pair of bells with one stick.
pub const AGOGO: Entry = entry!(
    "agogo",
    "Agogô",
    Low,
    BELL,
    2,
    Tuned::Pair(BELL.id, 1486.0 / Voice::Low.tune())
);
/// A bell that can be stopped by hand.
pub const COWBELL: Entry = entry!("cowbell", "Cowbell", Cowbell, MUTE, 1, Tuned::Partial(1.0));
/// Two different pairs of sticks.
pub const CLAVES: Entry = entry!(
    "claves",
    "Claves",
    Claves,
    PAIR,
    1,
    Tuned::Pair(PAIR.id, 2352.0 / Voice::Claves.tune())
);
/// A hollow wooden block.
pub const WOODBLOCK: Entry = entry!("woodblock", "Woodblock", Woodblock, POSITION, 1, Tuned::Partial(1.0));

/// One player of a single body or a joined pair.
struct Played<const N: usize> {
    voice: Voice,
    bodies: [Body; N],
}

impl<const N: usize> Instrument for Played<N> {
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [hardness, touch] = play.settings();
        let mute = if self.voice == Voice::Cowbell {
            touch / 100.0
        } else {
            0.0
        };
        if play.strike {
            let voice = match self.voice {
                Voice::Low if touch >= 0.5 => Voice::High,
                Voice::Claves if touch >= 0.5 => Voice::ClavesII,
                other => other,
            };
            let hit = Strike {
                voice,
                hz: play.hz,
                velocity: play.velocity,
                hardness: hardness / 100.0,
                position: if voice == Voice::Woodblock { touch / 100.0 } else { 0.5 },
            };
            self.bodies[usize::from(voice == Voice::High)].strike(hit, mute);
        }
        self.bodies.iter_mut().map(|body| body.tick(mute)).sum()
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}

#[cfg(test)]
mod tests;
