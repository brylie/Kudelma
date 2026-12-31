//! A depth of 0 on a settled knob, in every built-in module.

use super::*;

/// The modules with a knob that is not in whole steps, and those knobs.
fn with_knobs() -> impl Iterator<Item = (&'static ModuleDescriptor, Vec<kudelma_core::ParamKey>)> {
    let modules = kudelma_modules::ALL.iter().filter(|d| d.role.factory().is_some());
    modules
        .map(|&descriptor| {
            let knobs = descriptor.param_keys().filter(|key| !key.spec().options.integer);
            (descriptor, knobs.collect::<Vec<_>>())
        })
        .filter(|(descriptor, params)| !params.is_empty() && !descriptor.outputs.is_empty())
}

/// Rule 9 for part `part` of the modules ([`with_knobs`]).
fn depth_zero_is_bit_identical(part: usize) {
    let mut failed = Vec::new();
    for (descriptor, params) in kudelma_test::in_part(with_knobs(), part) {
        for position in [0.13, 0.37, 0.62, 0.88] {
            let base: Vec<_> = params.iter().map(|key| (*key, typed(key.spec(), position))).collect();
            for output in descriptor.output_keys() {
                let [without, with] = [false, true].map(|assign| {
                    let mut rig = Rig::new(descriptor, &base);
                    for input in descriptor.input_keys() {
                        if input.spec().signal == kudelma_core::SignalType::Audio {
                            noise_in(&mut rig, input);
                        }
                    }
                    rig.listen(output, output);
                    if assign {
                        for key in &params {
                            rig.assign(*key, 0.0);
                        }
                    }
                    rig.parts.controller.commit().unwrap();
                    rig.render(9_600)
                });
                if with != without {
                    let values: Vec<_> = base.iter().map(|(key, value)| (key.name(), value)).collect();
                    failed.push(format!("{}:{output} at {values:?}", descriptor.id));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

kudelma_test::in_parts!(
    /// Rule 9 for every built-in module at once: a settled knob of any kind plays its
    /// exact value, so a depth 0 assignment on every continuous parameter changes no
    /// bit of any output. A new module that smooths in other units cannot miss it.
    depth_zero_on_settled_knobs_is_bit_identical_in_every_module,
    depth_zero_is_bit_identical
);

/// The walk of [`with_knobs`] finds most modules.
#[test]
fn most_modules_have_knobs_to_settle() {
    assert!(with_knobs().count() > 100, "{} modules", with_knobs().count());
}
