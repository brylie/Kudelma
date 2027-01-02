//! Logical controls for a native accessibility client. Descriptions use
//! the last painted frame. Actions use the same controller as the mouse.
use super::browser::{BUTTONS, Browser, Command, PAGE, Source, row};
use super::*;

/// Order matches the private panel header. End terminates one page.
#[repr(u32)]
#[derive(PartialEq, Eq)]
enum Role {
    End,
    Text,
    Button,
    Switch,
    Dial,
    PianoKey,
    Filter,
}

/// A self-contained copy, valid even after the host calls back into the view.
#[repr(C)]
struct Element {
    value: f64,
    /// Nonzero for rows that belong to one browser listing.
    listing: u64,
    area: Rect,
    role: Role,
    enabled: bool,
    focused: bool,
    label: [u8; 512],
}

impl Element {
    /// Keep a trailing zero and never split a multi-byte character.
    fn new(area: Rect, role: Role, name: &str) -> Self {
        let mut label = [0; 512];
        let n = name.floor_char_boundary(label.len() - 1);
        label[..n].copy_from_slice(&name.as_bytes()[..n]);
        Self {
            value: 0.,
            listing: 0,
            area,
            role,
            enabled: true,
            focused: false,
            label,
        }
    }
}

impl Snapshot {
    /// A sound name and clock, the controls in Tab order, then A0 to C8.
    fn element(&self, index: usize) -> Option<Element> {
        if index == 0 {
            let name = format!("{}, {}", self.title(), self.status());
            return Some(Element::new(rect(20, 54, WIDTH - 40, 88), Role::Text, &name));
        }
        let target = index - 1;
        if let Some(&(area, control)) = CONTROLS.get(target) {
            let label = self.label(control);
            let (role, value) = match control {
                Control::Slider(id) => (Role::Dial, self.values[id]),
                Control::Bypass => (Role::Switch, self.values[BYPASS]),
                _ => (Role::Button, 0.),
            };
            let mut item = Element::new(area, role, label.unwrap_or("Unused"));
            item.enabled = label.is_some();
            item.focused = self.focus == Some(target);
            item.value = value;
            return Some(item);
        }
        let key = target - CONTROLS.len();
        let area = *KEYS.get(key)?;
        let mut item = Element::new(area, Role::PianoKey, &paint::note_name(FIRST + key));
        item.enabled = self.values[BYPASS] < 0.5;
        item.value = f64::from(self.held[key]);
        Some(item)
    }
}

impl Browser {
    /// Visible entries precede commands. A hidden filter and a missing
    /// previous or next page have no element and cannot receive focus.
    fn target(&self, order: usize) -> Option<usize> {
        let count = self.visible().len();
        if order < count {
            return Some(order);
        }
        BUTTONS
            .iter()
            .enumerate()
            .filter(|(_, (_, cmd, _))| self.enabled(*cmd))
            .nth(order - count)
            .map(|(i, _)| i + count)
    }

    /// The page description includes the current folder and any open error.
    fn element(&self, index: usize) -> Option<Element> {
        if index == 0 {
            let pages = self.entries.len().div_ceil(PAGE).max(1);
            let name = if self.library {
                format!("Patch library, {} sounds", self.entries.len())
            } else {
                format!("Open patch, {}", self.directory.display())
            };
            let text = format!("{name}, page {} of {pages}. {}", self.first / PAGE + 1, self.error);
            return Some(Element::new(rect(20, 14, 394, 58), Role::Text, text.trim_end()));
        }
        let target = self.target(index - 1)?;
        let mut item = if let Some(entry) = self.visible().get(target) {
            let kind = match entry.source {
                Source::Folder(_) => ", folder",
                Source::File(_) => ", patch",
                Source::BuiltIn(_) if entry.keys && entry.self_playing => ", keys and auto",
                Source::BuiltIn(_) if entry.keys => ", keys",
                Source::BuiltIn(_) if entry.self_playing => ", auto",
                _ => "",
            };
            let mut item = Element::new(row(target), Role::Button, &format!("{}{kind}", entry.name));
            item.listing = self.listing;
            item
        } else {
            let (area, cmd, label) = BUTTONS[target - self.visible().len()];
            let radio = matches!(cmd, Command::Show(_));
            let mut button = Element::new(area, if radio { Role::Filter } else { Role::Button }, label);
            button.value = f64::from(cmd == Command::Show(self.filter));
            button
        };
        item.focused = target == self.focus;
        Some(item)
    }
}

/// A host reads one element at a time without retaining a Rust reference.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_element(panel: &Panel, index: u32) -> Element {
    let item = if panel.browser.active() {
        panel.browser.element(index as usize)
    } else {
        panel.drawn.as_ref().and_then(|frame| frame.element(index as usize))
    };
    item.unwrap_or_else(|| Element::new(rect(0, 0, 0, 0), Role::End, ""))
}

const FOCUS: u32 = 0;
const PRESS: u32 = 1;
const INCREMENT: u32 = 2;
const DECREMENT: u32 = 3;
const SET: u32 = 4;

/// A dial edit is a complete host gesture. The native view pairs a piano
/// key press with a short timed release, or releases it at once on blur.
// SAFETY: this symbol is unique to the private Kudelma bridge ABI.
#[unsafe(no_mangle)]
extern "C" fn kp_panel_action(panel: &mut Panel, state: &Shared, index: u32, action: u32, value: f64) -> Changes {
    let mut reply = Changes::default();
    if index == 0 || !matches!(panel.contact, Contact::Idle) {
        return reply;
    }
    let i = index as usize - 1;
    if panel.browser.active() {
        let Some(target) = panel.browser.target(i) else {
            return reply;
        };
        if matches!(action, FOCUS | PRESS) {
            panel.browser.focus_on(target);
            if action == PRESS {
                return panel.browser.key(state, Key::Press);
            }
            reply.handled = true;
        }
    } else if let Some(&(_, control)) = CONTROLS.get(i) {
        if let Control::Slider(id) = control
            && initial(state, id).is_none()
        {
            return reply;
        }
        panel.focus = Some(i);
        panel.focused = true;
        match (control, action) {
            (_, FOCUS) => reply.handled = true,
            (_, PRESS) => reply.activate(panel, state, control, Key::Press, false),
            (Control::Slider(_), INCREMENT) => reply.activate(panel, state, control, Key::More, false),
            (Control::Slider(_), DECREMENT) => reply.activate(panel, state, control, Key::Less, false),
            (Control::Slider(id), SET) if value.is_finite() => {
                reply.click(id, value.clamp(0., 1.));
                reply.handled = true;
            }
            _ => {}
        }
    } else if let Some(area) = KEYS.get(i - CONTROLS.len())
        && action == PRESS
        && state.get(BYPASS) < 0.5
    {
        panel.contact = Contact::Keys(None);
        panel.play(state, area.x + area.w / 2, area.y + area.h * 3 / 4, &mut reply);
        reply.handled = true;
    }
    reply
}

#[cfg(test)]
mod tests;
