//! Playing an acoustic module in its tests.

use loom_core::testing::run;
use loom_core::{Module, ModuleConfig, ModuleDescriptor, ModuleRole};

/// The sample rate of the tests.
pub(super) const RATE: f32 = 48_000.0;

/// `descriptor`'s module with these parameters set, and reset.
pub(super) fn make(descriptor: &ModuleDescriptor, params: &[(usize, f32)]) -> Box<dyn Module> {
    let ModuleRole::Dsp(new) = descriptor.role else {
        panic!("{} makes no sound", descriptor.id);
    };
    let mut module = new(&ModuleConfig {
        sample_rate: RATE,
        max_block: 512,
    });
    for &(index, value) in params {
        module.set_param(index, value);
    }
    module.reset();
    module
}

/// Plays `inputs`, all of one length, in blocks of `block`, and gives the first
/// of `outputs` outputs.
pub(super) fn play(module: &mut dyn Module, block: usize, inputs: &[&[f32]], outputs: usize) -> Vec<f32> {
    let frames = inputs[0].len();
    let mut out = vec![vec![0.0; frames]; outputs];
    for start in (0..frames).step_by(block) {
        let end = (start + block).min(frames);
        let parts: Vec<&[f32]> = inputs.iter().map(|input| &input[start..end]).collect();
        let mut outs: Vec<&mut [f32]> = out.iter_mut().map(|out| &mut out[start..end]).collect();
        run(module, RATE, &parts, &vec![true; parts.len()], &mut outs, &[]);
    }
    out.swap_remove(0)
}

/// A gate that is high for the first `held` of `frames` samples.
pub(super) fn held(held: usize, frames: usize) -> Vec<f32> {
    (0..frames).map(|i| f32::from(u8::from(i < held))).collect()
}

/// The size of a part of a sound.
pub(super) fn size(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// The largest bend between three samples: a click is a sharp one.
pub(super) fn bend(sound: &[f32]) -> f32 {
    sound
        .windows(3)
        .map(|x| (x[0] - 2.0 * x[1] + x[2]).abs())
        .fold(0.0, f32::max)
}
