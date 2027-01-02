//! The host saves a complete patch and its independent performance controls.
//! Only the control thread, editor and preset callbacks see the document.
use super::{
    exchange::Exchange,
    graph::{Details, Graph},
};
use crate::state::{Params, Shared};
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, RwLock, atomic::Ordering::Acquire};

pub(crate) const MACROS: usize = 8;
pub(crate) const LEVEL: usize = MACROS;
pub(crate) const BYPASS: usize = LEVEL + 1;
pub(crate) const COUNT: usize = BYPASS + 1;
pub(crate) const DEFAULT: Params = [0.45, 0.22, 0.24, 0.35, 0.46, 0.28, 0.32, 0.38, 1., 0.];

/// Stable host names in saved parameter order.
pub(crate) const NAMES: [&std::ffi::CStr; COUNT] = [
    c"Macro 1",
    c"Macro 2",
    c"Macro 3",
    c"Macro 4",
    c"Macro 5",
    c"Macro 6",
    c"Macro 7",
    c"Macro 8",
    c"Level",
    c"Bypass",
];

/// The two labels are the complete set of values for a switch.
pub(crate) fn choices(id: usize) -> Option<[&'static str; 2]> {
    match id {
        BYPASS => Some(["Off", "On"]),
        _ => None,
    }
}

/// Same text limit as the desktop patch reader. A state never grants file access.
const MAX_TEXT: usize = 64 << 20;
const HEADER: [u8; 8] = *b"KDPP\x01\x00\x0a\x00";
const FIXED: usize = 12 + COUNT * 8;
pub(crate) const STARTER: &str = include_str!("../../resources/amber-glass.ron");

/// The source is immutable, including embedded sub-patch definitions.
struct Document {
    text: Arc<str>,
    rate: f32,
    info: Option<Arc<Details>>,
}

/// Keep the lock in the plug-in, away from the engine and audio callback.
/// The first open and last close only exchange a handle. Slow builds run
/// without the lock, so another instance can open or finish at any time.
struct Library {
    instances: usize,
    cache: Option<Arc<kudelma_modules::ModuleCache>>,
}

/// RwLock keeps the lock inline on macOS, where a static Mutex would
/// retain a heap allocation on unload.
static LIBRARY: RwLock<Library> = RwLock::new(Library {
    instances: 0,
    cache: None,
});

/// The callback is only used to prepare a graph. A standalone caller
/// outside a host session gets temporary storage.
fn resources() -> Arc<kudelma_modules::ModuleCache> {
    LIBRARY
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .cache
        .clone()
        .unwrap_or_default()
}

/// The audio thread sees only the exchange. No host stream call holds the lock.
pub(crate) struct Session {
    clock: std::sync::atomic::AtomicU32,
    document: Mutex<Document>,
    pub(super) exchange: Exchange,
}

impl Drop for Session {
    /// A DAW can unload the library without exiting. Drop our references
    /// to the registry and tables while the library is still mapped.
    fn drop(&mut self) {
        let mut library = LIBRARY.write().unwrap_or_else(|e| e.into_inner());
        library.instances -= 1;
        if library.instances == 0 {
            let last = library.cache.take();
            drop(library);
            drop(last);
        }
    }
}

impl Session {
    /// A DAW can query the controls and save state before activation.
    pub(crate) fn new() -> Self {
        {
            let mut library = LIBRARY.write().unwrap_or_else(|e| e.into_inner());
            if library.instances == 0 {
                kudelma_modules::ModuleCache::set_source(resources);
                library.cache = Some(Arc::default());
            }
            library.instances += 1;
        }
        Self {
            clock: std::sync::atomic::AtomicU32::new(0),
            document: Mutex::new(Document {
                text: STARTER.into(),
                rate: 48000.,
                info: None,
            }),
            exchange: Exchange::default(),
        }
    }

    /// One atomic holds tenths of a beat per minute and two flags. A
    /// timer tick never needs to borrow the audio thread's engine.
    pub(super) fn report(&self, time: kudelma_core::TransportInfo, hosted: bool) {
        let tempo = (time.tempo() * 10.).round() as u32;
        self.clock.store(
            (tempo << 2) | (u32::from(time.playing()) << 1) | u32::from(hosted),
            std::sync::atomic::Ordering::Relaxed,
        );
    }

    /// The host has not started processing when the tempo is still zero.
    pub(crate) fn clock(&self) -> (u32, bool, bool) {
        let value = self.clock.load(std::sync::atomic::Ordering::Relaxed);
        (value >> 2, value & 2 != 0, value & 1 != 0)
    }

    /// The document is replaced at once, after a successful prepare.
    fn document(&self) -> MutexGuard<'_, Document> {
        self.document.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// An editor can open before the host announces the sample rate.
    pub(crate) fn details(&self) -> Option<Arc<Details>> {
        self.exchange.collect();
        let mut doc = self.document();
        if doc.info.is_none() {
            let (_, details) = Graph::prepare(&doc.text, doc.rate).ok()?;
            doc.info = Some(Arc::new(details));
        }
        doc.info.clone()
    }
}

impl Shared {
    /// Rebuild at the host's actual rate, even after a previous activation.
    pub(super) fn start(&self, rate: f32) -> Option<Box<Graph>> {
        let mut doc = self.session.document();
        let (mut graph, details) = Graph::prepare(&doc.text, rate).ok()?;
        graph.revision = self.revision.load(Acquire);
        graph.apply(self.snapshot()?);
        self.session.exchange.clear();
        self.session.clock.store(0, std::sync::atomic::Ordering::Relaxed);
        doc.rate = rate;
        doc.info = Some(Arc::new(details));
        Some(graph)
    }

    /// Keep a bad file or preset entirely outside the current performance.
    pub(crate) fn install(&self, text: Arc<str>, values: Option<Params>) -> Result<(), String> {
        if text.is_empty() || text.len() > MAX_TEXT {
            return Err("Choose a non-empty patch up to 64 MiB.".into());
        }
        let mut doc = self.session.document();
        let (mut graph, details) = Graph::prepare(&text, doc.rate)?;
        // Browsing another sound must not raise a quiet fader or unmute
        // the track. Only a host state includes output controls.
        let update = values.as_ref().map_or(&details.defaults[..MACROS], |saved| &saved[..]);
        graph.apply(values.unwrap_or(details.defaults));
        if !self.replace(update, |revision| {
            if values.is_none() {
                graph.values[LEVEL] = self.get(LEVEL);
                graph.values[BYPASS] = self.get(BYPASS);
            }
            // Queued taps and lit keys belong to the previous sound.
            // A suspended host might not run another callback for a while.
            for key in self.pending.iter().chain(&self.keys) {
                key.store(0, std::sync::atomic::Ordering::Release);
            }
            graph.revision = revision;
            self.session.exchange.publish(graph);
        }) {
            return Err("The host is loading another patch.".into());
        }
        self.session.clock.store(0, std::sync::atomic::Ordering::Relaxed);
        doc.text = text;
        doc.info = Some(Arc::new(details));
        Ok(())
    }

    /// Only an explicit file choice can open a path. Never try to read a
    /// directory, device or pipe, and keep the bound if the file grows.
    pub(crate) fn open_patch(&self, path: &Path) -> Result<(), String> {
        let error = |e: std::io::Error| e.to_string();
        let meta = path.metadata().map_err(error)?;
        if !meta.is_file() || meta.len() > MAX_TEXT as u64 {
            return Err("Choose a patch file up to 64 MiB.".into());
        }
        let mut text = String::new();
        std::fs::File::open(path)
            .map_err(error)?
            .take(MAX_TEXT as u64 + 1)
            .read_to_string(&mut text)
            .map_err(error)?;
        self.install(text.into(), None)
    }

    /// A fixed prefix bounds the remainder. Read the controls and complete
    /// UTF-8 patch before installing anything. No path is part of this format.
    pub(crate) fn transfer(&self, load: bool, mut io: impl FnMut(&mut [u8]) -> bool) -> bool {
        let mut prefix = [0; FIXED];
        if !load {
            let text = {
                let doc = self.session.document();
                if !self.write_controls(&mut prefix[12..]) {
                    return false;
                }
                prefix[..8].copy_from_slice(&HEADER);
                prefix[8..12].copy_from_slice(&(doc.text.len() as u32).to_le_bytes());
                Arc::clone(&doc.text)
            };
            // The stream callback takes mutable storage even on write.
            // Keep the text immutable without duplicating a large project.
            let mut chunk = [0; 8192];
            return io(&mut prefix)
                && text.as_bytes().chunks(chunk.len()).all(|part| {
                    let piece = &mut chunk[..part.len()];
                    piece.copy_from_slice(part);
                    io(piece)
                });
        }
        if !io(&mut prefix) || !prefix.starts_with(&HEADER) {
            return false;
        }
        let len = u32::from_le_bytes([prefix[8], prefix[9], prefix[10], prefix[11]]) as usize;
        if !(1..=MAX_TEXT).contains(&len) {
            return false;
        }
        let Some(values) = Self::read_controls(&prefix[12..]) else {
            return false;
        };
        let mut text = vec![0; len];
        io(&mut text) && std::str::from_utf8(&text).is_ok_and(|s| self.install(s.into(), Some(values)).is_ok())
    }
}
