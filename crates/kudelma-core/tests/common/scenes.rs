//! A stand-in Scene for the tests of the engine's part (`docs/design/scene.md`,
//! In the engine), and a module whose controls it sets. A change starts at the
//! next grid point and takes [`CHANGE`] frames.

use super::*;
use kudelma_core::{
    ModuleConfig, ParamOptions, ParamSpec, SCENE_ENDS, SceneBar, SceneControl, SceneCurve, SceneDriver, SceneList,
    SceneParams, SceneState, SceneStep, TRANSPORT_GRID, TransportInfo,
};

/// Frames that a change of the stand-in takes.
pub const CHANGE: usize = 150 * TRANSPORT_GRID;
/// The parameters of [`TARGET`].
pub const LEVEL: usize = 0;
pub const CHOICE: usize = 1;

/// The parameters of the bar of [`SCENE`].
pub const FROM: usize = 1;
pub const POSITION: usize = 2;
pub const TO: usize = 3;

/// An end of the bar, at the scene `default` counted from 1.
const fn end(name: &'static str, default: f32) -> ParamSpec {
    ParamSpec {
        default,
        ..control(name, 8.0).integer().choices(SCENE_ENDS)
    }
}

/// A parameter from 0 to `max`.
const fn control(name: &'static str, max: f32) -> ParamSpec {
    ParamSpec {
        name,
        label: name,
        description: "A test parameter.",
        min: 0.0,
        max,
        default: 0.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
}

/// `test.scene_target`: writes its two parameters, and the length of the block
/// it is in.
pub static TARGET: ModuleDescriptor = ModuleDescriptor {
    id: "test.scene_target",
    version: 1,
    name: "Target",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Writes its parameters.",
    inputs: &[],
    outputs: &[
        port("level", SignalType::Modulation),
        port("choice", SignalType::Modulation),
        port("block", SignalType::Modulation),
    ],
    params: &[
        control("level", 1.0),
        control("choice", 1.0).integer().choices(&["Off", "On"]),
    ],
    role: ModuleRole::Dsp(|_| Box::new(Target([0.0; 2]))),
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

struct Target([f32; 2]);

impl Module for Target {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([], [level, choice, block]) = io.split::<0, 3>();
        let frames = block.len() as f32;
        block.fill(frames);
        level.fill(self.0[LEVEL]);
        choice.fill(self.0[CHOICE]);
    }

    fn set_param(&mut self, index: usize, value: f32) {
        self.0[index] = value;
    }
}

/// `test.scene`: the stand-in. Its input asks for the next scene, and its
/// output says which scene is there.
pub static SCENE: ModuleDescriptor = ModuleDescriptor {
    id: "test.scene",
    version: 1,
    name: "Scene",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Sets the controls of other modules.",
    inputs: &[port("next", SignalType::Gate)],
    outputs: &[port("scene", SignalType::Modulation)],
    params: &[
        control("scene", 7.0).integer(),
        end("from", 1.0),
        control("position", 1.0),
        end("to", 2.0),
    ],
    role: ModuleRole::Scene {
        create: stand_in,
        params: SceneParams {
            scene: 0,
            from: FROM,
            position: POSITION,
            to: TO,
        },
    },
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// Creates the stand-in, with one scene.
fn stand_in(_: &ModuleConfig) -> Box<dyn Module> {
    Box::new(StandIn {
        bar: SceneBar::default(),
        from: 0,
        high: false,
    })
}

#[derive(Clone)]
struct StandIn {
    bar: SceneBar,
    /// The frame where the change started.
    from: u64,
    high: bool,
}

impl SceneDriver for StandIn {
    fn set_count(&mut self, count: usize) {
        self.bar.set_count(count);
    }

    fn ask(&mut self, scene: usize) {
        self.bar.ask(scene);
    }

    fn wake(&self, frame: u64, _: &TransportInfo, cabled: bool) -> Option<u64> {
        let works = cabled || self.bar.has_work() || self.bar.waiting().is_some();
        (works && !self.bar.follows()).then(|| frame.next_multiple_of(TRANSPORT_GRID as u64))
    }

    fn step(&mut self, frame: u64, _: &TransportInfo, changed: bool) -> SceneStep {
        let mut step = self.bar.begin_step(SceneCurve::Even);
        if !step.placed {
            if self.bar.waiting().is_some() {
                self.bar.start(changed, &mut step);
                self.from = frame;
            }
            let done = (frame - self.from) as f32 / CHANGE as f32;
            self.bar.travel(done, done >= 1.0, &mut step);
        }
        self.bar.end_step(changed, &mut step);
        step
    }

    fn hold(&mut self, place: f32) {
        self.bar.hold(place);
    }

    fn choose(&mut self, side: usize, end: Option<usize>) {
        self.bar.choose(side, end);
    }

    fn state(&self) -> SceneState {
        self.bar.state()
    }

    fn follow(&mut self, state: &SceneState) {
        self.bar.follow(state);
    }
}

impl Module for StandIn {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([next], [scene]) = io.split::<1, 1>();
        for (next, scene) in next.iter().zip(scene) {
            let high = *next > 0.5;
            if high && !self.high && !self.bar.follows() {
                self.bar.ask((self.bar.there() + 1) % self.bar.count());
            }
            self.high = high;
            *scene = self.bar.there() as f32;
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        self.bar.put(index, value);
    }

    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn scene(&mut self) -> Option<&mut dyn SceneDriver> {
        Some(self)
    }
}

/// Two scenes for `target`: level 0.2 and Off, then level 0.8 and On.
pub fn two_scenes(target: ModuleId) -> SceneList {
    let control = |param, values| SceneControl {
        target,
        param,
        values,
        curve: None,
        now: None,
    };
    SceneList {
        names: vec![String::new(); 2],
        controls: vec![
            control(LEVEL, vec![0.2.into(), 0.8.into()]),
            control(CHOICE, vec!["Off".into(), "On".into()]),
        ],
    }
}

/// An engine with a Scene that holds [`two_scenes`] of a target. The Scene is
/// the first of the two IDs.
pub fn scene_engine() -> (EngineParts, ModuleId, ModuleId) {
    let mut registry = Registry::new();
    for descriptor in [&FOLLOWER, &TARGET, &SCENE] {
        registry.register(descriptor).unwrap();
    }
    let config = EngineConfig {
        scope_capacity: 4096,
        ..EngineConfig::with_sample_rate(SAMPLE_RATE)
    };
    let mut parts = create_engine(Arc::new(registry), config);
    let c = &mut parts.controller;
    let scene = c.add_module(&SCENE).unwrap();
    let target = c.add_module(&TARGET).unwrap();
    c.set_param(target, LEVEL, 0.2).unwrap();
    c.set_scenes(scene, two_scenes(target)).unwrap();
    c.commit().unwrap();
    (parts, scene, target)
}
