//! A runtime check that code on the audio path makes no blocking system call.
//!
//! `assert_no_alloc` catches allocation. This module catches the other half of
//! hard rule 1: reads, writes, sleeps, and waits on a lock another thread
//! holds. It reads the calling thread's counters from Linux's
//! `/proc/thread-self` before and after the region:
//!
//! - `syscr` and `syscw` in `io` count read and write system calls, so a file
//!   read, a console write, or a socket call shows up.
//! - `voluntary_ctxt_switches` in `status` counts the times the thread gave up
//!   the processor, so a sleep or a wait on a held lock shows up.
//!
//! It cannot see a lock that nobody else holds: taking a free `Mutex` makes no
//! system call. The `realtime-blocking` ast-grep rule bans locks in the engine
//! crates for that reason.
//!
//! On other systems there is no such counter, so the region runs unchecked.
//! CI runs the tests on Linux.

/// The calling thread's system-call counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counters {
    /// Read system calls (`syscr`).
    reads: u64,
    /// Write system calls (`syscw`).
    writes: u64,
    /// Times the thread gave up the processor (`voluntary_ctxt_switches`).
    waits: u64,
}

impl Counters {
    /// How much each counter grew from `earlier` to `self`.
    fn since(self, earlier: Self) -> Self {
        Self {
            reads: self.reads.saturating_sub(earlier.reads),
            writes: self.writes.saturating_sub(earlier.writes),
            waits: self.waits.saturating_sub(earlier.waits),
        }
    }
}

/// Reads the calling thread's counters. Each call makes the same system calls
/// (two opens and two single reads into a buffer on the stack), so the cost of
/// reading cancels out against an empty region.
#[cfg(target_os = "linux")]
fn counters() -> Counters {
    use std::io::Read;
    /// The text of one small `/proc` file, read with a single `read` call.
    fn read(path: &str, buffer: &mut [u8; 4096]) -> usize {
        std::fs::File::open(path)
            .and_then(|mut file| file.read(buffer))
            .unwrap_or(0)
    }
    /// The number after `name` in a `/proc` file.
    fn field(text: &[u8], name: &str) -> u64 {
        let text = String::from_utf8_lossy(text);
        text.lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(0)
    }
    let mut io = [0; 4096];
    let mut status = [0; 4096];
    let io_len = read("/proc/thread-self/io", &mut io);
    let status_len = read("/proc/thread-self/status", &mut status);
    Counters {
        reads: field(&io[..io_len], "syscr:"),
        writes: field(&io[..io_len], "syscw:"),
        waits: field(&status[..status_len], "voluntary_ctxt_switches:"),
    }
}

/// No counters on this system: every region looks quiet.
#[cfg(not(target_os = "linux"))]
fn counters() -> Counters {
    Counters::default()
}

/// Whether this system can check a region. Only Linux has the counters.
#[must_use]
pub const fn can_check_blocking() -> bool {
    cfg!(target_os = "linux")
}

/// Runs `region` and panics if it made a read or write system call, slept, or
/// waited on another thread (hard rule 1). Returns what `region` returns.
///
/// Wrap audio-thread code in it, outside `assert_no_alloc`:
///
/// ```no_run
/// # fn process() {}
/// loom_test::assert_no_blocking(|| process());
/// ```
///
/// # Panics
///
/// Panics if the region blocked. A wait can also come from a page fault that
/// had to read the disk, which is rare once a test has warmed up.
pub fn assert_no_blocking<T>(region: impl FnOnce() -> T) -> T {
    // Measure the cost of measuring: an empty region.
    let start = counters();
    let overhead = counters().since(start);
    let before = counters();
    let result = region();
    let blocked = counters().since(before).since(overhead);
    assert!(
        blocked == Counters::default(),
        "the audio path blocked: {} read calls, {} write calls, {} waits. \
         Why: a system call or a wait can miss the buffer's deadline, and the \
         user hears a dropout (CONTRIBUTING.md, Rules for audio code). \
         Fix: move I/O to the control thread and pass data with a lock-free \
         queue or an atomic.",
        blocked.reads,
        blocked.writes,
        blocked.waits,
    );
    result
}

#[cfg(test)]
mod tests;
