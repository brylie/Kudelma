//! What a player can do from a patch (wind-instruments.md, Acceptance).

use super::*;
use crate::acoustic::playing::{RATE, make, play_as, size};
use kudelma_core::testing::{output_high, run, run_assigned};

/// The parameters shared by the players, and one key in the usual range.
struct Player {
    d: &'static ModuleDescriptor,
    pitch: f32,
    pressure: usize,
    seed: usize,
    technique: usize,
    length: usize,
}

/// Keep each index tied to its own descriptor, even where an instrument
/// puts its controls in a different order.
macro_rules! player_at {
    ($instrument:ident, $midi:literal) => {
        Player {
            d: &$instrument,
            pitch: ($midi - 60.0) * pitch::PER_OCTAVE / 12.0,
            pressure: param_index!($instrument, "pressure"),
            seed: param_index!($instrument, "seed"),
            technique: param_index!($instrument, "technique"),
            length: param_index!($instrument, "breath_length"),
        }
    };
}

mod gestures;
mod wiring;

const PLAYERS: &[Player] = &[
    player_at!(CLARINET, 62.0),
    player_at!(BASS_CLARINET, 40.0),
    player_at!(FLUTE, 69.0),
    player_at!(PICCOLO, 80.0),
    player_at!(SOPRANO_RECORDER, 72.0),
    player_at!(PAN_FLUTE, 69.0),
    player_at!(OCARINA, 76.0),
    player_at!(OBOE, 70.0),
    player_at!(BASSOON, 57.0),
    player_at!(DUDUK, 57.0),
    player_at!(HORN, 53.0),
    player_at!(TROMBONE, 46.0),
    player_at!(TRUMPET, 60.0),
    player_at!(TUBA, 36.0),
    player_at!(SOPRANO_SAX, 69.0),
    player_at!(ALTO_SAX, 60.0),
    player_at!(TENOR_SAX, 55.0),
    player_at!(BARITONE_SAX, 41.0),
];

/// One stretch of playing with a steady key, or a gap.
#[derive(Clone, Copy)]
struct Stroke {
    pitch: f32,
    velocity: f32,
    gate: f32,
    lungs: Option<f32>,
}

impl Player {
    /// A firm key and no cable on Lungs.
    fn held(&self) -> Stroke {
        Stroke {
            pitch: self.pitch,
            velocity: 1.0,
            gate: 1.0,
            lungs: None,
        }
    }

    /// What the corner of the picture reports for this stroke.
    fn status(&self, module: &dyn Module) -> String {
        let (index, display) = self
            .d
            .displays
            .iter()
            .enumerate()
            .find(|(_, d)| d.name == "breath_state")
            .unwrap();
        display.range.text(self.read(module)[index])
    }

    /// The patch's readings, in display order. Check the contract with
    /// the face at the same time.
    fn read(&self, module: &dyn Module) -> Vec<f32> {
        let mut values = vec![f32::NAN; self.d.displays.len()];
        module.displays(&mut values);
        for (spec, value) in self.d.displays.iter().zip(&values) {
            assert!(
                (spec.range.min..=spec.range.max).contains(value),
                "{} {} at {value}",
                self.d.id,
                spec.name
            );
        }
        values
    }
}

impl Stroke {
    /// Change one cable at a time, keeping the other three steady.
    fn with_cable(self, value: f32) -> [(&'static str, Self); 4] {
        [
            ("pitch", Self { pitch: value, ..self }),
            (
                "velocity",
                Self {
                    velocity: value,
                    ..self
                },
            ),
            (
                "lungs",
                Self {
                    lungs: Some(value),
                    ..self
                },
            ),
            ("gate", Self { gate: value, ..self }),
        ]
    }

    /// Sound, phase and trigger for this part of the performance.
    fn play(self, module: &mut dyn Module, frames: usize, block: usize) -> [Vec<f32>; 3] {
        let inputs = [self.pitch, self.gate, self.velocity, self.lungs.unwrap_or_default()].map(|v| vec![v; block]);
        let mut outputs = [vec![0.0; frames], vec![0.0; frames], vec![0.0; frames]];
        for start in (0..frames).step_by(block) {
            let count = block.min(frames - start);
            let block = inputs.each_ref().map(|input| &input[..count]);
            let mut out = outputs.each_mut().map(|output| &mut output[start..start + count]);
            run(
                module,
                RATE,
                &block,
                &[true, true, true, self.lungs.is_some()],
                &mut out,
                &[],
            );
        }
        outputs
    }
}

/// A silent gate stays silent. A soft note speaks too and spends less air.
#[test]
fn the_keyboard_plays_every_instrument() {
    for p in PLAYERS {
        let id = p.d.id;
        let mut module = make(p.d, &[]);
        let mut stroke = p.held();
        stroke.gate = 0.0;
        let quiet = stroke.play(&mut *module, 512, 512);
        assert!(quiet.iter().flatten().all(|v| *v == 0.0), "{id}");
        module.reset();
        let [loud, used, turn] = p.held().play(&mut *module, 16_000, 256);
        assert!(turn.iter().all(|&x| !output_high(x)), "{id}");
        let face = p.read(&*module);
        let [pressure, time, phase, _, _, _, ..] = face.as_slice() else {
            panic!("{id}")
        };
        assert!(
            *pressure > 0.0 && *time > 0.0 && *phase == used[used.len() - 1],
            "{id}: {face:?}"
        );
        module.reset();
        let gentle = Stroke {
            velocity: 0.28,
            ..p.held()
        };
        let [soft, spent, _] = gentle.play(&mut *module, 16_000, 183);
        assert!(
            size(&soft) > 0.0001 && size(&soft) < size(&loud),
            "{id}: {} then {}",
            size(&soft),
            size(&loud)
        );
        assert!(spent.last() < used.last() && spent[spent.len() - 1] > 0.0, "{id}");
    }
}

/// Replacing the air supply must work on a live note. A held control
/// makes one trigger as it enters the last tenth, even on a block boundary.
#[test]
fn a_cable_leads_a_chord_and_gives_back_the_breath() {
    for p in PLAYERS {
        let mut module = make(p.d, &[]);
        let [_, used, _] = p.held().play(&mut *module, 2400, 512);
        let elapsed = *used.last().unwrap();
        let mut high = false;
        for phase in [0.0, 0.89, 0.9, 0.9, 0.99, 0.48, 0.95, 0.75] {
            let led = Stroke {
                lungs: Some(phase),
                ..p.held()
            };
            let [_, breath, turn] = led.play(&mut *module, 221, 17);
            assert!(breath.iter().all(|&x| x == phase), "{}", p.d.id);
            let inhale = phase >= 0.9;
            let face = p.read(&*module);
            let [_, left, used, _, _, state, ..] = face.as_slice() else {
                panic!()
            };
            assert_eq!((*left, *used), (0.0, phase), "{}", p.d.id);
            let status = p.d.displays.iter().find(|d| d.name == "breath_state").unwrap();
            assert_eq!(
                status.range.text(*state),
                if inhale { "Breathing in" } else { "Playing" },
                "{}",
                p.d.id
            );
            assert_eq!(output_high(turn[0]), inhale && !high, "{}", p.d.id);
            assert!(turn[1..].iter().all(|&x| !output_high(x)), "{}", p.d.id);
            high = inhale;
        }
        let [_, after, _] = p.held().play(&mut *module, 1, 1);
        assert!((elapsed..elapsed + 0.001).contains(&after[0]), "{}", p.d.id);
        module.set_param(p.length, 1.0);
        let [out, breath, turn] = p.held().play(&mut *module, 4096, 128);
        assert!(
            size(&out) > 0.0001 && breath.iter().chain(&turn).all(|&x| x == 0.0),
            "{}",
            p.d.id
        );
        assert_eq!(
            p.d.cable_unused_text("breath_length", |i| p.d.inputs[i].name == "lungs")
                .as_deref(),
            Some("Led by Lungs")
        );
        assert!(p.d.cable_unused_text("breath_length", |_| false).is_none());
    }
}

/// A key that starts during an inhale has no breath to interrupt.
/// Plugging the same cable into a sounding note still sends one Turn.
#[test]
fn an_inhale_on_the_first_frame_waits_for_a_breath() {
    for p in PLAYERS {
        let mut module = make(p.d, &[]);
        for phase in [0.9, 0.95, 1.0] {
            let inhale = Stroke {
                lungs: Some(phase),
                ..p.held()
            };
            module.reset();
            let [_, _, turn] = inhale.play(&mut *module, 8, 1);
            assert!(turn.iter().all(|&x| !output_high(x)), "{} {phase}", p.d.id);
            assert_eq!(p.status(&*module), "Breathing in", "{}", p.d.id);
            p.held().play(&mut *module, 512, 512);
            let [_, _, turn] = inhale.play(&mut *module, 8, 8);
            assert!(output_high(turn[0]), "{} {phase}", p.d.id);
            assert!(turn[1..].iter().all(|&x| !output_high(x)), "{}", p.d.id);
        }
    }
}

/// An LFO can lead many voices. Idle voices pass its phase on
/// without firing Turn. Joining mid-inhale must not replay the edge.
#[test]
fn only_held_keys_mark_the_start_of_an_inhale() {
    for p in PLAYERS {
        let id = p.d.id;
        let mut module = make(p.d, &[]);
        for (gate, phase, first, state) in [
            (0.0, 0.25, false, "Ready"),
            (0.0, 0.90, false, "Ready"),
            (1.0, 0.95, false, "Breathing in"),
            (1.0, 0.25, false, "Playing"),
            (1.0, 0.90, true, "Breathing in"),
            (0.0, 0.25, false, "Ready"),
            (1.0, 0.90, false, "Breathing in"),
            (0.0, 0.90, false, "Ready"),
        ] {
            let key = Stroke {
                gate,
                lungs: Some(phase),
                ..p.held()
            };
            let [_, used, turn] = key.play(&mut *module, 256, 77);
            assert!(used.iter().all(|&x| x == phase), "{id}");
            assert_eq!(output_high(turn[0]), first, "{id}");
            assert!(turn[1..].iter().all(|&x| !output_high(x)), "{id}");
            assert_eq!(p.status(&*module), state, "{id}");
        }
    }
}

/// Endless keeps the air flowing until release. A stopped drone and
/// a finished staccato note both read Ready on the picture.
#[test]
fn endless_still_waits_for_a_key() {
    for p in PLAYERS {
        let mut module = make(p.d, &[(p.length, 1.0)]);
        let gap = Stroke { gate: 0.0, ..p.held() };
        for (stroke, state) in [(gap, "Ready"), (p.held(), "Endless"), (gap, "Ready")] {
            stroke.play(&mut *module, 4800, 77);
            assert_eq!(p.status(&*module), state, "{}", p.d.id);
        }
        module.set_param(p.technique, 4.0);
        p.held().play(&mut *module, 9600, 77);
        assert_eq!(p.status(&*module), "Ready", "{}", p.d.id);
    }
}

/// The next tongue stroke takes a changed seed or technique. A held
/// stroke keeps its old choice. Each of the five attacks is audible.
#[test]
fn the_next_attack_takes_the_new_choice() {
    for p in PLAYERS {
        let mut first = make(p.d, &[]);
        p.held().play(&mut *first, 2080, 512);
        let gap = Stroke { gate: 0.0, ..p.held() };
        let next = |index: usize, value: f32| {
            let mut other = make(p.d, &[]);
            assert!(other.copy_state_from(&*first));
            other.set_param(index, value);
            let [held, ..] = p.held().play(&mut *other, 4096, 333);
            gap.play(&mut *other, 1900, 512);
            // The staccato and plain attacks part at 150 ms.
            let [note, ..] = p.held().play(&mut *other, 12_288, 512);
            (held, note)
        };
        let (held, plain) = next(p.technique, 0.0);
        for (index, value) in [
            (p.technique, 1.0),
            (p.technique, 2.0),
            (p.technique, 3.0),
            (p.technique, 4.0),
            (p.seed, 11.0),
        ] {
            let (before, after) = next(index, value);
            assert!(
                before == held && after != plain,
                "{} {} {value}",
                p.d.id,
                p.d.params[index].name
            );
        }
    }
}

/// A swap while a knob is gliding preserves both the breath and sound.
/// A reset reproduces the first stroke, down to one frame per call.
#[test]
fn a_new_schedule_carries_the_note_and_reset_repeats_it() {
    for p in PLAYERS {
        let mut a = make(p.d, &[]);
        let start = p.held().play(&mut *a, 3579, 512);
        a.reset();
        assert!(start == p.held().play(&mut *a, 3579, 1), "{}", p.d.id);
        a.set_param(p.pressure, 0.62);
        p.held().play(&mut *a, 73, 73);
        assert!(a.param_glide(p.pressure).is_some());
        let mut b = make(p.d, &[]);
        assert!(b.copy_state_from(&*a));
        assert_eq!(p.read(&*a), p.read(&*b));
        assert!(
            p.held().play(&mut *a, 5200, 444) == p.held().play(&mut *b, 5200, 37),
            "{}",
            p.d.id
        );
        assert_eq!(p.read(&*a), p.read(&*b));
    }
}

/// Held unisons need separate reed or lip motion, even on one phase cable.
#[test]
fn a_chord_keeps_each_players_motion() {
    for p in PLAYERS {
        let inputs = [p.pitch, 1.0, 1.0, 0.5].map(|v| vec![v; 8192]);
        let play = |voice| play_as(voice, &mut *make(p.d, &[]), &inputs.each_ref().map(Vec::as_slice), 3);
        let one = play(1);
        assert!(one == play(1) && one != play(2), "{}", p.d.id);
    }
}

/// A broken assignment cannot leave NaN in a filter. All values sent to
/// the face stay within their published ranges.
#[test]
fn a_bad_cable_does_not_spoil_the_next_note() {
    for p in PLAYERS {
        let mut module = make(p.d, &[]);
        let mut out = [[0.0; 64]; 3];
        let bad: [f32; 64] =
            core::array::from_fn(|i| [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -f32::MAX][i % 5]);
        for index in 0..p.d.params.len() {
            run_assigned(
                &mut *module,
                RATE,
                &[&bad, &[1.0; 64], &bad, &bad],
                &[true; 4],
                &mut out.each_mut().map(|v| v.as_mut_slice()),
                &[(index, &bad)],
            );
            assert!(
                out.iter().flatten().all(|x| x.is_finite()),
                "{} {}",
                p.d.id,
                p.d.params[index].name
            );
            p.read(&*module);
        }
        let gap = Stroke { gate: 0.0, ..p.held() };
        gap.play(&mut *module, 9600, 512);
        let [sound, ..] = p.held().play(&mut *module, 14_400, 512);
        assert!(
            sound.iter().all(|x| x.is_finite()) && size(&sound) > 0.0001,
            "{}",
            p.d.id
        );
    }
}

/// The attack and the waves already in the tube may change after a
/// huge input. The right comparison is the same gesture at the limit
/// of each port. Check every sample of that stroke and the next one.
#[test]
fn an_extreme_gesture_sounds_exactly_like_the_limit() {
    for p in PLAYERS {
        for (first, second) in [(true, false), (false, true), (true, true), (false, false)] {
            let play = |magnitude: f32| {
                let mut module = make(p.d, &[]);
                let stroke = |high: bool| {
                    let value = if high { magnitude } else { -magnitude };
                    Stroke {
                        pitch: value,
                        gate: value,
                        velocity: value,
                        lungs: Some(-value),
                    }
                };
                let attack = stroke(first).play(&mut *module, 600, 64);
                let rest = stroke(second).play(&mut *module, 360, 77);
                let held = p.held().play(&mut *module, 12_000, 256);
                let gap = Stroke { gate: 0.0, ..p.held() };
                gap.play(&mut *module, 9_600, 512);
                let next = p.held().play(&mut *module, 9_600, 512);
                [attack, rest, held, next]
            };
            let whole = play(f32::MAX);
            // At ten octaves either way, Pitch is past both ends
            // of the wind range. The other inputs have unit range.
            assert!(whole == play(1.0), "{} {first} then {second}", p.d.id);
            let [_, _, _, [note, _, _]] = &whole;
            assert!(size(&note[4800..]) > 0.0001, "{}", p.d.id);
        }
    }
}

/// Exercise each cable alone on every technique. A low gate during
/// the combined gesture could otherwise hide a bad pressure or pitch.
#[test]
fn each_extreme_cable_matches_its_limit_while_playing() {
    for p in PLAYERS {
        for (index, technique) in Technique::ALL.iter().enumerate() {
            let settings = [(p.technique, index as f32)];
            let mut huge = make(p.d, &settings);
            let mut normal = make(p.d, &settings);
            let held = Stroke {
                velocity: 0.65,
                lungs: Some(0.35),
                ..p.held()
            };
            let play =
                |module: &mut dyn Module, change| [held, change, held].map(|stroke| stroke.play(module, 960, 64));
            for sign in [-1.0, 1.0] {
                for ((name, high), (_, limit)) in
                    held.with_cable(f32::MAX * sign).into_iter().zip(held.with_cable(sign))
                {
                    assert!(
                        play(&mut *huge, high) == play(&mut *normal, limit),
                        "{} {technique:?} {name} sign {sign}",
                        p.d.id
                    );
                }
            }
        }
    }
}

/// Reed closure and recovery are visible without letting the key up.
#[test]
fn a_reed_shuts_and_speaks_again() {
    for p in PLAYERS.iter().filter(|p| p.d.params[p.pressure].max > 1.0) {
        let mut module = make(p.d, &[(p.pressure, 1.1)]);
        let stroke = p.held();
        stroke.play(&mut *module, 14_400, 512);
        assert_eq!(p.status(&*module), "Reed shut", "{}", p.d.id);
        module.set_param(p.pressure, 0.10);
        stroke.play(&mut *module, 14_400, 512);
        assert_eq!(p.status(&*module), "Too soft to sound", "{}", p.d.id);
        module.set_param(p.pressure, p.d.params[p.pressure].default);
        let [sound, ..] = stroke.play(&mut *module, 19_200, 512);
        assert!(size(&sound[9600..]) > 0.001, "{}", p.d.id);
    }
}
