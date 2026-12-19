//! Offline E5 controls. This driver links only to a temporary diagnostic build.
use loom_dsp::bowed::{Bowed, Instrument, Play, Settings, listen_tap};
use std::io::{self, Write};

/// Compare three body settings on one fixed gesture, then lean into another stroke.
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (mix, shaped) in [(0.8, false), (0.0, false), (1.0, false), (0.8, true)] {
        let mut engine = Bowed::new(48000.0, 0x7669_6f6c);
        let mut settings = Settings::usual(Instrument::Violin);
        settings.body = mix;
        for i in 0..126000 {
            if shaped {
                let t = ((i as f32 - 4800.0) / 48000.0).max(0.0);
                let k = (t / 0.8).min(1.0);
                let u = k * k * (3.0 - 2.0 * k);
                settings.speed = 0.105 + 0.20 * u;
                settings.weight = 0.32 + 0.13 * u;
                settings.place = 0.115 - 0.03 * u;
            }
            let play = Play {
                hz: if i < 4800 { 220.0 } else { 659.255_1 },
                gate: (4800..58800).contains(&i),
                strike: (i == 4800).then_some(1.0),
                arm: 0.0,
            };
            let sample = engine.tick(&settings, play);
            for value in listen_tap().into_iter().chain([sample]) {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
