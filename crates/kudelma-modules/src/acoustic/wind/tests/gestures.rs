//! Play the gestures through their patch controls with the key still down.

use super::*;
use kudelma_analysis::tone;

/// Keep the breath continuous so a turn cannot hide the movement.
fn sustained(d: &ModuleDescriptor, length: usize) -> Box<dyn Module> {
    make(d, &[(length, 1.0)])
}

/// Give the moving parts time to settle on the new resonance. Measure
/// the sounding pitch in a narrow band around the expected note.
fn sounds_at(voice: &mut dyn Module, stroke: Stroke, hz: f64) -> f32 {
    let [sound, ..] = stroke.play(voice, 19_200, 256);
    let held = &sound[9_600..];
    let actual = tone::pitch(held, f64::from(RATE), hz * 0.94, hz * 1.06).expect("a note");
    let offset = tone::cents(actual.hz, hz);
    assert!(
        offset.abs() < 15.0 && actual.clarity > 0.65,
        "{hz} Hz, {offset} cents, {actual:?}"
    );
    size(held)
}

/// Half travel obstructs the air. Full travel clears the piston and
/// connects the first loop. Use the other two pistons with the slide.
#[test]
fn the_first_piston_has_a_quiet_middle_and_a_tuned_stop() {
    let first = param_index!(TRUMPET, "first_valve");
    let mut voice = sustained(&TRUMPET, param_index!(TRUMPET, "breath_length"));
    let stroke = player_at!(TRUMPET, 60.0).held();
    let open = sounds_at(&mut *voice, stroke, 261.63);
    voice.set_param(first, 0.5);
    let [choked, ..] = stroke.play(&mut *voice, 19_200, 128);
    voice.set_param(first, 1.0);
    let down = sounds_at(&mut *voice, stroke, 233.08);
    assert!(size(&choked[9_600..]) < open.min(down));
    voice.set_param(param_index!(TRUMPET, "third_valve"), 1.0);
    voice.set_param(param_index!(TRUMPET, "third_slide"), 17.15);
    sounds_at(&mut *voice, stroke, 196.0);
    voice.set_param(param_index!(TRUMPET, "second_valve"), 1.0);
    voice.set_param(param_index!(TRUMPET, "third_slide"), 31.88);
    sounds_at(&mut *voice, stroke, 185.0);
}

/// Go down and back up with the lip, then take the long route to low F.
#[test]
fn the_tuba_reaches_the_pedal_and_low_f_in_one_stroke() {
    let mut voice = sustained(&TUBA, param_index!(TUBA, "breath_length"));
    let stroke = player_at!(TUBA, 36.0).held();
    let lip = param_index!(TUBA, "lip_slur");
    sounds_at(&mut *voice, stroke, 65.41);
    voice.set_param(lip, -1.0);
    sounds_at(&mut *voice, stroke, 32.70);
    voice.set_param(lip, 0.0);
    sounds_at(&mut *voice, stroke, 65.41);
    voice.set_param(param_index!(TUBA, "fourth_valve"), 1.0);
    sounds_at(&mut *voice, stroke, 49.0);
    voice.set_param(param_index!(TUBA, "long_fifth_valve"), 1.0);
    sounds_at(&mut *voice, stroke, 43.65);
}

/// The white mark follows the playing movement even on a steady
/// breath. The reed and the bell must also change the sound.
#[test]
fn each_saxophone_follows_its_own_playing_control() {
    for (player, key, setting) in [
        (
            player_at!(SOPRANO_SAX, 69.0),
            param_index!(SOPRANO_SAX, "jaw_drop"),
            0.7,
        ),
        (player_at!(ALTO_SAX, 60.0), param_index!(ALTO_SAX, "subtone"), 0.7),
        (player_at!(TENOR_SAX, 55.0), param_index!(TENOR_SAX, "growl"), 0.7),
        (
            player_at!(BARITONE_SAX, 41.0),
            param_index!(BARITONE_SAX, "jaw_vibrato"),
            24.5,
        ),
    ] {
        let d = player.d;
        let mut voice = sustained(d, player.length);
        let mut still = sustained(d, player.length);
        let stroke = player.held();
        stroke.play(&mut *voice, 14_400, 256);
        assert!(still.copy_state_from(&*voice));
        voice.set_param(key, setting);
        let [moved, ..] = stroke.play(&mut *voice, 19_200, 256);
        let [plain, ..] = stroke.play(&mut *still, 19_200, 256);
        let delta: Vec<_> = moved.iter().zip(&plain).map(|(a, b)| a - b).collect();
        assert!(size(&delta) > 0.05 * size(&plain), "{}", d.id);
        let [_, _, _, movement, ..] = player.read(&*voice)[..] else {
            panic!("{}", d.id)
        };
        assert!((movement - 0.7).abs() < 0.001, "{}: {movement}", d.id);
    }
}

/// Set the position on the first frame with an assignment. A panel
/// knob glides and would reach the two stops at different times.
fn at_stop(voice: &mut dyn Module, stroke: Stroke, key: usize, position: f32) -> Vec<f32> {
    let mut sound = Vec::new();
    let mut out = [[0.0; 480]; 3];
    for _ in 0..10 {
        run_assigned(
            voice,
            RATE,
            &[
                &[stroke.pitch; 480],
                &[stroke.gate; 480],
                &[stroke.velocity; 480],
                &[0.0; 480],
            ],
            &[true, true, true, false],
            &mut out.each_mut().map(|x| x.as_mut_slice()),
            &[(key, &[position; 480])],
        );
        sound.extend_from_slice(&out[0]);
    }
    sound
}

/// Moving a piston just across a stop adds a short noise to the note.
/// Compare the same breath just short of contact. The two positions
/// are close enough that the change in tube length alone is inaudible.
#[test]
fn a_moving_valve_sounds_at_both_ends_of_its_travel() {
    for (player, key) in [
        (player_at!(TROMBONE, 58.0), param_index!(TROMBONE, "f_trigger")),
        (player_at!(TRUMPET, 60.0), param_index!(TRUMPET, "first_valve")),
        (player_at!(TRUMPET, 60.0), param_index!(TRUMPET, "second_valve")),
        (player_at!(TRUMPET, 60.0), param_index!(TRUMPET, "third_valve")),
        (player_at!(TUBA, 36.0), param_index!(TUBA, "first_valve")),
        (player_at!(TUBA, 36.0), param_index!(TUBA, "fourth_valve")),
        (player_at!(TUBA, 36.0), param_index!(TUBA, "long_fifth_valve")),
    ] {
        let d = player.d;
        let mut voice = sustained(d, player.length);
        let mut near = sustained(d, player.length);
        let stroke = player.held();
        stroke.play(&mut *voice, 14_400, 256);
        for (seat, direction) in [(0.99, 1.0), (0.01, -1.0)] {
            assert!(near.copy_state_from(&*voice));
            let hit = at_stop(&mut *voice, stroke, key, seat);
            let miss = at_stop(&mut *near, stroke, key, seat - direction * 1e-6);
            let delta: Vec<_> = hit.iter().zip(&miss).map(|(a, b)| a - b).collect();
            // Compare the first and last 10 ms of the same movement.
            let contact = size(&delta[..480]);
            let later = size(&delta[4320..]);
            assert!(
                contact > 0.0001 && contact > 4.0 * later,
                "{} {} at {seat}: {contact} then {later}",
                d.id,
                d.params[key].name
            );
        }
    }
}
