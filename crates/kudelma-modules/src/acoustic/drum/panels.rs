//! Every drum has the same first three knobs and the same output strip.

use super::*;
use cymbals::Instrument as Metal;
use percussion::Voice;
use skins::Instrument as Skin;

/// A linear control, before adding its unit and taper.
const fn control(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    min: f32,
    max: f32,
    default: f32,
    unit: &'static str,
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

/// A share of the way from one sound to another.
const fn share(name: &'static str, label: &'static str, description: &'static str, default: f32) -> ParamSpec {
    control(name, label, description, 0.0, 1.0, default, "").percent()
}

/// Tuning of a skin with no pitch cable.
const fn skin_tune(kind: Skin) -> ParamSpec {
    let hz = kind.usual_hz();
    control(
        "tune",
        "Tune",
        "The note of the skin with no cable in Pitch.",
        hz * 0.5,
        hz * 2.0,
        hz,
        "Hz",
    )
    .logarithmic()
    .smooth(GLIDE)
}

/// The envelope uses the same stage numbers as the shared DSP.
fn contour(params: &[f32]) -> Contour {
    let mut line = Contour::new(2.0);
    line.push(ContourStage::new(ContourPart::Attack, params[ATTACK], 0.0, 1.0, true));
    line.push(ContourStage::new(ContourPart::Decay, params[DECAY], 1.0, 0.0, true));
    line
}

static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Contour,
    handles: &[],
    shows: &[],
    reads: &["place"],
    mode: None,
    draws: FaceDraw::Contour(ContourDraw {
        contour,
        parts: &[],
        says: &["attack", "decay"],
        height: None,
        place: "place",
        band: 2,
        level: Some("gain"),
        target: None,
    }),
};
const GATE: PortSpec = PortSpec {
    name: "gate",
    label: "Gate",
    signal: SignalType::Gate,
    description: "A rising edge plays one stroke. Holding the gate does not lengthen it.",
    default: PortDefault::Value(0.0),
    range: PortRange::Signal,
    channels: Channels::Downmix,
};
const VELOCITY: PortSpec = PortSpec {
    name: "velocity",
    label: "Velocity",
    description: "The strength of the stroke, read on the rising edge. Zero skips it.",
    signal: SignalType::Modulation,
    default: PortDefault::Value(1.0),
    range: PortRange::Span(0.0, 1.0),
    channels: Channels::Downmix,
};
const PITCH: PortSpec = PortSpec {
    name: "pitch",
    label: "Pitch",
    description: "Sets the note in place of Tune. Zero is middle C and 0.1 is an octave higher.",
    signal: SignalType::Pitch,
    ..GATE
};
const OPEN: PortSpec = PortSpec {
    name: "open",
    label: "Open",
    description: "Replaces Open. Raise it to separate the plates. Drop to zero to choke a ringing hit.",
    default: PortDefault::Value(0.0),
    ..VELOCITY
};
const OUTPUT: PortSpec = PortSpec {
    name: "out",
    label: "Out",
    signal: SignalType::Audio,
    description: "The complete stroke after the envelope, level and pan.",
    channels: Channels::Stereo,
    ..GATE
};
const SKIN_PORTS: &[PortSpec] = &[PITCH, GATE, VELOCITY];

const SWEEP: ParamSpec = control(
    "sweep",
    "Sweep",
    "How far a hard hit falls in pitch. Zero keeps the note steady.",
    0.0,
    3.0,
    1.0,
    "",
)
.smooth(GLIDE);
const RING: ParamSpec = control(
    "ring",
    "Ring",
    "How long the skin rings freely, before the envelope. Two doubles the time.",
    0.2,
    3.0,
    1.0,
    "",
)
.logarithmic()
.smooth(GLIDE);
const DAMP: ParamSpec = share(
    "damp",
    "Damp",
    "Pressure on the skin. Press harder to muffle the ringing modes.",
    0.0,
)
.smooth(GLIDE);
const HARD: ParamSpec = share(
    "hardness",
    "Hardness",
    "How hard the hand or beater feels on the next stroke. Harder brings out high tones.",
    0.5,
);
const POSITION: ParamSpec = share(
    "position",
    "Position",
    "Where the next stroke lands, from the rim to the centre.",
    0.5,
);
const NOISE: ParamSpec = share("noise", "Noise", "How loud the wires under the skin are.", 0.6).smooth(GLIDE);
const TENSION: ParamSpec = share(
    "tension",
    "Tension",
    "Tighter wires need a harder stroke and stop sooner.",
    0.4,
)
.smooth(GLIDE);
const HOOP: ParamSpec = share(
    "hoop",
    "Hoop",
    "Move the stick onto the metal hoop to bring out the crack.",
    0.8,
);
const STROKE: ParamSpec = control(
    "stroke",
    "Stroke",
    "Choose the touch for the next stroke.",
    0.0,
    2.0,
    1.0,
    "",
)
.integer()
.choices(&["Bass", "Tone", "Slap"]);
const PAIR: ParamSpec = control(
    "stroke",
    "Stroke",
    "Choose the head and the touch for the next stroke.",
    0.0,
    3.0,
    0.0,
    "",
)
.integer();

const DISPLAYS: &[DisplaySpec] = &[
    DisplaySpec {
        name: "gain",
        label: "Gain",
        description: "Level of the latest stroke's envelope.",
        kind: DisplayKind::Level,
        range: DisplayRange::UNIT,
        text: None,
    },
    DisplaySpec {
        name: "place",
        label: "Place",
        description: "Progress through the latest stroke. Zero is idle, two starts attack and four starts decay.",
        kind: DisplayKind::Voices,
        range: DisplayRange {
            min: 0.0,
            max: 5.0,
            unit: "",
            format: DisplayFormat::Number { decimals: 2 },
        },
        text: None,
    },
];

/// The common attack includes a true zero for a sharp transient.
const RISE: ParamSpec = control(
    "attack",
    "Attack",
    "Time to rise to full level. Zero lets the whole impact through.",
    0.0,
    0.1,
    0.0,
    "s",
)
.time()
.smooth(GLIDE);

/// Time to silence, including all the non-pitched parts of the hit.
const fn decay(seconds: f32) -> ParamSpec {
    control(
        "decay",
        "Decay",
        "Time from full level to silence for the entire hit. The drum may fall silent sooner.",
        0.005,
        12.0,
        seconds,
        "s",
    )
    .logarithmic()
    .smooth(GLIDE)
}

/// Six decibels of headroom above the usual unity gain.
const VOLUME: ParamSpec = control(
    "level",
    "Level",
    "Volume of the complete hit.",
    0.0,
    1.995_262_3,
    1.0,
    "",
)
.decibels()
.smooth(GLIDE);
const TOUCH: ParamSpec = share(
    "variation",
    "Variation",
    "How much the next hit can differ in touch and strength.",
    0.5,
);

/// Only the voice-specific controls change. Centre the same row of
/// three knobs and a five-unit Seed box below them throughout the kit.
macro_rules! piece {
    ($id:ident, $streams:ident, $slug:literal, $name:literal, $description:literal, $ports:expr, $tune:expr,
     $decay:literal, [$($extra:expr),*], [$($widget:expr),*], |$rate:ident| [$($body:expr),+] $(, extra_width $more:literal)?) => {
        #[doc = $description]
        pub static $id: ModuleDescriptor = {
            const WIDTH: u8 = 15 $(+ $more)?;
            const INSET: u8 = (WIDTH - 14) / 2;
            const PARAMS: &[ParamSpec] = &[
                $tune, RISE, decay($decay), VOLUME,
                crate::mix::PAN.params[param_index!(crate::mix::PAN, "pan")],
                TOUCH, seed_param("Picks a repeatable pattern of small differences between hits."),
                $($extra),*
            ];
            ModuleDescriptor {
                id: concat!("core.acoustic.", $slug),
                version: 1,
                name: $name,
                description: $description,
                category: "Acoustic",
                family: kudelma_core::Family::Sources,
                inputs: $ports,
                outputs: &[OUTPUT],
                params: PARAMS,
                role: ModuleRole::Dsp(|config| {
                    let $rate = config.sample_rate;
                    let ports = [kudelma_core::input_index!($id, "gate"), kudelma_core::input_index!($id, "velocity")];
                    Box::new(Player::<_, { PARAMS.len() }, _>::new(config, &$streams, ports, [$($body),+]))
                }),
                panel: Panel::new(WIDTH, 12, &[
                    Widget::face(0, 0, WIDTH, 6, &FACE),
                    Widget::knob(0, 6, "tune"),
                    Widget::knob(3, 6, "attack"),
                    Widget::knob(6, 6, "decay"),
                    $($widget,)*
                    Widget::knob(INSET, 9, "level"),
                    Widget::knob(INSET + 3, 9, "pan"),
                    Widget::knob(INSET + 6, 9, "variation"),
                    Widget::number(INSET + 9, 9, "seed"),
                ]),
                displays: DISPLAYS,
                data: &[],
                roles: &[],
            }
        };
        pub(crate) const $streams: Streams = Streams::of(&$id, 2);
    };
}

/// A centre hit bends less than the maximum stretch of the tom.
const fn sweep(kind: Skin) -> ParamSpec {
    match kind {
        Skin::Tom => ParamSpec { default: 0.4, ..SWEEP },
        _ => SWEEP,
    }
}

/// Keep skin controls in one order so the head reads the same indices.
macro_rules! skin {
    ($id:ident,$streams:ident,$slug:literal,$name:literal,$description:literal,$kind:ident,$time:literal,$a:literal $(=> $caption:literal)?,$b:literal) => {
        piece!(
            $id,
            $streams,
            $slug,
            $name,
            $description,
            SKIN_PORTS,
            skin_tune(Skin::$kind),
            $time,
            [sweep(Skin::$kind), RING, DAMP, OCTAVE, HARD, POSITION],
            [Widget::knob(9, 6, $a)$(.captioned($caption))?, Widget::knob(12, 6, $b)],
            |rate| [Head::new(rate, Skin::$kind, false)]
        );
    };
}
skin!(
    KICK,
    KICK_STREAMS,
    "kick",
    "Kick",
    "A short, deep kick with a beater click and a falling pitch.",
    KickDrum,
    0.6,
    "sweep",
    "hardness"
);
skin!(
    TOM,
    TOM_STREAMS,
    "tom",
    "Tom",
    "A tom that bends down to its note after a hard strike.",
    Tom,
    1.0,
    "sweep",
    "position"
);
skin!(
    BASS_DRUM,
    BASS_DRUM_STREAMS,
    "bass-drum",
    "Concert Bass Drum",
    "A wide concert drum with a deep, lingering rumble.",
    BassDrum,
    6.0,
    "position" => "Spot",
    "hardness"
);
skin!(
    TIMPANI,
    TIMPANI_STREAMS,
    "timpani",
    "Timpani",
    "A tunable kettle drum that follows Pitch while ringing.",
    Timpani,
    6.0,
    "position" => "Spot",
    "hardness"
);
skin!(
    FRAME_DRUM,
    FRAME_DRUM_STREAMS,
    "frame-drum",
    "Frame Drum",
    "A single skin on an open frame, from a round centre hit to a bright edge.",
    FrameDrum,
    2.0,
    "position" => "Spot",
    "hardness"
);
skin!(
    HAND_DRUM,
    HAND_DRUM_STREAMS,
    "hand-drum",
    "Hand Drum",
    "A hand on a goblet drum, with a low air tone under the skin.",
    HandDrum,
    1.0,
    "position" => "Spot",
    "hardness"
);
piece!(
    SNARE,
    SNARE_STREAMS,
    "snare",
    "Snare",
    "A stick on a skin with rattling wires underneath.",
    SKIN_PORTS,
    skin_tune(Skin::SnareDrum),
    0.8,
    [SWEEP, RING, DAMP, OCTAVE, HARD, POSITION, NOISE, TENSION],
    [Widget::knob(9, 6, "noise"), Widget::knob(12, 6, "tension")],
    |rate| [Head::new(rate, Skin::SnareDrum, false)]
);
piece!(
    RIM,
    RIM_STREAMS,
    "rim",
    "Rim",
    "A sharp rimshot across the skin and hoop with the wires off.",
    SKIN_PORTS,
    skin_tune(Skin::SnareDrum),
    0.4,
    [SWEEP, RING, DAMP, OCTAVE, HARD, HOOP],
    [Widget::knob(9, 6, "hoop"), Widget::knob(12, 6, "hardness")],
    |rate| [Head::new(rate, Skin::SnareDrum, true)]
);
piece!(
    DJEMBE,
    DJEMBE_STREAMS,
    "djembe",
    "Djembe",
    "A goblet drum with a deep centre bass, a ringing tone and a bright slap.",
    SKIN_PORTS,
    skin_tune(Skin::Djembe),
    1.0,
    [SWEEP, RING, DAMP, OCTAVE, STROKE],
    [Widget::select(9, 6, "stroke").wide(6)],
    |rate| [Head::new(rate, Skin::Djembe, false)]
);

/// Two ringing heads on one panel.
macro_rules! pair {
    ($id:ident,$streams:ident,$slug:literal,$name:literal,$description:literal,$high:ident,$low:ident,$time:literal,$choices:expr) => {
        piece!(
            $id,
            $streams,
            $slug,
            $name,
            $description,
            SKIN_PORTS,
            skin_tune(Skin::$high),
            $time,
            [
                SWEEP,
                RING,
                DAMP,
                OCTAVE,
                PAIR.choices($choices),
                control(
                    "low_tune",
                    "Low tune",
                    "The lower head's note. With a pitch cable, the two knobs set the interval.",
                    40.0,
                    800.0,
                    Skin::$low.usual_hz(),
                    "Hz"
                )
                .logarithmic()
                .smooth(GLIDE)
            ],
            [Widget::select(9, 6, "stroke").wide(6)],
            |rate| [
                Head::new(rate, Skin::$high, false),
                Head::new(rate, Skin::$low, false)
            ]
        );
    };
}
pair!(
    BONGO,
    BONGO_STREAMS,
    "bongo",
    "Bongo",
    "Two small drums. Play an open or muted stroke on either head.",
    Macho,
    Hembra,
    0.7,
    &["High open", "High mute", "Low open", "Low mute"]
);
pair!(
    TABLA,
    TABLA_STREAMS,
    "tabla",
    "Tabla",
    "A tuned treble drum and a bass drum. Play Na and Tin on the dayan or Ge and Ke on the bayan.",
    Dayan,
    Bayan,
    1.5,
    &["Na", "Tin", "Ge", "Ke"]
);

piece!(
    CLAP,
    CLAP_STREAMS,
    "clap",
    "Clap",
    "A palm impact or a group of hands landing a little apart.",
    &[GATE, VELOCITY],
    control(
        "tune",
        "Tune",
        "The palm resonance of the next clap.",
        300.0,
        2400.0,
        1370.0,
        "Hz"
    )
    .logarithmic(),
    0.35,
    [
        control(
            "spacing",
            "Spacing",
            "The gap between hands in the next group.",
            0.002,
            0.035,
            0.011,
            "s"
        )
        .logarithmic(),
        share("spread", "Spread", "From one pair of hands to a loose group.", 0.6)
    ],
    [Widget::knob(9, 6, "spacing"), Widget::knob(12, 6, "spread")],
    |rate| [clap::Clap::new(rate, 1)]
);

/// Each cymbal has its own tuning reference and touch.
macro_rules! plate {
    ($id:ident,$streams:ident,$slug:literal,$name:literal,$description:literal,$kind:ident,$hz:literal,$time:literal,$ports:expr,$control:expr) => {
        piece!(
            $id,
            $streams,
            $slug,
            $name,
            $description,
            $ports,
            control(
                "tune",
                "Tune",
                "Reference frequency that moves all the metal's resonances together.",
                $hz * 0.65,
                $hz * 1.55,
                $hz,
                "Hz"
            )
            .logarithmic()
            .smooth(GLIDE),
            $time,
            [
                share(
                    "position",
                    "Position",
                    "From the inner bow to the edge of the plate.",
                    cymbals::Settings::usual(Metal::$kind).place
                ),
                $control.smooth(GLIDE)
            ],
            [Widget::knob(9, 6, $control.name), Widget::knob(12, 6, "position")],
            |rate| [Plate::new(rate, Metal::$kind, $hz)]
        );
    };
}
plate!(
    HAT,
    HAT_STREAMS,
    "hat",
    "Hat",
    "A hi-hat that closes on a ringing hit. Patch Open to play the pedal.",
    HiHat,
    380.0,
    1.5,
    &[GATE, VELOCITY, OPEN],
    share(
        "open",
        "Open",
        "Separate the plates. Turn down to close and choke them.",
        0.0
    )
);
plate!(
    CRASH,
    CRASH_STREAMS,
    "crash",
    "Crash",
    "A light cymbal with a broad, noisy edge stroke.",
    Crash,
    210.0,
    4.0,
    &[GATE, VELOCITY],
    share(
        "wash",
        "Wash",
        "How much hiss fills the gaps between the partials.",
        0.5
    )
);
plate!(
    RIDE,
    RIDE_STREAMS,
    "ride",
    "Ride",
    "A heavier cymbal with a clear stick attack and a ringing bell.",
    Ride,
    260.0,
    5.0,
    &[GATE, VELOCITY],
    share("bell", "Bell", "How strongly the stick brings out the bell.", 0.5)
);

/// A two-octave transposition of the measured set of modes.
const fn tuning(voice: Voice, description: &'static str) -> ParamSpec {
    let hz = voice.tune();
    control("tune", "Tune", description, 0.5 * hz, 2.0 * hz, hz, "Hz").logarithmic()
}

piece!(
    AGOGO,
    AGOGO_STREAMS,
    "agogo",
    "Agogô",
    "Two joined metal bells. Strike either one while the other rings.",
    &[GATE, VELOCITY],
    tuning(Voice::Low, "The low bell's pitch. The high bell follows at the same interval."),
    0.8,
    [
        HARD,
        control("bell", "Bell", "Which bell the stick strikes next.", 0.0, 1.0, 0.0, "").integer().choices(&["Low", "High"])
    ],
    [Widget::knob(9, 6, "hardness"), Widget::two_way(12, 6, "bell").wide(6)],
    |rate| [Struck::new(rate, Voice::Low), Struck::new(rate, Voice::High)],
    extra_width 3
);

piece!(
    COWBELL,
    COWBELL_STREAMS,
    "cowbell",
    "Cowbell",
    "A stick strikes a metal bell. Press a hand against the bell to stop it.",
    &[GATE, VELOCITY],
    tuning(Voice::Cowbell, "The low tone of the next strike."),
    0.5,
    [
        HARD,
        share(
            "mute",
            "Mute",
            "Hand pressure on the bell. Turn it up to stop a ringing hit.",
            0.0
        )
        .smooth(GLIDE)
    ],
    [Widget::knob(9, 6, "hardness"), Widget::knob(12, 6, "mute")],
    |rate| [Struck::new(rate, Voice::Cowbell)]
);

piece!(
    CLAVES,
    CLAVES_STREAMS,
    "claves",
    "Claves",
    "Two wooden sticks. Choose a pair with two close tones or a higher, clearer note.",
    &[GATE, VELOCITY],
    tuning(Voice::Claves, "The main tone of the first pair. The second pair follows higher."),
    0.35,
    [
        HARD,
        control("pair", "Pair", "Which pair of sticks plays next.", 0.0, 1.0, 0.0, "").integer().choices(&["I", "II"])
    ],
    [Widget::knob(9, 6, "hardness"), Widget::two_way(12, 6, "pair").wide(6)],
    |rate| [Struck::new(rate, Voice::Claves)],
    extra_width 3
);

piece!(
    WOODBLOCK,
    WOODBLOCK_STREAMS,
    "woodblock",
    "Woodblock",
    "A hollow wooden block. Strike nearer the edge to bring out the click.",
    &[GATE, VELOCITY],
    tuning(Voice::Woodblock, "The hollow tone of the next hit."),
    0.35,
    [
        HARD,
        share(
            "position",
            "Position",
            "Where the stick lands, from the edge to the centre.",
            0.5
        )
    ],
    [Widget::knob(9, 6, "hardness"), Widget::knob(13, 6, "position")],
    |rate| [Struck::new(rate, Voice::Woodblock)],
    extra_width 1
);
