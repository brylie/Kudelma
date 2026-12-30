//! Glide (MT-PITCH-06): slides a pitch to its new note, each slide in the
//! same time or at the same speed (`docs/design/glide.md`).

use kudelma_core::cable_fade::CABLE_FADE_SECONDS;
use kudelma_core::{
    Channels, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, EXAMPLE_SLIDES, FaceDraw, FaceKind, FaceSpec,
    Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortRange,
    PortSpec, ProcessContext, SignalType, SlideExample, SlidesDraw, Widget, display_index, input_index, param_index,
};
use kudelma_dsp::glide::{OCTAVE, Pace};

/// The `each_slide` choices, as `shown_when` lists them.
const SAME_TIME: u32 = 0;
const SAME_SPEED: u32 = 1;

/// Semitones on a pitch cable for 1.0 of signal.
const SEMITONES: f32 = 12.0 / OCTAVE as f32;

/// A time of a slide, in seconds, shown in the choice `mode`.
const fn slide_time(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    default: f32,
    mode: &'static [u32],
) -> ParamSpec {
    ParamSpec {
        name,
        label,
        description,
        min: 0.01,
        max: 120.0,
        default,
        unit: "s",
        options: ParamOptions::DEFAULT,
    }
    .logarithmic()
    .shown_when("each_slide", mode)
}

/// A voice value of the face.
const fn voice_value(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    (min, max, unit): (f32, f32, &'static str),
) -> DisplaySpec {
    DisplaySpec {
        name,
        label,
        description,
        kind: DisplayKind::Voices,
        range: DisplayRange {
            min,
            max,
            unit,
            format: DisplayFormat::Number { decimals: 1 },
        },
        text: None,
    }
}

/// The face: a row for each voice, and how far it still is
/// (module-faces.md, The slide rows).
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Slides,
    handles: &[],
    shows: &[],
    reads: &["distance", "left"],
    mode: None,
    draws: FaceDraw::Slides(SlidesDraw {
        input: "pitch",
        gap: "distance",
        left: "left",
        example,
    }),
};

/// What the settings make of three slides, from the glide's own times.
fn example(params: &[f32]) -> SlideExample {
    let speed = params.get(Glide::EACH_SLIDE).is_some_and(|&each| each >= 0.5);
    let pace = if speed { Pace::Speed(1.0) } else { Pace::Time(1.0) };
    let arrives = EXAMPLE_SLIDES.map(|semitones| pace.seconds(f64::from(semitones) / 12.0 * OCTAVE));
    if speed {
        SlideExample {
            arrives,
            time: "one_octave",
            word: "1 octave",
            said: "One octave takes",
        }
    } else {
        SlideExample {
            arrives,
            time: "time",
            word: "new note",
            said: "Each slide takes",
        }
    }
}

/// `core.pitch.glide`: slides a pitch to its new note.
pub static GLIDE: ModuleDescriptor = ModuleDescriptor {
    id: "core.pitch.glide",
    version: 1,
    name: "Glide",
    category: "Pitch",
    family: kudelma_core::Family::NotesAndPitch,
    description: "Slides a pitch to its new note, each slide in the same time or at the same speed.",
    inputs: &[PortSpec {
        name: "pitch",
        label: "Pitch",
        signal: SignalType::Pitch,
        description: "The pitch to slide. A move of more than 10 cents at once is a new note; a smaller one, as of a vibrato, passes straight through.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    outputs: &[PortSpec {
        name: "pitch",
        label: "Pitch",
        signal: SignalType::Pitch,
        description: "The pitch on its way to each new note.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[
        ParamSpec {
            name: "each_slide",
            label: "Each slide",
            description: "What every slide has in common. Same time: a chord arrives together. Same speed: a longer way takes longer.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Same time", "Same speed"]),
        slide_time(
            "time",
            "Time",
            "How long each slide takes, however far it goes.",
            0.3,
            &[SAME_TIME],
        ),
        slide_time(
            "one_octave",
            "One octave",
            "How long a slide of one octave takes. A shorter way takes less.",
            1.0,
            &[SAME_SPEED],
        ),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Glide::new(config))),
    // The two times stand in one place, and the choice picks the one that
    // shows (glide.md, The module).
    panel: Panel::new(
        13,
        8,
        &[
            Widget::face(0, 0, 13, 5, &FACE),
            Widget::two_way(0, 5, "each_slide").wide(7),
            Widget::number(7, 5, "time").wide(6),
            Widget::number(7, 5, "one_octave").wide(6),
        ],
    ),
    displays: &[
        voice_value(
            "distance",
            "Distance",
            "How far the pitch is above its new note: below 0 on the way up, and 0 when it is there.",
            (-12.0, 12.0, "st"),
        ),
        voice_value(
            "left",
            "Time left",
            "How long the slide still takes: 0 when it is there.",
            (0.0, 120.0, "s"),
        ),
    ],
    data: &[],
    roles: &[],
};

/// One voice of `core.pitch.glide`.
#[derive(Clone)]
struct Glide {
    glide: kudelma_dsp::glide::Glide,
    each_slide: f32,
    time: f32,
    one_octave: f32,
    /// How many frames a cable takes to be all in.
    fade: u32,
    /// How many frames of the fade of a new cable are left. They pass
    /// straight through: the ramp from middle C is no new note.
    fading: u32,
}

impl Glide {
    const PITCH: usize = input_index!(GLIDE, "pitch");
    const EACH_SLIDE: usize = param_index!(GLIDE, "each_slide");
    const TIME: usize = param_index!(GLIDE, "time");
    const ONE_OCTAVE: usize = param_index!(GLIDE, "one_octave");
    const DISTANCE: usize = display_index!(GLIDE, "distance");
    const LEFT: usize = display_index!(GLIDE, "left");

    /// A voice with every parameter at its default.
    fn new(config: &ModuleConfig) -> Self {
        let default = |index: usize| GLIDE.params[index].default;
        Self {
            glide: kudelma_dsp::glide::Glide::new(config.sample_rate),
            each_slide: default(Self::EACH_SLIDE),
            time: default(Self::TIME),
            one_octave: default(Self::ONE_OCTAVE),
            // The frame after the ramp is the first at the cable's own
            // pitch, so its step is still part of the fade.
            fade: ((config.sample_rate * CABLE_FADE_SECONDS).round() as u32).saturating_add(1),
            fading: 0,
        }
    }

    /// The pace at these values, each time kept in its range.
    fn pace(each_slide: f32, time: f32, one_octave: f32) -> Pace {
        let within = |index: usize, value: f32| {
            let spec = &GLIDE.params[index];
            // A NaN gives the least time.
            value.max(spec.min).min(spec.max)
        };
        if each_slide >= 0.5 {
            Pace::Speed(within(Self::ONE_OCTAVE, one_octave))
        } else {
            Pace::Time(within(Self::TIME, time))
        }
    }
}

impl Module for Glide {
    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let own = io.uses_default(Self::PITCH);
        let each_slide = io.param(Self::EACH_SLIDE);
        let (time, one_octave) = (io.param(Self::TIME), io.param(Self::ONE_OCTAVE));
        let ([input], [out]) = io.split::<1, 1>();
        if own {
            // No note comes in, so there is none to slide from later.
            self.glide.reset();
            self.fading = self.fade;
            out.copy_from_slice(input);
            return;
        }
        for (i, (out, &pitch)) in out.iter_mut().zip(input).enumerate() {
            if self.fading > 0 {
                self.fading -= 1;
                self.glide.reset();
            }
            let pace = Self::pace(
                each_slide.at_or(i, self.each_slide),
                time.at_or(i, self.time),
                one_octave.at_or(i, self.one_octave),
            );
            // What is not a number counts as the last good pitch.
            let pitch = if pitch.is_finite() { pitch } else { self.glide.input() };
            *out = self.glide.tick(pitch, pace);
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::EACH_SLIDE => self.each_slide = value,
            Self::TIME => self.time = value,
            Self::ONE_OCTAVE => self.one_octave = value,
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.glide.reset();
        self.fading = 0;
    }

    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn displays(&self, values: &mut [f32]) {
        values[Self::DISTANCE] = self.glide.gap() * SEMITONES;
        values[Self::LEFT] = self.glide.seconds_left();
    }
}

#[cfg(test)]
mod tests;
