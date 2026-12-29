//! `core.control.scene` (MT-STATE-01): goes from one set of control values to
//! another, at once or over some bars. Spec: `docs/design/scene.md`.
//!
//! The module holds no values. It says when a change starts and how much of its
//! time is gone, and its [`SceneBar`] says where that puts the bar. The engine
//! sets the controls ([`SceneDriver`]).

use kudelma_core::signal::{EdgeDetector, trigger};
use kudelma_core::{
    Channels, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, MAX_SCENES, Module, ModuleDescriptor, ModuleRole,
    Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SCENE_ENDS, SceneBar,
    SceneCurve, SceneDoing, SceneDriver, SceneParams, SceneState, SceneStep, SignalType, TRANSPORT_GRID, TransportInfo,
    Widget, input_index, param_index,
};

/// The longest morph, in its unit.
pub const LONGEST_MORPH: f32 = 64.0;

/// One trigger input or the Select input.
const fn input(name: &'static str, label: &'static str, signal: SignalType, description: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal,
        description,
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::Downmix,
    }
}

/// One output.
const fn output(name: &'static str, label: &'static str, signal: SignalType, description: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal,
        description,
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

/// One parameter with no unit.
const fn param(
    name: &'static str,
    label: &'static str,
    description: &'static str,
    max: f32,
    default: f32,
) -> ParamSpec {
    ParamSpec {
        name,
        label,
        description,
        min: 0.0,
        max,
        default,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
}

/// One display value that counts scenes, where 0 means none.
const fn count(name: &'static str, label: &'static str, description: &'static str) -> DisplaySpec {
    DisplaySpec {
        name,
        label,
        description,
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: 0.0,
            max: MAX_SCENES as f32,
            unit: "",
            format: DisplayFormat::Number { decimals: 0 },
        },
        text: None,
    }
}

/// The descriptor without its role, which names a parameter of it.
const SCENE_LAYOUT: ModuleDescriptor = ModuleDescriptor {
    id: "core.control.scene",
    version: 1,
    name: "Scene",
    category: "Control",
    family: kudelma_core::Family::Interface,
    description: "Stores the values of chosen controls, and goes from one set of values to another, at once or over some bars.",
    inputs: &[
        input(
            "next",
            "Next",
            SignalType::Gate,
            "A rising edge asks for the scene after the one asked for last. After the last scene comes the first.",
        ),
        input(
            "previous",
            "Previous",
            SignalType::Gate,
            "A rising edge asks for the scene before the one asked for last. Before the first scene comes the last.",
        ),
        input(
            "select",
            "Select",
            SignalType::Phase,
            "Asks for a scene when its step changes: with N scenes, 0 is the first and 1 / N the second. The first value asks for nothing.",
        ),
        input(
            "position",
            "Position",
            SignalType::Modulation,
            "Holds the bar: 0 is the scene in From, and 1 the one in To. It takes the place of the Position control. Use a level, not a phase: a phase falls back to 0 at its end, which is a cut.",
        ),
    ],
    outputs: &[
        output(
            "scene",
            "Scene",
            SignalType::Phase,
            "Which scene is there, as the middle of its step: 0.5 / N for the first of N scenes. A Select with N steps then picks the same place.",
        ),
        output("done", "Done", SignalType::Gate, "Fires when a scene has arrived."),
    ],
    params: &[
        param(
            "scene",
            "Scene",
            "The scene that is there.",
            (MAX_SCENES - 1) as f32,
            0.0,
        )
        .integer()
        .choices(&["A", "B", "C", "D", "E", "F", "G", "H"]),
        param(
            "start_at",
            "Start at",
            "When the morph begins: now, at the next beat, or at the next bar.",
            2.0,
            2.0,
        )
        .integer()
        .choices(&["Now", "Next beat", "Next bar"]),
        param(
            "morph",
            "Morph",
            "How long the controls take to reach the next scene. At 0 they change at once.",
            LONGEST_MORPH,
            4.0,
        )
        .key_step(1.0)
        .counts_part_way(),
        param(
            "unit",
            "Unit",
            "What Morph counts: beats or bars of the transport, or seconds.",
            2.0,
            1.0,
        )
        .integer()
        .choices(&["Beats", "Bars", "Seconds"]),
        param(
            "curve",
            "Curve",
            "How the controls go to the next scene. A control can have a curve of its own.",
            (SceneCurve::ALL.len() - 1) as f32,
            0.0,
        )
        .integer()
        .choices(SceneCurve::NAMES),
        param(
            "from",
            "From",
            "What is at the left end of the bar: a scene, or Now, the values as they were when the bar left it.",
            MAX_SCENES as f32,
            1.0,
        )
        .integer()
        .choices(SCENE_ENDS)
        .unmodulated(),
        param(
            "position",
            "Position",
            "Where the bar is between the two scenes: 0 is From, and 1 is To. The controls follow it.",
            1.0,
            0.0,
        ),
        param(
            "to",
            "To",
            "What is at the right end of the bar: a scene, or Now, the values as they were when the bar left it.",
            MAX_SCENES as f32,
            2.0,
        )
        .integer()
        .choices(SCENE_ENDS)
        .unmodulated(),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Scene::new(config.sample_rate))),
    panel: Panel::new(
        25,
        18,
        &[
            Widget::scenes(0, 0),
            Widget::select(0, 12, "from").wide(4),
            Widget::fader_horizontal(4, 12, "position").wide(17),
            Widget::select(21, 12, "to").wide(4),
            Widget::select(0, 15, "start_at").wide(6),
            Widget::number(6, 15, "morph").wide(4),
            Widget::select(10, 15, "unit").wide(6),
            Widget::select(16, 15, "curve").wide(9),
        ],
    ),
    displays: &[
        count("there", "There", "The scene that is there, counted from 1."),
        count(
            "coming",
            "Coming",
            "The scene that comes, counted from 1; 0 when none does.",
        ),
        DisplaySpec {
            name: "travel",
            label: "Travel",
            description: "How much of the change is done, from 0 to 1; 0 while it waits for its line.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: 1.0,
                unit: "",
                format: DisplayFormat::Number { decimals: 2 },
            },
            text: None,
        },
        DisplaySpec {
            name: "doing",
            label: "Doing",
            description: "What the bar does: 0 at an end, 1 a scene waits for its line, 2 a morph runs, 3 held between two scenes, 4 the same while a scene waits for an end.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: (SceneDoing::ALL.len() - 1) as f32,
                unit: "",
                format: DisplayFormat::Number { decimals: 0 },
            },
            text: None,
        },
    ],
    data: &[],
    roles: &[],
};

/// The parameters that the module moves by itself.
const OWN: SceneParams = SceneParams {
    scene: param_index!(SCENE_LAYOUT, "scene"),
    from: param_index!(SCENE_LAYOUT, "from"),
    position: param_index!(SCENE_LAYOUT, "position"),
    to: param_index!(SCENE_LAYOUT, "to"),
};

/// `core.control.scene`: goes from one set of control values to another.
pub static SCENE: ModuleDescriptor = ModuleDescriptor {
    role: ModuleRole::Scene {
        create: SCENE_LAYOUT.role.factory().unwrap(),
        params: OWN,
    },
    ..SCENE_LAYOUT
};

/// Parameter indices.
const START_AT: usize = param_index!(SCENE, "start_at");
const MORPH: usize = param_index!(SCENE, "morph");
const UNIT: usize = param_index!(SCENE, "unit");
const CURVE: usize = param_index!(SCENE, "curve");
/// The inputs that take no part with no cable.
const SELECT_IN: usize = input_index!(SCENE, "select");
const POSITION_IN: usize = input_index!(SCENE, "position");

/// The grid step, as a number of frames.
const GRID: f64 = TRANSPORT_GRID as f64;
/// A line this near after a grid point, in frames, counts as on it. The
/// position is a rounded number, so a line that is on the grid can read as a
/// hair beside it.
const HAIR: f64 = 1.0 / 64.0;

/// What Morph counts.
#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Beats,
    Bars,
    Seconds,
}

/// When the morph begins.
#[derive(Clone, Copy, PartialEq)]
enum StartAt {
    Now,
    Beat,
    Bar,
}

/// What a change is measured with.
#[derive(Clone, Copy)]
enum Span {
    /// Quarter notes, from this position.
    Beats { from: f64, length: f64 },
    /// Frames, from this one.
    Frames { from: u64, length: u64 },
}

/// A change that runs.
#[derive(Clone, Copy)]
struct Change {
    span: Span,
    /// The part of its time that is gone, from 0 to 1.
    travel: f64,
}

/// State for `core.control.scene`.
#[derive(Clone)]
struct Scene {
    sample_rate: f32,
    morph: f32,
    unit: Unit,
    start_at: StartAt,
    curve: SceneCurve,
    bar: SceneBar,
    /// True until the request that waits has seen one grid point: until then a
    /// line just behind it still counts.
    fresh: bool,
    /// The time of the change that runs. The bar knows whether one does.
    change: Change,
    next: EdgeDetector,
    previous: EdgeDetector,
    /// The step Select read last. `None` before its first value.
    step: Option<usize>,
}

impl Scene {
    /// A Scene at its defaults: one scene, and nothing asked for.
    fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            morph: SCENE.params[MORPH].default,
            unit: Unit::Bars,
            start_at: StartAt::Bar,
            curve: SceneCurve::Even,
            bar: SceneBar::default(),
            fresh: false,
            change: Change {
                span: Span::Frames { from: 0, length: 0 },
                travel: 0.0,
            },
            next: EdgeDetector::new(),
            previous: EdgeDetector::new(),
            step: None,
        }
    }

    /// The position a waiting scene starts from, in quarter notes, when it
    /// starts at this grid point (scene.md, Changing scene, rules 1 and 6, and
    /// The first note).
    fn starts_from(&self, transport: &TransportInfo) -> Option<f64> {
        let position = transport.position();
        let Some(line) = self.line(transport) else {
            return Some(position);
        };
        let last = (position / line).floor() * line;
        let step = transport.beats_per_sample();
        if (position - last) / step <= GRID + HAIR {
            return Some(last);
        }
        let next = last + line;
        ((next - position) / step + HAIR < GRID).then_some(next)
    }

    /// The distance between two lines that a scene can start at, or `None`
    /// when it starts at once.
    fn line(&self, transport: &TransportInfo) -> Option<f64> {
        match self.start_at {
            _ if !transport.playing() => None,
            StartAt::Now => None,
            StartAt::Beat => Some(transport.beat_length()),
            StartAt::Bar => Some(transport.quarters_per_bar()),
        }
    }

    /// The span of a change that starts at `frame`, from position `from`.
    fn span(&self, frame: u64, from: f64, transport: &TransportInfo) -> Span {
        let morph = f64::from(self.morph);
        let unit = match self.unit {
            Unit::Seconds => {
                return Span::Frames {
                    from: frame,
                    length: (morph * f64::from(self.sample_rate)).round() as u64,
                };
            }
            // A stopped transport would never bring it there, so it is a cut
            // (rule 6).
            _ if !transport.playing() => 0.0,
            Unit::Beats => transport.beat_length(),
            Unit::Bars => transport.quarters_per_bar(),
        };
        Span::Beats {
            from,
            length: morph * unit,
        }
    }

    /// The part of `span` that is done at `frame`, and whether it ends at this
    /// grid point.
    fn progress(span: Span, frame: u64, transport: &TransportInfo) -> (f64, bool) {
        match span {
            Span::Frames { from, length } => {
                let done = frame.saturating_sub(from);
                (done as f64 / length.max(1) as f64, done >= length)
            }
            Span::Beats { from, length } => {
                let position = transport.position();
                let left = from + length - position;
                let ends = left <= 0.0 || (transport.playing() && left / transport.beats_per_sample() + HAIR < GRID);
                (if length > 0.0 { (position - from) / length } else { 1.0 }, ends)
            }
        }
    }

    /// A jump in the song keeps the part that is done (rule 5). Both a grid
    /// step and a block call this, because a jump on a grid point reaches the
    /// step first.
    fn keep_done(&mut self, transport: &TransportInfo) {
        if transport.jumped()
            && self.bar.runs()
            && let Change {
                span: Span::Beats { from, length },
                travel,
            } = &mut self.change
        {
            *from = transport.position() - *travel * *length;
        }
    }

    /// Reads the inputs of one frame.
    fn read(&mut self, next: f32, previous: f32, select: Option<f32>) {
        let count = self.bar.count();
        // Each counts from the last request, so also from one on this frame.
        if self.next.rising(next) {
            self.ask((self.bar.asked() + 1) % count);
        }
        if self.previous.rising(previous) {
            self.ask((self.bar.asked() + count - 1) % count);
        }
        // A value that is no number picks nothing.
        let Some(select) = select.filter(|select| select.is_finite()) else {
            return;
        };
        let step = ((select * count as f32).floor().max(0.0) as usize).min(count - 1);
        if self.step.replace(step).is_some_and(|before| before != step) {
            self.ask(step);
        }
    }
}

impl SceneDriver for Scene {
    fn set_count(&mut self, count: usize) {
        if count != self.bar.count() {
            // The steps of Select have another size now, so its next value is a
            // first value.
            self.step = None;
        }
        self.bar.set_count(count);
    }

    fn ask(&mut self, scene: usize) {
        self.fresh |= self.bar.ask(scene);
    }

    fn hold(&mut self, place: f32) {
        self.bar.hold(place);
    }

    fn choose(&mut self, side: usize, end: Option<usize>) {
        self.bar.choose(side, end);
    }

    fn wake(&self, frame: u64, transport: &TransportInfo, cabled: bool) -> Option<u64> {
        if self.bar.follows() {
            return None;
        }
        let next = frame.next_multiple_of(TRANSPORT_GRID as u64);
        if cabled || self.bar.has_work() {
            return Some(next);
        }
        self.bar.waiting()?;
        // `step` starts a scene at a line that is just behind too, so a line
        // on this very frame is work now, not one bar later.
        let due = self.fresh || self.starts_from(transport).is_some();
        let Some(line) = self.line(transport).filter(|_| !due) else {
            return Some(next);
        };
        let position = transport.position();
        let left = ((position / line).floor() + 1.0) * line - position;
        let frames = (left / transport.beats_per_sample() + HAIR) as u64;
        let grid = TRANSPORT_GRID as u64;
        Some(next.max((frame + frames) / grid * grid))
    }

    fn step(&mut self, frame: u64, transport: &TransportInfo, changed: bool) -> SceneStep {
        self.keep_done(transport);
        let mut step = self.bar.begin_step(self.curve);
        if !step.placed {
            if self.bar.waiting().is_some() {
                self.fresh = false;
                if let Some(from) = self.starts_from(transport) {
                    self.bar.start(changed, &mut step);
                    self.change.span = self.span(frame, from, transport);
                }
            }
            if self.bar.runs() {
                let (travel, ends) = Self::progress(self.change.span, frame, transport);
                self.change.travel = travel.clamp(0.0, 1.0);
                self.bar.travel(self.change.travel as f32, ends, &mut step);
            }
        }
        self.bar.end_step(changed, &mut step);
        step
    }

    fn state(&self) -> SceneState {
        self.bar.state()
    }

    fn follow(&mut self, state: &SceneState) {
        self.bar.follow(state);
    }
}

impl Module for Scene {
    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let transport = ctx.transport();
        self.keep_done(transport);
        let select_cabled = io.is_connected(SELECT_IN);
        if !select_cabled {
            self.step = None;
        }
        let position_cabled = io.is_connected(POSITION_IN);
        let modulated = io.modulated(OWN.position);
        let ([next, previous, select, position], [scene, done]) = io.split::<4, 2>();
        let frames = scene.len();
        // A request means another thing with a cable, so the bar knows of one
        // from the first frame, and not from the end of its first block.
        if !self.bar.follows() && self.bar.has_cable() != position_cabled {
            self.bar.read_cable(position_cabled.then(|| position[0]));
        }
        for i in 0..frames {
            if !self.bar.follows() {
                self.read(next[i], previous[i], select_cabled.then_some(select[i]));
            }
            scene[i] = (self.bar.there() as f32 + 0.5) / self.bar.count() as f32;
            done[i] = trigger(self.bar.take_done());
        }
        // The next grid point goes by the last value before it. A block never
        // goes over a grid point while there is a cable or modulation.
        if let Some(last) = frames.checked_sub(1).filter(|_| !self.bar.follows()) {
            self.bar.read_cable(position_cabled.then(|| position[last]));
            self.bar.read_modulation(modulated.map(|values| values[last]));
        }
    }

    /// The letter and the bar are put somewhere without a change, as when a
    /// patch opens or an edit is undone.
    fn set_param(&mut self, index: usize, value: f32) {
        if let Some(own) = OWN.all().iter().position(|&own| own == index) {
            self.bar.put(own, value);
            return;
        }
        match index {
            MORPH => self.morph = value,
            UNIT => {
                self.unit = match value as usize {
                    0 => Unit::Beats,
                    1 => Unit::Bars,
                    _ => Unit::Seconds,
                };
            }
            CURVE => self.curve = SceneCurve::ALL[(value as usize).min(SceneCurve::ALL.len() - 1)],
            START_AT => {
                self.start_at = match value as usize {
                    0 => StartAt::Now,
                    1 => StartAt::Beat,
                    _ => StartAt::Bar,
                };
            }
            _ => {}
        }
    }

    fn displays(&self, values: &mut [f32]) {
        let state = self.state();
        let number = |scene: Option<usize>| scene.map_or(0.0, |scene| (scene + 1) as f32);
        let shown = [
            number(Some(state.there)),
            number(state.coming),
            state.travel,
            state.doing as usize as f32,
        ];
        for (value, shown) in values.iter_mut().zip(shown) {
            *value = shown;
        }
    }

    /// Nothing comes and nothing was read. The scene that is there stays.
    fn reset(&mut self) {
        self.bar.reset();
        self.next.reset();
        self.previous.reset();
        self.step = None;
    }

    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn scene(&mut self) -> Option<&mut dyn SceneDriver> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
