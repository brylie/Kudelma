//! Private offline graph driver. The tour supplies patch paths and timed events.
use loom_core::{EngineConfig, MidiEvent, OutputSafety, offline};
use loom_host_desktop::opening::ReadPatch;
use std::error::Error;
use std::io::{self, Write};
use std::path::Path;

/// Parse channel-one "ms,key,velocity,duration" notes or "ms,CC,value" controls.
fn schedule(events: impl Iterator<Item = String>) -> Result<Vec<(usize, MidiEvent)>, Box<dyn Error>> {
    let mut result = Vec::new();
    for spec in events {
        let numbers = spec.split(',').map(str::parse::<u16>).collect::<Result<Vec<_>, _>>()?;
        let [time, key, value, rest @ ..] = numbers.as_slice() else {
            return Err("missing event fields".into());
        };
        let frame = usize::from(*time) * 48;
        let key = u8::try_from(*key)?;
        let value = u8::try_from(*value)?;
        if key > 127 || value > 127 {
            return Err("invalid MIDI data".into());
        }
        match rest {
            [] => result.push((frame, MidiEvent::control_change(0, 0, key, value))),
            [duration] => {
                result.push((frame, MidiEvent::note_on(0, 0, key, value)));
                result.push((frame + 48 * usize::from(*duration), MidiEvent::note_off(0, 0, key)));
            }
            _ => return Err("unexpected event fields".into()),
        }
    }
    result.sort_by_key(|event| event.0);
    Ok(result)
}

/// Render the left output at 48 kHz. No audio device or transport clock is needed.
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("missing patch")?;
    let frames = usize::from(args.next().ok_or("missing length")?.parse::<u16>()?) * 48;
    let mut config = EngineConfig::with_sample_rate(48000.0);
    match args.next().as_deref() {
        Some("off") => config.output_safety = OutputSafety::Off,
        Some("default") => {}
        _ => return Err("choose output safety".into()),
    }
    let events = schedule(args)?;
    let registry = loom_modules::registry();
    let opening = ReadPatch::file(Path::new(&path), None)?
        .look_now()
        .open_now(&registry, 48000.0)
        .map_err(|error| error.line("tour"))?;
    let (mut loaded, _) = opening.prepare(registry, config)?;
    if !loaded.notes.is_empty() {
        return Err(format!("unexpected patch warnings: {:?}", loaded.notes).into());
    }
    loaded.parts.controller.build_levels_now()?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let (mut left, mut right) = ([0.0; 256], [0.0; 256]);
    for (time, length) in offline::blocks(frames, left.len()) {
        let drops = offline::play_block(
            &mut loaded.parts,
            &events,
            time,
            &mut left[..length],
            &mut right[..length],
        );
        if drops != 0 {
            return Err("offline event dropped".into());
        }
        for sample in &left[..length] {
            out.write_all(&sample.to_le_bytes())?;
        }
    }
    out.flush()?;
    Ok(())
}
