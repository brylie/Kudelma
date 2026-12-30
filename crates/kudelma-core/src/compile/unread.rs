//! Which outputs nothing reads, so a module may skip their work
//! ([`PortIo::is_read`](crate::PortIo::is_read)).
//!
//! The compiler lists every buffer the engine reads during a block. An
//! output whose buffers are not on the list is unread. A patch that starts
//! to read it, with a cable, an assignment, or a meter, is a new schedule, so
//! the answer is right for as long as the schedule runs.

use std::collections::HashSet;

use super::{ModSource, Schedule};

/// How many outputs a mask has room for. A later output counts as read.
const PORTS: usize = u64::BITS as usize;

/// Sets [`ModuleOp::unread`](super::ModuleOp::unread) on every operation.
/// Runs last, when every pointer of the schedule is in place.
///
/// A module with a bundle port keeps all its outputs read: its channels are
/// looked up one by one, and the modules that have them do little for each.
pub(super) fn mark(schedule: &mut Schedule) {
    let read = read_buffers(schedule);
    for op in &mut schedule.ops {
        if op.bundles.0 != op.bundles.1 {
            continue;
        }
        let outputs = &schedule.output_ptrs[op.outputs.0 as usize..op.outputs.1 as usize];
        let right = &schedule.right_ptrs[op.right.0 as usize..op.right.1 as usize];
        op.unread = outputs
            .iter()
            .take(PORTS)
            .enumerate()
            .filter(|&(port, &left)| {
                !read.contains(&left.cast_const())
                    && !right.iter().any(|side| {
                        side.output && usize::from(side.port) == port && read.contains(&side.ptr.cast_const())
                    })
            })
            .fold(0, |mask, (port, _)| mask | 1 << port);
    }
}

/// Every buffer something in the schedule reads while it runs.
///
/// `sources` is not here. The next schedule reads the last frame of one at a
/// swap, and a module writes that frame for an unread output too.
fn read_buffers(schedule: &Schedule) -> HashSet<*const f32> {
    let mut read: HashSet<*const f32> = schedule.input_ptrs.iter().copied().collect();
    read.extend(
        schedule
            .right_ptrs
            .iter()
            .filter(|side| !side.output)
            .map(|side| side.ptr.cast_const()),
    );
    for bundle in &schedule.bundle_ports {
        // An output's channels are here too, which only counts them as read.
        read.extend(bundle.channels.iter().map(|channel| channel.cast_const()));
        read.insert(bundle.normal);
    }
    for source in schedule.fills.iter().flat_map(|fill| &fill.sources) {
        if let ModSource::Live { buffer, .. } = source {
            read.insert(*buffer);
        }
    }
    read.extend(schedule.taps.iter().map(|tap| tap.input));
    read.extend(
        schedule
            .downmixes
            .iter()
            .flat_map(|downmix| [downmix.left, downmix.right]),
    );
    read.extend(schedule.cable_fades.iter().map(crate::cable_fade::InputFade::target));
    read.extend(schedule.reads.iter().map(|one| one.ptr));
    read.extend(schedule.outputs.iter().flat_map(|output| [output.left, output.right]));
    for probe in &schedule.probes {
        read.insert(probe.buffer);
        read.extend(probe.right);
    }
    for pair in &schedule.pairs {
        read.extend([pair.x, pair.y]);
        read.extend(pair.x_right);
        read.extend(pair.y_right);
    }
    read.insert(schedule.active_scale);
    read
}
