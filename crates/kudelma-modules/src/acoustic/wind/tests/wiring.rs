//! Compare a whole note with the voice on its own. Never call the
//! module's settings function here. The patch controls and the fields
//! on the instrument are two independent ways to play the same note.

use super::*;

/// Bind every control by name on this particular descriptor, including
/// the ones in the inspector. A misspelt or removed name fails the build.
macro_rules! check_voice {
    ($module:ident, $note:literal, $voice:ty, $s:ident, $($name:literal => $value:expr),+ $(,)?) => {{
        let params = [
            (param_index!($module, "technique"), 3.0),
            (param_index!($module, "breath_length"), 1.0),
            (param_index!($module, "seed"), 1474.0),
            (param_index!($module, "octave"), -1.0),
            $((param_index!($module, $name), $value),)+
        ];
        let mut voice = <$voice>::new(RATE);
        same_note(&$module, $note, &params, |play| voice.tick(&$s, play));
    }};
}

/// Play an octave above the test key and use Octave to come back down.
/// At full velocity the module's gain is exactly one.
fn same_note(d: &'static ModuleDescriptor, key: f32, params: &[(usize, f32)], mut tick: impl FnMut(&Play) -> f32) {
    assert_eq!(params.len(), d.params.len(), "{}", d.id);
    for (index, spec) in d.params.iter().enumerate() {
        let Some(&(_, value)) = params.iter().find(|&&(i, _)| i == index) else {
            panic!("missing {} on {}", spec.name, d.id);
        };
        assert!((spec.min..=spec.max).contains(&value), "{} {}", d.id, spec.name);
        assert_ne!(value, spec.default, "{} {}", d.id, spec.name);
    }
    let mut module = make(d, params);
    let stroke = Stroke {
        pitch: pitch::from_midi_note(key + 12.0),
        velocity: 1.0,
        gate: 1.0,
        lungs: None,
    };
    let [sound, breath, turn] = stroke.play(&mut *module, 19_200, 127);
    let mut play = Play {
        hz: pitch::to_hz(stroke.pitch - pitch::PER_OCTAVE),
        gate: true,
        strike: true,
        velocity: 1.0,
        technique: Technique::Flutter,
        supply: Supply::Endless,
        seed: Streams::of(d, 1).word(1474, 0, 0),
    };
    assert!(size(&sound) > 0.0001, "{} never spoke", d.id);
    assert!(breath.iter().chain(&turn).all(|&x| x == 0.0), "{}", d.id);
    for (i, sample) in sound.iter().enumerate() {
        assert_eq!(sample.to_bits(), tick(&play).to_bits(), "{} at frame {i}", d.id);
        play.strike = false;
    }
}

/// Use the same mouthpiece settings on two different bores.
#[test]
fn both_clarinets() {
    let s = wind::reed::Settings {
        pressure: 0.61,
        opening: 0.57,
        breath_noise: 0.23,
        brightness: 0.72,
    };
    macro_rules! clarinet {
        ($module:ident, $note:literal, $voice:ident) => {
            check_voice!($module, $note, wind::reed::$voice, s,
                "pressure" => s.pressure,
                "reed_opening" => s.opening,
                "breath_noise" => s.breath_noise,
                "brightness" => s.brightness,
            );
        };
    }
    clarinet!(CLARINET, 62.0, Clarinet);
    clarinet!(BASS_CLARINET, 40.0, BassClarinet);
}

/// Muffling the reed and humming into it must stay independent.
#[test]
fn all_four_saxophones() {
    let s = wind::saxophone::Settings {
        pressure: 0.63,
        reed_opening: 0.57,
        jaw_drop: 0.18,
        subtone: 0.32,
        growl: 0.47,
        jaw_vibrato: 12.5,
    };
    macro_rules! sax {
        ($module:ident, $note:literal, $voice:ident) => {
            check_voice!($module, $note, wind::saxophone::$voice, s,
                "pressure" => s.pressure,
                "reed_opening" => s.reed_opening,
                "jaw_drop" => s.jaw_drop,
                "subtone" => s.subtone,
                "growl" => s.growl,
                "jaw_vibrato" => s.jaw_vibrato,
            );
        };
    }
    sax!(SOPRANO_SAX, 69.0, Soprano);
    sax!(ALTO_SAX, 60.0, Alto);
    sax!(TENOR_SAX, 55.0, Tenor);
    sax!(BARITONE_SAX, 41.0, Baritone);
}

/// The angle and the opening both start halfway up.
#[test]
fn flute() {
    let s = wind::flute::Settings {
        pressure: 0.67,
        angle: 0.35,
        lip_opening: 0.61,
        breath_noise: 0.23,
        breath_vibrato: 0.42,
    };
    check_voice!(FLUTE, 69.0, wind::flute::Flute, s,
        "pressure" => s.pressure,
        "jet_angle" => s.angle,
        "lip_opening" => s.lip_opening,
        "breath_noise" => s.breath_noise,
        "breath_vibrato" => s.breath_vibrato,
    );
}

/// Play the straight bore with a narrower jet.
#[test]
fn piccolo() {
    let s = wind::piccolo::Settings {
        pressure: 0.64,
        focus: 0.72,
        straight: true,
        breath_noise: 0.28,
    };
    check_voice!(PICCOLO, 80.0, wind::piccolo::Piccolo, s,
        "pressure" => s.pressure,
        "lip_focus" => s.focus,
        "bore" => 1.0,
        "breath_noise" => s.breath_noise,
    );
}

/// Give the leak enough pressure to bring the octave forward.
#[test]
fn soprano_recorder() {
    let s = wind::recorder::Settings {
        pressure: 0.65,
        thumb: 0.41,
        windway: 0.52,
        tongue_hiss: 0.37,
    };
    check_voice!(SOPRANO_RECORDER, 72.0, wind::recorder::Recorder, s,
        "pressure" => s.pressure,
        "thumb_leak" => s.thumb,
        "windway_height" => s.windway,
        "tongue_hiss" => s.tongue_hiss,
    );
}

/// Tilt the pipe while the breath pulses.
#[test]
fn pan_flute() {
    let s = wind::pan_flute::Settings {
        pressure: 0.61,
        tilt: 0.32,
        lip_opening: 0.58,
        percussive_air: 0.27,
        breath_vibrato: 0.48,
    };
    check_voice!(PAN_FLUTE, 69.0, wind::pan_flute::PanFlute, s,
        "pressure" => s.pressure,
        "tilt_away" => s.tilt,
        "lip_opening" => s.lip_opening,
        "percussive_air" => s.percussive_air,
        "breath_vibrato" => s.breath_vibrato,
    );
}

/// Cover part of the opening on the smaller vessel.
#[test]
fn ocarina() {
    let s = wind::ocarina::Settings {
        pressure: 0.57,
        area_covered: 0.13,
        finger_vibrato: 0.023,
        small: true,
        wind_noise: 0.26,
        breath_movement: 0.61,
    };
    check_voice!(OCARINA, 82.0, wind::ocarina::Ocarina, s,
        "pressure" => s.pressure,
        "area_covered" => s.area_covered,
        "finger_vibrato" => s.finger_vibrato,
        "vessel" => 1.0,
        "wind_noise" => s.wind_noise,
        "breath_movement" => s.breath_movement,
    );
}

/// Roll the reed and set a different gap between the blades.
#[test]
fn oboe() {
    let s = wind::oboe::Settings {
        pressure: 0.58,
        gap: 0.43,
        roll: 0.64,
        vibrato: 7.5,
    };
    check_voice!(OBOE, 70.0, wind::oboe::Oboe, s,
        "pressure" => s.pressure,
        "blade_gap" => s.gap,
        "reed_roll" => s.roll,
        "vibrato" => s.vibrato,
    );
}

/// Use A3 so the vent acts on the attack.
#[test]
fn bassoon() {
    let s = wind::bassoon::Settings {
        pressure: 0.59,
        bocal: 7.5,
        vent: 0.38,
        cushion: 0.46,
        vibrato: 6.25,
    };
    check_voice!(BASSOON, 57.0, wind::bassoon::Bassoon, s,
        "pressure" => s.pressure,
        "bocal" => s.bocal,
        "vent" => s.vent,
        "lip_cushion" => s.cushion,
        "vibrato" => s.vibrato,
    );
}

/// Bend with both the lips and the finger.
#[test]
fn duduk() {
    let s = wind::duduk::Settings {
        pressure: 0.62,
        bridle: 0.57,
        lip_bend: 45.5,
        hole_cover: 0.34,
        lip_vibrato: 8.25,
    };
    check_voice!(DUDUK, 57.0, wind::duduk::Duduk, s,
        "pressure" => s.pressure,
        "bridle" => s.bridle,
        "lip_bend" => s.lip_bend,
        "hole_cover" => s.hole_cover,
        "lip_vibrato" => s.lip_vibrato,
    );
}

/// Move the hand into the bell and add an edge.
#[test]
fn horn() {
    let s = wind::horn::Settings {
        pressure: 0.67,
        lip_slur: 0.26,
        hand: 0.38,
        cuivre: 0.55,
    };
    check_voice!(HORN, 53.0, wind::horn::Horn, s,
        "pressure" => s.pressure,
        "lip_slur" => s.lip_slur,
        "hand" => s.hand,
        "cuivre" => s.cuivre,
    );
}

/// The slide takes millimetres and the trigger takes a fraction.
#[test]
fn trombone() {
    let s = wind::trombone::Settings {
        pressure: 0.68,
        slide: 173.5,
        lip_slur: -0.23,
        trigger: 0.91,
        plunger: 0.32,
    };
    check_voice!(TROMBONE, 53.0, wind::trombone::Trombone, s,
        "pressure" => s.pressure,
        "slide_travel" => s.slide,
        "lip_slur" => s.lip_slur,
        "f_trigger" => s.trigger,
        "plunger" => s.plunger,
    );
}

/// Engage the third loop so the slide can change its length.
#[test]
fn trumpet() {
    let s = wind::trumpet::Settings {
        pressure: 0.73,
        lip_slur: 0.28,
        first: 0.17,
        second: 0.81,
        third: 0.96,
        slide: 17.5,
        mute: wind::trumpet::Mute::Cup,
    };
    check_voice!(TRUMPET, 65.0, wind::trumpet::Trumpet, s,
        "pressure" => s.pressure,
        "lip_slur" => s.lip_slur,
        "first_valve" => s.first,
        "second_valve" => s.second,
        "third_valve" => s.third,
        "third_slide" => s.slide,
        "mute" => 2.0,
    );
}

/// Use three different amounts of travel on the long loops.
#[test]
fn tuba() {
    let s = wind::tuba::Settings {
        pressure: 0.69,
        lip_slur: -0.21,
        first: 0.11,
        fourth: 0.86,
        fifth: 0.97,
    };
    check_voice!(TUBA, 43.0, wind::tuba::Tuba, s,
        "pressure" => s.pressure,
        "lip_slur" => s.lip_slur,
        "first_valve" => s.first,
        "fourth_valve" => s.fourth,
        "long_fifth_valve" => s.fifth,
    );
}
