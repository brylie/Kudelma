use super::*;

/// Knobs that rest give their exact values, and go on their way again when one is set,
/// each sample as a knob of its own does.
#[test]
fn resting_knobs_wake_when_one_is_set() {
    let params = DRUM.params;
    let index = params
        .iter()
        .position(|spec| spec.options.smooth_seconds > 0.0)
        .unwrap();
    let spec = &params[index];
    let mut knobs = Knobs::new(params, [index], 48_000.0);
    let mut own = MappedKnob::new(spec, 48_000.0);
    for value in [spec.min, spec.max, spec.default] {
        knobs.set(index, value);
        own.set_target(value);
        for _ in 0..24_000 {
            assert_eq!(knobs.tick(), [own.tick()]);
        }
        assert!(!knobs.moves, "at rest after half a second");
        assert_eq!(knobs.gliding(index), None);
        assert_eq!(knobs.tick(), [value]);
    }
    knobs.set(index, spec.min);
    knobs.settle();
    assert_eq!(knobs.tick(), [spec.min]);
}

mod octave;

/// Each named module uses its own instrument without changing the controls
/// that follow the selector. Compare the sound with the family player.
/// Silence the bow noise and vibrato as each ID has its own random stream.
#[test]
fn each_string_plays_its_own_instrument() {
    let groups = [
        (
            &PLUCKED_STRING,
            kudelma_core::param_index!(PLUCKED_STRING, "instrument"),
            [&NYLON_GUITAR, &STEEL_GUITAR, &HARP, &LUTE, &KOTO, &KORA],
        ),
        (
            &BOWED_STRING,
            kudelma_core::param_index!(BOWED_STRING, "instrument"),
            [&VIOLIN, &VIOLA, &CELLO, &DOUBLE_BASS, &VIOLA_DA_GAMBA, &ERHU],
        ),
    ];
    let up = vec![1.0; 12000];
    let still = vec![0.0; up.len()];
    let gate = playing::held(8000, up.len());
    let inputs: [&[f32]; 4] = [&still, &gate, &up, &still];
    for (family, selector, instruments) in groups {
        for (choice, named) in instruments.into_iter().enumerate() {
            assert_eq!(named.params.len() + 1, family.params.len());
            assert!(named.params.iter().all(|p| p.name != "instrument"));
            assert!(!named.is_held_back());
            let mut selected = vec![(selector, choice as f32)];
            let mut fixed = Vec::new();
            for (index, control) in named.params.iter().enumerate() {
                let value = match control.name {
                    "hair" | "vibrato" => 0.0,
                    "position" => control.min + 0.4 * (control.max - control.min),
                    _ => control.default,
                };
                let shared = StringLayout::NAMED.player(index);
                assert_eq!(family.params[shared].name, control.name);
                selected.push((shared, value));
                fixed.push((index, value));
            }
            let render = |d: &ModuleDescriptor, params: &[(usize, f32)]| {
                playing::play(
                    &mut *playing::make(d, params),
                    77,
                    &inputs[..d.inputs.len()],
                    d.outputs.len(),
                )
            };
            let note = render(named, &fixed);
            assert!(playing::size(&note) > 0.001);
            assert!(note == render(family, &selected), "{}", named.id);
        }
    }
}

/// For each soloist, compare the high part of a held note relative to
/// its level. A gain change alone leaves this ratio unchanged.
#[test]
fn a_firmer_bow_brightens_each_string() {
    let up = vec![1.0; 24_000];
    let still = vec![0.0; up.len()];
    for (named, key) in [
        (&VIOLIN, 69.),
        (&VIOLA, 60.),
        (&CELLO, 48.),
        (&DOUBLE_BASS, 40.),
        (&VIOLA_DA_GAMBA, 50.),
        (&ERHU, 69.),
    ] {
        let pitch = vec![kudelma_core::signal::pitch::from_midi_note(key); up.len()];
        let edge = |strength| {
            let sound = playing::play(
                &mut *playing::make(named, &[]),
                512,
                &[&pitch, &up, &vec![strength; up.len()], &still],
                named.outputs.len(),
            );
            let held = &sound[12_000..];
            let change: Vec<_> = held.windows(2).map(|w| w[1] - w[0]).collect();
            playing::size(&change) / playing::size(held)
        };
        let (soft, firm) = (edge(0.35), edge(1.0));
        assert!(firm > 1.1 * soft, "{}: {soft}, {firm}", named.id);
    }
}
