//! The native editors share one Rust controller and pixel surface.
//! Input returns complete edits before the window calls back into the host.
//! No host call can re-enter a live mutable borrow of the panel.
use crate::{
    FIRST, VOICES,
    parameter::{Key, kp_drag},
    state::*,
};
use layout::*;

#[cfg(all(feature = "patch-player", any(test, target_os = "macos")))]
mod accessibility;
#[cfg(feature = "patch-player")]
mod browser;
mod layout;
mod paint;
#[cfg(all(test, feature = "patch-player"))]
mod player_tests;
#[cfg(all(test, not(feature = "patch-player")))]
mod tests;

/// One host edit. A toggle carries begin, value and end together.
#[derive(Clone, Copy, Default)]
#[repr(C)]
struct Edit {
    value: f64,
    id: u32,
    begin: bool,
    change: bool,
    end: bool,
}

/// An interrupted drag followed by Reset is the largest possible response.
#[derive(Default)]
#[repr(C)]
struct Changes {
    len: u32,
    wake: bool,
    handled: bool,
    replaced: bool,
    edits: [Edit; COUNT],
}

impl Changes {
    /// A drag can start or end without reporting a new value.
    fn push(&mut self, id: usize, begin: bool, value: Option<f64>, end: bool) {
        self.edits[self.len as usize] = Edit {
            value: value.unwrap_or_default(),
            id: id as u32,
            begin,
            change: value.is_some(),
            end,
        };
        self.len += 1;
    }

    /// The host sees an entire automation gesture for each discrete change.
    fn click(&mut self, id: usize, value: f64) {
        self.push(id, true, Some(value), true);
    }

    /// Both mouse presses and keyboard actions reach the same controls.
    fn activate(&mut self, panel: &mut Panel, state: &Shared, control: Control, key: Key, fine: bool) {
        #[cfg(not(feature = "patch-player"))]
        let _ = panel;
        self.handled = true;
        match control {
            Control::Slider(id) => {
                if let Some(start) = initial(state, id) {
                    let v = if key == Key::Press && !horizontal(id) {
                        start
                    } else {
                        key.value(id, state.get(id), fine)
                    };
                    self.click(id, v);
                } else {
                    self.handled = false;
                }
            }
            _ if key != Key::Press => self.handled = false,
            #[cfg(feature = "patch-player")]
            Control::Library | Control::Open => {
                panel.browser.open(matches!(control, Control::Library));
                panel.drawn = None;
            }
            #[cfg(not(feature = "patch-player"))]
            Control::Select(id, second, _) => self.click(id, f64::from(second)),
            Control::Bypass => self.click(BYPASS, f64::from(state.get(BYPASS) < 0.5)),
            Control::Silence => {
                state.silence();
                self.wake = true;
            }
            Control::Reset => {
                for (_, target) in CONTROLS {
                    if let Control::Slider(id) = target
                        && let Some(start) = initial(state, id)
                    {
                        self.click(id, start);
                    }
                }
            }
        }
    }
}

/// Unused macro slots do not send gestures or changes.
fn initial(state: &Shared, id: usize) -> Option<f64> {
    #[cfg(feature = "patch-player")]
    {
        let details = state.session.details()?;
        (id == LEVEL || id < details.labels.len()).then_some(details.defaults[id])
    }
    #[cfg(not(feature = "patch-player"))]
    {
        let _ = state;
        Some(DEFAULT[id])
    }
}

/// A label click never acquires the track's drag state.
#[derive(Default)]
enum Contact {
    #[default]
    Idle,
    Keys(Option<usize>),
    Drag {
        id: usize,
        x: i32,
        y: i32,
        value: f64,
    },
}

/// Only visible changes require a repaint. A held key has one pressed colour.
#[derive(PartialEq)]
struct Snapshot {
    #[cfg(feature = "patch-player")]
    details: Option<std::sync::Arc<crate::player::Details>>,
    #[cfg(feature = "patch-player")]
    clock: (u32, bool, bool),
    values: Params,
    held: [bool; VOICES],
    pedals: [f32; 3],
    focus: Option<usize>,
    density: i32,
}

/// One editor attachment. All calls and all pixel reads occur on the host UI thread.
#[derive(Default)]
struct Panel {
    #[cfg(feature = "patch-player")]
    browser: browser::Browser,
    contact: Contact,
    focused: bool,
    focus: Option<usize>,
    drawn: Option<Snapshot>,
    pixels: Vec<u32>,
}

/// Convert only the track position to pedal travel.
fn pedal(x: i32) -> f64 {
    ((f64::from(x) - f64::from(PEDAL_START)) / f64::from(TRAVEL)).clamp(0., 1.)
}

impl Panel {
    /// Honour the black key on an overlap. Lift the old key before playing the next.
    fn play(&mut self, state: &Shared, x: i32, y: i32, response: &mut Changes) {
        let Contact::Keys(held) = &mut self.contact else { return };
        let hit = if state.get(BYPASS) < 0.5 {
            KEYS.iter()
                .enumerate()
                .filter(|(_, area)| area.contains(x, y))
                .map(|(i, _)| i)
                .max_by_key(|i| black(FIRST + i))
        } else {
            None
        };
        if *held == hit {
            return;
        }
        if let Some(old) = *held {
            state.audition(FIRST + old, 0.);
        }
        *held = hit;
        if let Some(i) = hit {
            let velocity = 0.17 + 0.82 * (y - KEY_TOP) as f32 / KEYS[i].h as f32;
            state.audition(FIRST + i, velocity);
        }
        response.wake = true;
    }

    /// End an active gesture exactly once, including on focus loss and closure.
    fn release(&mut self, state: &Shared) -> Changes {
        let mut reply = Changes::default();
        match std::mem::take(&mut self.contact) {
            Contact::Drag { id, .. } => reply.push(id, false, None, true),
            Contact::Keys(Some(old)) => {
                state.audition(FIRST + old, 0.);
                reply.wake = true;
            }
            _ => {}
        }
        reply
    }

    /// Hiding the ring on blur preserves the control for focus re-entry.
    fn enter(&mut self, direction: i32) {
        self.focused = true;
        if direction != 0 {
            self.focus = Some(if direction < 0 { CONTROLS.len() - 1 } else { 0 });
        }
    }

    /// Give Escape back to the host outside a list. Let Tab move out of
    /// the editor at the first and last controls.
    fn boundary(&self, key: Key) -> bool {
        #[cfg(feature = "patch-player")]
        if self.browser.active() {
            return false;
        }
        key == Key::Cancel
            || self.focused
                && matches!(self.contact, Contact::Idle)
                && ((key == Key::Previous && self.focus == Some(0))
                    || (key == Key::Next && self.focus == Some(CONTROLS.len() - 1)))
    }
}

/// Attach a fresh controller on the host UI thread.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_new() -> *mut Panel {
    Box::into_raw(Box::new(Panel::default()))
}

/// The native owner has released any active gesture and finished reading the pixels.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
unsafe extern "C" fn kp_panel_delete(panel: *mut Panel) {
    // SAFETY: the owner returns the unique result of kp_panel_new exactly once.
    unsafe { drop(Box::from_raw(panel)) }
}

/// Route one pointer press. A label press ends here, before any move events arrive.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_press(panel: &mut Panel, state: &Shared, x: i32, y: i32, twice: bool) -> Changes {
    let mut reply = panel.release(state);
    panel.focused = true;
    #[cfg(feature = "patch-player")]
    if panel.browser.active() {
        return panel.browser.press(state, x, y);
    }
    panel.focus = CONTROLS.iter().position(|(area, _)| area.contains(x, y));
    if let Some(i) = panel.focus {
        let (area, control) = CONTROLS[i];
        if let Control::Slider(id) = control {
            let track = horizontal(id);
            let Some(start) = initial(state, id) else { return reply };
            if twice {
                reply.click(id, start);
            } else if track && y < area.y + 24 {
                reply.activate(panel, state, control, Key::Press, false);
            } else {
                panel.contact = Contact::Drag {
                    id,
                    x,
                    y,
                    value: state.get(id),
                };
                reply.push(id, true, track.then(|| pedal(x)), false);
            }
        } else {
            reply.activate(panel, state, control, Key::Press, false);
        }
    } else if (KEY_TOP..KEY_TOP + KEY_HEIGHT).contains(&y) {
        panel.contact = Contact::Keys(None);
        panel.play(state, x, y, &mut reply);
    }
    reply
}

/// Continue a real drag or a glissando. Stray move events are harmless.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_move(panel: &mut Panel, state: &Shared, x: i32, y: i32, fine: bool) -> Changes {
    let mut reply = Changes::default();
    match panel.contact {
        Contact::Idle => {}
        Contact::Keys(_) => panel.play(state, x, y, &mut reply),
        Contact::Drag {
            id,
            x: last_x,
            y: last_y,
            value,
        } => {
            let value = if horizontal(id) {
                pedal(x)
            } else {
                kp_drag(
                    value,
                    f64::from(x) - f64::from(last_x),
                    f64::from(last_y) - f64::from(y),
                    fine,
                )
            };
            panel.contact = Contact::Drag { id, x, y, value };
            reply.push(id, false, Some(value), false);
        }
    }
    reply
}

/// A blur releases the pointer and clears the focus ring.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_release(panel: &mut Panel, state: &Shared, blur: bool) -> Changes {
    if blur {
        panel.focused = false;
    }
    panel.release(state)
}

/// Restore the previous focus or enter from one end of the editor.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_enter(panel: &mut Panel, direction: i32) {
    panel.enter(direction);
}

/// Let a native window negotiate focus traversal with the host.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_boundary(panel: &Panel, code: u32) -> bool {
    Key::decode(code).is_some_and(|key| panel.boundary(key))
}

/// Do not steal a key during a pointer gesture or outside an active control.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_key(panel: &mut Panel, state: &Shared, code: u32, fine: bool) -> Changes {
    let mut reply = Changes::default();
    let Some(key) = Key::decode(code) else { return reply };
    if !matches!(panel.contact, Contact::Idle) || panel.boundary(key) {
        return reply;
    }
    #[cfg(feature = "patch-player")]
    if panel.browser.active() {
        return panel.browser.key(state, key);
    }
    let focus = panel.focus.filter(|_| panel.focused);
    if matches!(key, Key::Next | Key::Previous) {
        let step = if key == Key::Next { 1 } else { -1 };
        if let Some(i) = focus {
            panel.focus = Some(i.wrapping_add_signed(step));
        } else {
            panel.enter(step as i32);
        }
        reply.handled = true;
    } else if let Some(i) = focus {
        reply.activate(panel, state, CONTROLS[i].1, key, fine);
    }
    reply
}

/// Publish a top-down pixel buffer only when something visible has changed.
/// It remains valid until the next refresh or the destruction of this panel.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_pixels(panel: &mut Panel, state: &Shared, density: i32) -> *const u32 {
    if !matches!(density, 1 | 2) {
        return std::ptr::null();
    }
    #[cfg(feature = "patch-player")]
    if panel.browser.active() {
        return panel.browser.pixels(&mut panel.pixels, density);
    }
    let next = Snapshot {
        #[cfg(feature = "patch-player")]
        details: state.session.details(),
        #[cfg(feature = "patch-player")]
        clock: state.session.clock(),
        values: std::array::from_fn(|i| state.get(i)),
        held: std::array::from_fn(|i| state.held(FIRST + i) > 0.),
        pedals: std::array::from_fn(|i| state.pedal(i)),
        focus: panel.focus.filter(|_| panel.focused),
        density,
    };
    if panel.drawn.as_ref() == Some(&next) {
        return std::ptr::null();
    }
    panel.pixels.resize((WIDTH * HEIGHT * density * density) as usize, 0);
    paint::draw(&mut panel.pixels, &next);
    panel.drawn = Some(next);
    panel.pixels.as_ptr()
}
