//! Self-contained factory bank and explicit, read-only file selection.
//! Directory scans run on a user gesture, never on a timer or project recall.
use super::{Changes, Key, STARTER, Shared, layout::*, paint};
use kudelma_modules::midi::{KEY_STATE, NOTE_IN};
use kudelma_patch::Patch;
use std::path::PathBuf;

pub(super) const ROWS: usize = 8;
pub(super) const PAGE: usize = ROWS * 2;
const BANK: &[&str] = include!(concat!(env!("OUT_DIR"), "/library.rs"));

/// The first entry always re-opens the patch from a new instance.
#[derive(Clone)]
pub(super) enum Source {
    BuiltIn(&'static str),
    Folder(PathBuf),
    File(PathBuf),
}

/// Each row owns the name it presents. Opening a file uses the original
/// path, including any characters the panel font cannot display.
#[derive(Clone)]
pub(super) struct Entry {
    pub name: String,
    pub source: Source,
    pub self_playing: bool,
    pub keys: bool,
}

/// Commands come after the visible entries in the Tab order.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Command {
    Up,
    Home,
    Back,
    Forward,
    Close,
    Show(Filter),
}

/// A sound may play by itself and also respond to keys.
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Filter {
    #[default]
    All,
    Keys,
    Auto,
}

use Command::*;

pub(super) const BUTTONS: [(Rect, Command, &str); 8] = [
    (rect(432, 17, 69, 30), Show(Filter::All), "All"),
    (rect(507, 17, 75, 30), Show(Filter::Keys), "Keys"),
    (rect(588, 17, 75, 30), Show(Filter::Auto), "Auto"),
    (rect(532, 17, 54, 30), Up, "Up"),
    (rect(593, 17, 62, 30), Home, "Home"),
    (rect(607, 413, 97, 30), Back, "Previous"),
    (rect(712, 413, 102, 30), Forward, "Next"),
    (rect(740, 17, 74, 30), Close, "Close"),
];

/// The same geometry drives hit testing and rendering.
pub(super) fn row(index: usize) -> Rect {
    rect(
        18 + (index / ROWS) as i32 * 402,
        83 + (index % ROWS) as i32 * 39,
        394,
        35,
    )
}

/// Keep the last directory for the lifetime of the editor. It never
/// enters the state saved in a DAW project.
#[derive(Default)]
pub(super) struct Browser {
    open: bool,
    pub library: bool,
    pub filter: Filter,
    sounds: Vec<Entry>,
    pub directory: PathBuf,
    pub entries: Vec<Entry>,
    pub first: usize,
    /// Two pages can show different files with the same names at the same positions.
    pub listing: u64,
    pub focus: usize,
    pub error: String,
    drawn: i32,
}

/// Do not parse a graph just to show its name in the list.
fn builtin(text: &'static str) -> Option<Entry> {
    let patch = Patch::from_ron(text).ok()?;
    let keys = patch
        .modules
        .iter()
        .chain(patch.subpatches.values().flat_map(|def| &def.modules))
        .filter_map(|m| m.kind.split_once('@'))
        .any(|(id, _)| id == NOTE_IN.id || id == KEY_STATE.id);
    let metadata = patch.metadata;
    Some(Entry {
        name: metadata.name,
        source: Source::BuiltIn(text),
        self_playing: metadata.self_playing,
        keys,
    })
}

impl Browser {
    /// An open browser receives input before the instrument.
    pub(super) fn active(&self) -> bool {
        self.open
    }

    /// The two lists have the same navigation and focus model.
    pub(super) fn open(&mut self, library: bool) {
        self.open = true;
        self.library = library;
        if library {
            if self.sounds.is_empty() {
                self.sounds.extend(BANK.iter().filter_map(|s| builtin(s)));
                self.sounds.sort_by_cached_key(|e| e.name.to_lowercase());
                if let Some(first) = builtin(STARTER) {
                    self.sounds.insert(0, first);
                }
            }
            self.select(Filter::All);
        } else {
            if self.directory.as_os_str().is_empty() {
                self.directory = home();
            }
            self.scan();
        }
    }

    /// Changing lists never opens a sound or reparses the bank.
    fn select(&mut self, filter: Filter) {
        self.reset();
        self.filter = filter;
        self.entries.extend(
            self.sounds
                .iter()
                .filter(|e| match filter {
                    Filter::All => true,
                    Filter::Keys => e.keys,
                    Filter::Auto => e.self_playing,
                })
                .cloned(),
        );
    }

    /// A fresh listing always starts at its first row.
    fn reset(&mut self) {
        self.entries.clear();
        self.error.clear();
        self.show_page(0);
        self.focus = 0;
        self.drawn = 0;
    }

    /// Retire the previous rows on a scan, filter or page change.
    /// Moving focus in the same list keeps its accessibility elements.
    fn show_page(&mut self, first: usize) {
        self.first = first;
        self.listing = self.listing.wrapping_add(1).max(1);
    }

    /// Show folders first. The reader checks again when opening the selection.
    fn scan(&mut self) {
        self.reset();
        #[cfg(windows)]
        if self.directory.as_os_str().is_empty() {
            for drive in 'A'..='Z' {
                let name = format!("{drive}:\\");
                let path = PathBuf::from(&name);
                if path.is_dir() {
                    self.entries.push(Entry {
                        name,
                        source: Source::Folder(path),
                        self_playing: false,
                        keys: false,
                    });
                }
            }
            return;
        }
        let items = match std::fs::read_dir(&self.directory) {
            Ok(items) => items,
            Err(error) => {
                self.error = error.to_string();
                return;
            }
        };
        self.list(items);
    }

    /// Keep the readable entries and explain why a list may be incomplete.
    pub(super) fn list(&mut self, items: impl Iterator<Item = std::io::Result<std::fs::DirEntry>>) {
        for item in items {
            let item = match item {
                Ok(item) => item,
                Err(error) => {
                    self.error = format!("Some entries could not be read. {error}");
                    continue;
                }
            };
            let name = item.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = item.path();
            let source = if path.is_dir() {
                Source::Folder(path)
            } else if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("ron")) && path.is_file() {
                Source::File(path)
            } else {
                continue;
            };
            self.entries.push(Entry {
                name,
                source,
                self_playing: false,
                keys: false,
            });
        }
        self.entries
            .sort_by_cached_key(|e| (matches!(e.source, Source::File(_)), e.name.to_lowercase()));
    }

    /// Only entries on the current page can receive a press.
    pub(super) fn visible(&self) -> &[Entry] {
        let rest = &self.entries[self.first..];
        &rest[..PAGE.min(rest.len())]
    }

    /// Do not offer a page beyond the list or a folder above the root.
    pub(super) fn enabled(&self, command: Command) -> bool {
        match command {
            Show(_) => self.library,
            Up => {
                !self.library
                    && (self.directory.parent().is_some() || (cfg!(windows) && !self.directory.as_os_str().is_empty()))
            }
            Home => !self.library,
            Back => self.first != 0,
            Forward => self.first + PAGE < self.entries.len(),
            Close => true,
        }
    }

    /// Move to a visible entry or command, and repaint its focus ring.
    pub(super) fn focus_on(&mut self, target: usize) {
        self.focus = target;
        self.drawn = 0;
    }

    /// Find a row or button once. Motion and release never activate a second one.
    pub(super) fn press(&mut self, state: &Shared, x: i32, y: i32) -> Changes {
        let count = self.visible().len();
        let index = (0..count).find(|i| row(*i).contains(x, y)).or_else(|| {
            BUTTONS
                .iter()
                .position(|(r, cmd, _)| r.contains(x, y) && self.enabled(*cmd))
                .map(|i| i + count)
        });
        if let Some(i) = index {
            self.focus_on(i);
            self.choose(state)
        } else {
            Changes::default()
        }
    }

    /// Tab visits all rows and available commands. Arrows step through
    /// the sounds across pages. Home and End reach the limits of the list.
    pub(super) fn key(&mut self, state: &Shared, key: Key) -> Changes {
        self.drawn = 0;
        let count = self.visible().len();
        match key {
            Key::Cancel => self.open = false,
            Key::Next | Key::Previous => {
                let length = count + BUTTONS.len();
                let step = if key == Key::Next { 1 } else { length - 1 };
                loop {
                    self.focus = (self.focus + step) % length;
                    if self.focus < count || self.enabled(BUTTONS[self.focus - count].1) {
                        break;
                    }
                }
            }
            Key::Press => return self.choose(state),
            _ if count == 0 => {}
            _ => {
                let position = self.first + self.focus.min(count - 1);
                let last = self.entries.len() - 1;
                let index = match key {
                    Key::Up => position.saturating_sub(1),
                    Key::Down => (position + 1).min(last),
                    Key::Less => position.saturating_sub(ROWS),
                    Key::More => (position + ROWS).min(last),
                    Key::Minimum => 0,
                    _ => last,
                };
                let first = index / PAGE * PAGE;
                if self.first != first {
                    self.show_page(first);
                }
                self.focus = index % PAGE;
            }
        }
        Changes {
            handled: true,
            ..Changes::default()
        }
    }

    /// A failed open leaves both the previous graph and this list in place.
    fn choose(&mut self, state: &Shared) -> Changes {
        self.drawn = 0;
        self.error.clear();
        let mut reply = Changes {
            handled: true,
            ..Changes::default()
        };
        let count = self.visible().len();
        if self.focus >= count {
            let cmd = BUTTONS[self.focus - count].1;
            if self.enabled(cmd) {
                self.focus = 0;
                match cmd {
                    Show(filter) => self.select(filter),
                    Up => {
                        if !self.directory.pop() {
                            self.directory.clear();
                        }
                        self.scan();
                    }
                    Home => {
                        self.directory = home();
                        self.scan();
                    }
                    Back => self.show_page(self.first - PAGE),
                    Forward => self.show_page(self.first + PAGE),
                    Close => self.open = false,
                }
            }
            return reply;
        }
        let result = match &self.entries[self.first + self.focus].source {
            Source::BuiltIn(text) => state.install((*text).into(), None),
            Source::Folder(path) => {
                self.directory = path.clone();
                self.scan();
                return reply;
            }
            Source::File(path) => state.open_patch(path),
        };
        match result {
            Ok(()) => {
                reply.replaced = true;
                reply.wake = true;
                self.open = false;
            }
            Err(error) => self.error = error,
        }
        reply
    }

    /// An unchanged list costs no drawing or directory access on a timer tick.
    pub(super) fn pixels(&mut self, pixels: &mut Vec<u32>, density: i32) -> *const u32 {
        if self.drawn == density {
            return std::ptr::null();
        }
        self.drawn = density;
        pixels.resize((WIDTH * HEIGHT * density * density) as usize, 0);
        paint::draw_browser(pixels, self, density);
        pixels.as_ptr()
    }
}

/// A host may have no home directory. Keep a usable root in that case.
fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(|| PathBuf::from(std::path::MAIN_SEPARATOR_STR))
}
