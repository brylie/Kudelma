//! A stand-in Scene for the tests of the engine's part (`docs/design/scene.md`,
//! In the engine), and a module whose controls it sets. A change starts at the
//! next grid point and takes [`CHANGE`] frames.

use super::*;
use kudelma_core::{
    ModuleConfig, ParamOptions, ParamSpec, SceneControl, SceneDriver, SceneList, SceneState, SceneStep, TRANSPORT_GRID,
    TransportInfo,
};

/// Frames that a change of the stand-in takes.
pub const CHANGE: usize = 150 * TRANSPORT_GRID;
/// The parameters of [`TARGET`].
pub const LEVEL: usize = 0;
pub const CHOICE: usize = 1;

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
    params: &[control("scene", 7.0).integer()],
    role: ModuleRole::Scene {
        create: stand_in,
        param: 0,
    },
    panel: kudelma_core::Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

/// Creates the stand-in, with one scene.
fn stand_in(_: &ModuleConfig) -> Box<dyn Module> {
    Box::new(StandIn {
        state: SceneState {
            count: 1,
            ..SceneState::default()
        },
        from: None,
        following: false,
        high: false,
    })
}

#[derive(Clone)]
struct StandIn {
    state: SceneState,
    /// The frame where the change started, once it has.
    from: Option<u64>,
    following: bool,
    high: bool,
}

impl SceneDriver for StandIn {
    fn set_count(&mut self, count: usize) {
        self.following = false;
        self.state.count = count;
    }

    fn ask(&mut self, scene: usize) {
        if self.state.coming != Some(scene) {
            self.state.coming = Some(scene);
            self.from = None;
        }
    }

    fn wake(&self, frame: u64, _: &TransportInfo, cabled: bool) -> Option<u64> {
        let works = !self.following && (cabled || self.state.coming.is_some());
        works.then(|| frame.next_multiple_of(TRANSPORT_GRID as u64))
    }

    fn step(&mut self, frame: u64, _: &TransportInfo) -> SceneStep {
        let Some(to) = self.state.coming else {
            return SceneStep::default();
        };
        let start = self.from.is_none().then_some(to);
        let done = frame - *self.from.get_or_insert(frame);
        let arrived = done >= CHANGE as u64;
        self.state.travel = done as f32 / CHANGE as f32;
        let travel = (!arrived).then_some(self.state.travel);
        if arrived {
            self.state = SceneState {
                count: self.state.count,
                there: to,
                before: Some(self.state.there),
                arrivals: self.state.arrivals + 1,
                ..SceneState::default()
            };
            self.from = None;
        }
        SceneStep {
            start,
            travel,
            arrived,
            ..SceneStep::default()
        }
    }

    fn state(&self) -> SceneState {
        self.state
    }

    fn follow(&mut self, state: &SceneState) {
        self.following = true;
        self.state = *state;
    }
}

impl Module for StandIn {
    fn process(&mut self, _: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([next], [scene]) = io.split::<1, 1>();
        for (next, scene) in next.iter().zip(scene) {
            let high = *next > 0.5;
            if high && !self.high && !self.following {
                self.ask((self.state.there + 1) % self.state.count);
            }
            self.high = high;
            *scene = self.state.there as f32;
        }
    }

    /// The letter is set without a change, so it ends one that runs.
    fn set_param(&mut self, _: usize, value: f32) {
        self.state.there = value as usize;
        self.state.coming = None;
        self.from = None;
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
