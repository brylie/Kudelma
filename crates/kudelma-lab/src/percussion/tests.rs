//! Play the selectors and the live pressure through the lab interface.
use super::*;

/// A lab stroke should agree sample for sample with the selected body,
/// including the conversion of percentages and the interval of a pair.
#[test]
fn the_lab_reaches_all_six_bodies() {
    for (entry, voice, touch) in [
        (AGOGO, Voice::Low, 0.0),
        (AGOGO, Voice::High, 1.0),
        (COWBELL, Voice::Cowbell, 64.0),
        (CLAVES, Voice::Claves, 0.0),
        (CLAVES, Voice::ClavesII, 1.0),
        (WOODBLOCK, Voice::Woodblock, 78.0),
    ] {
        let rate = 48000.0;
        let mut player = (entry.make)(rate);
        assert!(player.bytes() < 1024);
        let mut body = Body::new(rate);
        let mute = if voice == Voice::Cowbell { 0.64 } else { 0.0 };
        let hit = Strike {
            voice,
            hz: voice.tune(),
            velocity: 0.9,
            hardness: 0.34,
            position: if voice == Voice::Woodblock { 0.78 } else { 0.5 },
        };
        body.strike(hit, mute);
        for i in 0..4096 {
            let frame = Play {
                voice: 0,
                hz: hit.hz,
                gate: i < 10,
                strike: i == 0,
                velocity: hit.velocity,
                controls: &[34.0, touch],
            };
            assert_eq!(player.tick(&frame), body.tick(mute), "{}", entry.name);
        }
    }
}
