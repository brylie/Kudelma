//! The air left, the movement of the player and the length of the
//! sounding tube. The display reads the same pressure and timing as the voice.

use super::*;
use kudelma_core::WindDraw;

/// A display with one reading from the first voice.
const fn reading(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    range: DisplayRange,
) -> DisplaySpec {
    DisplaySpec {
        name,
        label,
        description,
        kind: DisplayKind::Level,
        range,
        text: None,
    }
}

/// How the stroke is going. The order matches the display's words.
#[derive(Clone, Copy, Default)]
enum State {
    #[default]
    Ready,
    Blowing,
    Shut,
    Soft,
    Inhaling,
    Endless,
}

/// Readings in the order written by Reading::write.
pub(super) const DISPLAYS: [DisplaySpec; 6] = [
    reading(
        "air_pressure",
        "Air pressure",
        "Pressure at the mouth, after the tongue and key strength.",
        DisplayRange::UNIT,
    ),
    reading(
        "air_left",
        "Air left",
        "Seconds left at the current flow on a finite breath.",
        DisplayRange {
            min: 0.0,
            max: LONGEST,
            unit: "s",
            format: DisplayFormat::Number { decimals: 1 },
        },
    ),
    reading(
        "air_used",
        "Air used",
        "Share of the current breath already used.",
        DisplayRange::UNIT,
    ),
    reading(
        "movement",
        "Movement",
        "Opening or position of the moving part shown beside the air supply.",
        DisplayRange::UNIT,
    ),
    reading(
        "tube_length",
        "Tube length",
        "Sounding length within the instrument's usual range. Lower notes use more of the tube.",
        DisplayRange::UNIT,
    ),
    reading(
        "breath_state",
        "Breath state",
        "What the player is doing now.",
        DisplayRange {
            min: 0.0,
            max: 5.0,
            unit: "",
            format: DisplayFormat::Choices(&[
                "Ready",
                "Playing",
                "Reed shut",
                "Too soft to sound",
                "Breathing in",
                "Endless",
            ]),
        },
    ),
];

/// Only the duduk gives a combined bend of the bridle, lip and finger.
pub(super) const DUDUK_DISPLAYS: [DisplaySpec; 7] = {
    let [a, b, c, d, e, f] = DISPLAYS;
    [
        a,
        b,
        c,
        d,
        e,
        f,
        reading(
            "bend",
            "Bend",
            "Change of pitch from bridle, lip bend and hole cover, before vibrato.",
            DisplayRange {
                min: -368.0,
                max: 248.0,
                unit: "cents",
                format: DisplayFormat::Number { decimals: 1 },
            },
        ),
    ]
};

/// The body picture is read only. The knobs and the slide move it.
pub(super) const fn face(
    shape: fn(&[f32]) -> BodyShape,
    place: fn(&[f32]) -> f32,
    shows: &'static [&'static str; 2],
    bend: bool,
) -> FaceSpec {
    FaceSpec {
        kind: FaceKind::Body,
        handles: &[],
        shows,
        reads: if bend {
            &[
                "air_pressure",
                "air_left",
                "air_used",
                "movement",
                "tube_length",
                "breath_state",
                "bend",
            ]
        } else {
            &[
                "air_pressure",
                "air_left",
                "air_used",
                "movement",
                "tube_length",
                "breath_state",
            ]
        },
        mode: Some("technique"),
        draws: FaceDraw::Body {
            shape,
            place,
            glow: None,
            swing: "air_pressure",
            rings: "air_left",
            rattle: None,
            moves: Some("air_used"),
            hardness: None,
            words: |_| BodyWords::Time("Air"),
            tones: None,
        },
    }
}

/// Additional readings on a wind body. The time and the air used take
/// the same places as the duration and position of a bow.
pub(super) const fn drawing(kind: WindKind) -> BodyShape {
    BodyShape::Wind(WindDraw {
        kind,
        movement: "movement",
        length: "tube_length",
        state: "breath_state",
        bend: if matches!(kind, WindKind::Duduk) {
            Some("bend")
        } else {
            None
        },
    })
}

/// The range that sets the ends of the picture, and the player's movement.
/// The range does not restrict which pitches the instrument can play.
pub(super) struct Action {
    range: [f32; 2],
    position: f32,
    closing: Option<f32>,
    threshold: f32,
    bend: f32,
}

impl Action {
    /// A finger, lip or hand motion, from 0 to 1.
    pub(super) fn new(range: [f32; 2], position: f32) -> Self {
        Self {
            range,
            position,
            closing: None,
            threshold: 0.0,
            bend: 0.0,
        }
    }

    /// The resting opening narrows as the pressure rises. The bassoon
    /// and duduk picture a key and a finger instead of the blades.
    pub(super) fn reed(mut self, closing: f32, threshold: f32) -> Self {
        self.closing = Some(closing);
        self.threshold = threshold;
        self
    }

    /// A bend measured on the sounding note of the duduk.
    pub(super) fn bent(mut self, cents: f32) -> Self {
        self.bend = cents;
        self
    }
}

/// Last sample of the last block. Work out the length once per block.
#[derive(Clone, Copy, Default)]
pub(super) struct Reading {
    pressure: f32,
    seconds: f32,
    used: f32,
    position: f32,
    length: f32,
    state: State,
    bend: f32,
}

impl Reading {
    /// The status describes the air that drives this stroke. Give the
    /// attack time to rise before reporting a reed that will not speak.
    pub(super) fn at(air: &Breath, play: &Play, action: Action) -> Self {
        let pressure = air.pressure / action.closing.unwrap_or(1.0);
        let state = if !play.gate {
            State::Ready
        } else if action.closing.is_some() && pressure >= 1.0 {
            State::Shut
        } else if air.inhaling() {
            State::Inhaling
        } else if air.short_note_ended() {
            State::Ready
        } else if air.age() > 0.05 && pressure < action.threshold {
            State::Soft
        } else if play.supply == Supply::Endless {
            State::Endless
        } else {
            State::Blowing
        };
        let [low, high] = action.range;
        let length = ((low / air.hz.clamp(low, high) - low / high) / (1.0 - low / high))
            .clamp(0.0, 1.0)
            .sqrt();
        let seconds = if matches!(state, State::Blowing) {
            air.remaining().unwrap_or(0.0).min(LONGEST)
        } else {
            0.0
        };
        Self {
            pressure: pressure.min(1.0),
            seconds,
            used: air.used(),
            position: action.position.clamp(0.0, 1.0),
            length,
            state,
            bend: action.bend,
        }
    }

    /// Publish only the readings this face can show.
    pub(super) fn write(self, values: &mut [f32]) {
        if let [pressure, time, used, position, length, state, rest @ ..] = values {
            *pressure = self.pressure;
            *time = self.seconds;
            *used = self.used;
            *position = self.position;
            *length = self.length;
            *state = self.state as u8 as f32;
            if let [bend] = rest {
                *bend = self.bend;
            }
        }
    }
}
