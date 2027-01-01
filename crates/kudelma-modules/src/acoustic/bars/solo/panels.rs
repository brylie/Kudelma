//! Panels and descriptors for the five mallet instruments.

use super::*;

const PORTS: &[PortSpec] = &[
    PortSpec {
        description: "The next note in place of Tune. Zero is middle C and 0.1 is an octave higher.",
        ..BARS.inputs[input_index!(BARS, "pitch")]
    },
    BARS.inputs[input_index!(BARS, "gate")],
    BARS.inputs[input_index!(BARS, "velocity")],
];

const OUTPUT: PortSpec = PortSpec {
    channels: Channels::Stereo,
    description: "The ringing note after Level and Pan.",
    ..BARS.outputs[output_index!(BARS, "out")]
};

/// The usual register of the instrument. A patch can play beyond it.
const fn tuning(min: f32, max: f32, default: f32) -> ParamSpec {
    ParamSpec {
        name: "tune",
        label: "Tune",
        description: "The next note when Pitch has no cable.",
        min,
        max,
        default,
        unit: "Hz",
        options: ParamOptions::DEFAULT,
    }
    .logarithmic()
}

const PLACE: ParamSpec = ParamSpec {
    name: "position",
    label: "Position",
    description: "Where the mallet lands, from the end of the bar to the middle.",
    min: 0.0,
    max: 1.0,
    default: NO_PLACE,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.percent();
const PAIRS: ParamSpec = ParamSpec {
    description: "Sets the beat of each pair of tones. The lowest pair beats about 1.4 times this fast.",
    ..BELLS.params[param_index!(BELLS, "beats")]
};
const MOTOR: ParamSpec = ParamSpec {
    name: "rate",
    label: "Rate",
    description: "How many times a second the motor opens the tubes.",
    min: 0.5,
    max: 10.0,
    default: 4.0,
    unit: "Hz",
    options: ParamOptions::DEFAULT,
}
.logarithmic()
.smooth(GLIDE);
const SWING: ParamSpec = ParamSpec {
    name: "depth",
    label: "Depth",
    description: "How far the motor closes the tubes. Zero leaves them open.",
    min: 0.0,
    max: 1.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.percent()
.smooth(GLIDE);
const VOLUME: ParamSpec = ParamSpec {
    name: "level",
    label: "Level",
    description: "The volume of the whole note.",
    min: 0.0,
    max: 1.995_262_3,
    default: 1.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.decibels()
.smooth(GLIDE);

/// Draw the fixed bar and show the next point of contact.
const fn bar(shape: fn(&[f32]) -> BodyShape) -> FaceSpec {
    FaceSpec {
        kind: FaceKind::Body,
        handles: &[],
        shows: &["position"],
        reads: &["swing", "rings"],
        mode: None,
        draws: FaceDraw::Body {
            shape,
            place: |p| 0.5 * p[POSITION],
            glow: None,
            swing: "swing",
            rings: "rings",
            rattle: None,
            moves: None,
            hardness: Some("hardness"),
            words: |_| BodyWords::Time("Rings"),
            tones: None,
        },
    }
}

static TUBE: FaceSpec = FaceSpec {
    kind: FaceKind::Body,
    handles: &[],
    shows: &["beats"],
    reads: &["swing", "rings"],
    mode: None,
    draws: FaceDraw::Body {
        shape: |_| BodyShape::Tube,
        place: |_| 0.0,
        glow: None,
        swing: "swing",
        rings: "rings",
        rattle: None,
        moves: None,
        hardness: None,
        words: |_| BodyWords::Time("Rings"),
        tones: Some(BodyTones {
            tones: |p| tones(Instrument::TubularBells, p[BEATS]),
            beats: "beats",
            hardness: "hardness",
        }),
    },
};

/// The mallet row has a fixed order. The motor occupies the two free
/// places beside the output level, pan and pedal.
macro_rules! solo {
    ($id:ident, $kind:ident, $slug:literal, $name:literal, $description:literal,
     $tune:expr, $colour:ident, $key:literal, $face:expr $(, $extra:expr, $widget:expr)*) => {
        #[doc = $description]
        pub static $id: ModuleDescriptor = {
            const PARAMS: &[ParamSpec] = &[
                $tune,
                ParamSpec {
                    description: "The mallet of the next strike. A harder mallet brings out high tones.",
                    ..BARS.params[param_index!(BARS, "hardness")]
                },
                $colour,
                BARS.params[param_index!(BARS, "ring")],
                BARS.params[param_index!(BARS, "damp")],
                VOLUME,
                crate::mix::PAN.params[param_index!(crate::mix::PAN, "pan")],
                BARS.params[param_index!(BARS, "let_ring")],
                OCTAVE,
                $($extra),*
            ];
            ModuleDescriptor {
                id: concat!("core.acoustic.", $slug),
                version: 1,
                name: $name,
                description: $description,
                category: "Acoustic",
                family: kudelma_core::Family::Sources,
                inputs: PORTS,
                outputs: &[OUTPUT],
                params: PARAMS,
                role: ModuleRole::Dsp(|config| {
                    Box::new(Solo::<{ PARAMS.len() }>::new(&$id, Instrument::$kind, config.sample_rate))
                }),
                panel: Panel::new(17, 12, &[
                    Widget::face(0, 0, 17, 6, $face),
                    Widget::knob(0, 6, "tune"),
                    Widget::knob(3, 6, "hardness"),
                    Widget::knob(7, 6, $colour.name),
                    Widget::knob(11, 6, "ring"),
                    Widget::knob(14, 6, "damp"),
                    Widget::knob(0, 9, "level"),
                    Widget::knob(3, 9, "pan"),
                    Widget::toggle(14, 9, "let_ring"),
                    $($widget),*
                ]),
                displays: if Instrument::$kind.beats() { BELLS.displays } else { BARS.displays },
                data: &[],
                roles: &[],
            }
        };
        const _: () = {
            assert!(param_index!($id, "tune") == TUNE && param_index!($id, "hardness") == HARDNESS);
            assert!(param_index!($id, "ring") == RING && param_index!($id, "damp") == DAMP);
            assert!(param_index!($id, "level") == LEVEL && param_index!($id, "pan") == PAN);
            assert!(param_index!($id, "let_ring") == LET_RING && param_index!($id, "octave") == SHIFT);
            assert!(param_index!($id, $key) == POSITION && POSITION == BEATS);
        };
    }
}

solo!(
    MARIMBA,
    Marimba,
    "marimba",
    "Marimba",
    "Wooden bars over open tubes. The mallet brings out the high modes of each arched bar.",
    tuning(65.41, 2093.0, 261.63),
    PLACE,
    "position",
    &bar(|_| BodyShape::Struck(look(Instrument::Marimba, 1.0)))
);
solo!(
    XYLOPHONE,
    Xylophone,
    "xylophone",
    "Xylophone",
    "Short wooden bars with a bright attack and a quick decay.",
    tuning(349.23, 4186.0, 523.25),
    PLACE,
    "position",
    &bar(|_| BodyShape::Struck(look(Instrument::Xylophone, 1.0)))
);
solo!(
    VIBRAPHONE,
    Vibraphone,
    "vibraphone",
    "Vibraphone",
    "Metal bars over tubes. A motor opens and closes the tubes while the bars ring.",
    tuning(174.61, 1396.9, 261.63),
    PLACE,
    "position",
    &bar(|p| BodyShape::Struck(look(Instrument::Vibraphone, 1.0 - 0.5 * p[DEPTH]))),
    MOTOR,
    Widget::knob(7, 9, "rate"),
    SWING,
    Widget::knob(11, 9, "depth")
);
solo!(
    GLOCKENSPIEL,
    Glockenspiel,
    "glockenspiel",
    "Glockenspiel",
    "High steel bars with a short mallet click above the ringing note.",
    tuning(783.99, 4186.0, 1046.5),
    PLACE,
    "position",
    &bar(|_| BodyShape::Struck(look(Instrument::Glockenspiel, 1.0)))
);
solo!(
    TUBULAR_BELLS,
    TubularBells,
    "tubular-bells",
    "Tubular Bells",
    "Hanging tubes struck near the top. Pairs of close tones beat as the note fades.",
    tuning(261.63, 698.46, 261.63),
    PAIRS,
    "beats",
    &TUBE
);
