//! Only the controls and connections shared by the twelve wind players.

use super::*;

/// A key plays a note. A shared phase can lead the player's breathing.
pub(super) const INPUTS: [PortSpec; 4] = [
    PortSpec {
        name: "pitch",
        label: "Pitch",
        signal: SignalType::Pitch,
        description: "Sounding pitch, with 0 at middle C and +0.1 one octave up. Change it with Gate \
            high to slur.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::Downmix,
    },
    PortSpec {
        name: "gate",
        label: "Gate",
        signal: SignalType::Gate,
        description: "The player starts a note when Gate rises and releases air when it falls.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::Downmix,
    },
    PortSpec {
        name: "velocity",
        label: "Velocity",
        signal: SignalType::Modulation,
        description: "Key strength from 0 to 1. A gentle key uses less air, starts more softly and \
            changes the tone.",
        default: PortDefault::Value(1.0),
        range: PortRange::Span(0.0, 1.0),
        channels: Channels::Downmix,
    },
    PortSpec {
        name: "lungs",
        label: "Lungs",
        signal: SignalType::Phase,
        description: "A phase from 0 to 1 leads the breath, with the last tenth for breathing in. \
            Gate still starts and stops the note.",
        default: PortDefault::OwnPhase,
        range: PortRange::Signal,
        channels: Channels::Downmix,
    },
];

/// The sound and the two ways another player can follow this one.
pub(super) const OUTPUTS: [PortSpec; 3] = [
    PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "The sound, one channel for each voice.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    },
    PortSpec {
        name: "breath",
        label: "Breath",
        signal: SignalType::Phase,
        description: "How much air the player has used, from 0 to 1. This follows Lungs when \
            connected and stays at 0 on Endless without a cable.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    },
    PortSpec {
        name: "turn",
        label: "Turn",
        signal: SignalType::Gate,
        description: "One trigger when the player starts to breathe in on a held key. A low Gate \
            keeps Turn silent even while Lungs moves.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    },
];

/// A stroke belongs to a note. Another selection applies on the next attack.
pub(super) const TECHNIQUE: ParamSpec = ParamSpec {
    name: "technique",
    label: "Technique",
    description: "How the next key speaks. Tongued starts clearly, Soft builds gradually, Accent \
            adds pressure for 100 ms, Flutter rolls the tongue at 22 Hz and Staccato cuts \
            the air after 150 ms.",
    min: 0.0,
    max: 4.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.choices(&["Tongued", "Soft", "Accent", "Flutter", "Staccato"]);

/// The choice applies to a voice that has no external leader.
pub(super) const LENGTH: ParamSpec = ParamSpec {
    name: "breath_length",
    label: "Breath length",
    description: "Turns leaves a 180 ms pause to take a breath when the air runs out. Endless \
            holds a drone. A cable on Lungs leads either way.",
    min: 0.0,
    max: 1.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.choices(&["Turns", "Endless"])
.unplugged(
    "lungs",
    &[
        "the player takes a breath when the air runs out",
        "the air lasts as long as the note",
    ],
    &[],
)
.cable_does("leads the breath while Gate is high")
.cabled_label("Led by Lungs");

/// A voice changes its stream on the next stroke, never in the middle of one.
pub(super) const SEED: ParamSpec = seed_param(
    "Chooses the small changes of pressure, tuning and air noise. Each voice has \
            its own stream. A new seed takes effect on the next note.",
);

/// A finger movement or dimension in its natural unit.
pub(super) const fn control(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    unit: &'static str,
    [min, max]: [f32; 2],
    default: f32,
) -> ParamSpec {
    ParamSpec {
        name,
        label,
        description,
        min,
        max,
        default,
        unit,
        options: ParamOptions::DEFAULT,
    }
}

/// A moving fraction of a whole. Store it as a fraction and show percent.
pub(super) const fn fraction(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    range: [f32; 2],
    default: f32,
) -> ParamSpec {
    control(name, label, description, "", range, default)
        .percent()
        .smooth(GLIDE)
}

/// On a reed, 100% is the resting closure pressure. A player can pass it.
pub(super) const fn reed_pressure(default: f32) -> ParamSpec {
    fraction(
        "pressure",
        "Pressure",
        "How hard to blow. At 100% the resting reed closes. If the note stops, move \
            back towards the middle.",
        [0.0, 1.1],
        default,
    )
}

/// Most of the player's movements run from 0 to 100%.
pub(super) const fn share(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    default: f32,
) -> ParamSpec {
    fraction(name, label, description, [0.0, 1.0], default)
}

/// A choice between two constructions of the same instrument.
pub(super) const fn pair(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    choices: &'static [&'static str; 2],
) -> ParamSpec {
    control(name, label, description, "", [0.0, 1.0], 0.0)
        .integer()
        .choices(choices)
}

/// A slight bend or a slur to the next resonance. The return is a little
/// nearer the middle so a wobble on the wheel does not keep switching notes.
pub(super) const LIP_SLUR_CONTROL: ParamSpec = fraction(
    "lip_slur",
    "Lip slur",
    "Ease the lips down or up. Pass 72% either way to reach the next resonance. \
            Come back inside 68% to return to the keyed note.",
    [-1.0, 1.0],
    0.0,
)
.signed();
