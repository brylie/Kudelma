//! Serialise matched levels once per track and differences once per pair.
//! Keep the measurements on the onset clock, before the preview gain.

use super::{Fault, cell};
use crate::review::curves::{self, CENTRE_MS, STEP_MS};
use serde_json::{Value, json};
use std::io::{BufWriter, Write};
use std::path::Path;

/// Work on the same mono channel and the same onsets as the other plots.
pub(super) fn levels(channels: &[&[f64]], times: &[usize]) -> Value {
    let tracks: Vec<_> = channels
        .iter()
        .zip(times)
        .map(|(x, &at)| curves::measure(&x[at.min(x.len())..]))
        .collect();
    let mut pairs = Vec::new();
    for (i, a) in tracks.iter().enumerate() {
        for (j, b) in tracks.iter().enumerate().skip(i + 1) {
            pairs.push(json!({"first":i,"second":j,"delta":curves::compare(a,b)}));
        }
    }
    json!({"tracks":tracks,"pairs":pairs,"centre_ms":CENTRE_MS,"step_ms":STEP_MS,"fall_db":curves::FALL_DB})
}

/// Count the independent short windows even when only one track reaches
/// the end. Missing cells in the smooth readings remain empty.
fn length(track: &Value) -> usize {
    track["short_dbfs"].as_array().map_or(0, Vec::len)
}

/// Stream time steps straight to the file. A six-track case has fifteen
/// pairs, so a second copy of all their rows would be large.
pub(super) fn write(path: &Path, cases: &[Value]) -> Result<(), Fault> {
    let mut out = BufWriter::new(std::fs::File::create(path)?);
    writeln!(
        out,
        "case,first,second,ms,first_5ms_dbfs,second_5ms_dbfs,first_60ms_dbfs,second_60ms_dbfs,first_minus_second_db,shape_difference_db\r"
    )?;
    for case in cases {
        let levels = &case["curves"];
        let Some(pairs) = levels["pairs"].as_array() else {
            continue;
        };
        for pair in pairs {
            let i = pair["first"].as_u64().unwrap() as usize;
            let j = pair["second"].as_u64().unwrap() as usize;
            let a = &levels["tracks"][i];
            let b = &levels["tracks"][j];
            let d = &pair["delta"];
            let prefix = format!(
                "{},{},{}",
                cell(&case["title"]),
                cell(&case["tracks"][i]["label"]),
                cell(&case["tracks"][j]["label"])
            );
            for k in 0..length(a).max(length(b)) {
                let read = |track: &Value, key: &str| {
                    k.checked_sub(CENTRE_MS / STEP_MS)
                        .map_or_else(String::new, |at| cell(&track[key][at]))
                };
                writeln!(
                    out,
                    "{prefix},{},{},{},{},{},{},{}\r",
                    k * STEP_MS,
                    cell(&a["short_dbfs"][k]),
                    cell(&b["short_dbfs"][k]),
                    read(a, "smooth_dbfs"),
                    read(b, "smooth_dbfs"),
                    read(d, "raw_db"),
                    read(d, "shape_db")
                )?;
            }
        }
    }
    out.flush()?;
    Ok(())
}
