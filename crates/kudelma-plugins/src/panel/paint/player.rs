//! Patch names and macro labels come from the patch. Measure each name
//! before painting so it never overwrites a neighbouring control.
use super::super::browser::{BUTTONS, Browser, Command, PAGE, Source, row};
use super::*;

const TEAL: Color = 0x7edacc;

impl Snapshot {
    /// The patch name before shortening it to fit the picture.
    pub(in crate::panel) fn title(&self) -> &str {
        self.details.as_ref().map_or("Kudelma", |d| d.title.as_str())
    }

    /// Keep the spoken details and the clock on the panel in step.
    pub(in crate::panel) fn status(&self) -> String {
        let modules = self.details.as_ref().map_or(0, |d| d.modules);
        let macros = self.details.as_ref().map_or(0, |d| d.labels.len());
        let (tempo, playing, hosted) = self.clock;
        let mut status = format!("{modules} modules    /    {macros} controls");
        if tempo != 0 {
            let clock = if hosted { "Host" } else { "Patch" };
            let state = if playing { "Playing" } else { "Stopped" };
            let _ = write!(
                status,
                "    /    {clock}   {} BPM    /    {state}",
                f64::from(tempo) / 10.
            );
        }
        status
    }

    /// Names on the panel and in the host accessibility tree agree.
    pub(in crate::panel) fn label(&self, control: Control) -> Option<&str> {
        match control {
            Control::Library => Some("Library"),
            Control::Open => Some("Open file"),
            Control::Reset => Some("Reset"),
            Control::Silence => Some("Silence"),
            Control::Bypass => Some("Bypass"),
            Control::Slider(LEVEL) => Some("Level"),
            Control::Slider(id) => self.details.as_ref()?.labels.get(id).map(String::as_str),
        }
    }
}

impl Painter<'_> {
    /// Stop measuring at the right edge, even for an unusually long label.
    fn fitted<'a>(&self, label: &'a str, face: Face, width: i32) -> std::borrow::Cow<'a, str> {
        let limit = (width * self.scale) as f32;
        let dots = self.glyph(face, '.').5 * 3.;
        let mut length = 0.;
        let mut cut = 0;
        for (i, ch) in label.char_indices() {
            length += self.glyph(face, ch).5;
            if length > limit {
                return format!("{}...", label[..cut].trim_end()).into();
            }
            if length + dots <= limit {
                cut = i + ch.len_utf8();
            }
        }
        label.into()
    }

    /// Interleaved bands pick up the gold and green of the controls.
    /// Their phase comes from the chosen patch, independent of audio.
    fn ribbon(&mut self, seed: usize) {
        let s = self.scale;
        let phase = (seed % 47) as f64 * 0.06;
        for line in 0..27 {
            let strand = f64::from(line) / 26.;
            let color = mix(TEAL, GOLD, strand);
            for px in 336 * s..WIDTH * s {
                let x = f64::from(px) / f64::from(s);
                let u = (x - 336.) / 496.;
                let fade = (u * 4. - 0.28).clamp(0., 1.);
                let wave = 22. * (u * 10.1 + strand * 2.8 + phase).sin() + 12. * (u * 16. - strand * 3.).sin();
                let y = (104. + fade * (wave + (strand - 0.5) * 31.)) * f64::from(s);
                let intensity = if line % 13 == 0 { 0.98 } else { 0.38 };
                let centre_y = y.floor() as i32;
                for py in centre_y - s..=centre_y + s {
                    let alpha = (0.44 * f64::from(s) + 0.5 - (f64::from(py) - y).abs()).clamp(0., 1.);
                    self.dot(px, py, color, intensity * fade * alpha);
                }
            }
        }
    }

    /// Show the active clock. Before the first buffer the host has
    /// provided no timing information, so omit the tempo.
    fn header(&mut self, frame: &Snapshot) {
        let name = frame.title();
        let modules = frame.details.as_ref().map_or(0, |d| d.modules);
        self.fill(rect(0, 0, WIDTH, HERO), 0x0d1a1d, 0x193437, 0, 1.);
        self.ribbon(modules + name.len());
        self.mark();
        self.text("Kudelma", 65, 37, Brand, IVORY, false);
        self.text("PATCH PLAYER", 163, 36, Small, TEAL, false);
        let face = if matches!(self.fitted(name, Title, 365), std::borrow::Cow::Borrowed(_)) {
            Title
        } else {
            Brand
        };
        self.text(&self.fitted(name, face, 365), 25, 96, face, IVORY, false);
        self.text(&frame.status(), 27, 131, Small, GREY, false);
    }

    /// Dim unbound slots. Level stays in the same position for every sound.
    fn player_controls(&mut self, frame: &Snapshot) {
        self.fill(rect(0, HERO, WIDTH, 130), 0x242d2d, 0x171f20, 0, 1.);
        self.fill(rect(0, HERO, WIDTH, 1), BRONZE, BRONZE, 0, 1.);
        self.fill(rect(731, 178, 1, 92), RAIL, RAIL, 0, 1.);
        for (i, (r, control)) in CONTROLS.into_iter().enumerate() {
            let focused = frame.focus == Some(i);
            let label = frame.label(control);
            match control {
                Control::Slider(id) => {
                    let x = r.x + r.w / 2;
                    if let Some(name) = label {
                        let value = frame.values[id];
                        self.dial(x, 208, value, focused);
                        self.text(
                            &format!("{}%", (100. * value).round() as i32),
                            x,
                            248,
                            Small,
                            GOLD,
                            true,
                        );
                        self.text(&self.fitted(name, Normal, r.w - 6), x, 267, Normal, IVORY, true);
                    } else {
                        let edge = if focused { IVORY } else { RAIL };
                        self.fill(rect(x - 25, 183, 50, 50), edge, edge, 25, 1.);
                        self.fill(rect(x - 24, 184, 48, 48), 0x1e2929, 0x202929, 24, 1.);
                        self.text(&format!("{}", id + 1), x, 213, Normal, GREY, true);
                        self.text("Unused", x, 267, Small, GREY, true);
                    }
                }
                _ => {
                    let active = matches!(control, Control::Library)
                        || matches!(control, Control::Bypass) && frame.values[BYPASS] >= 0.5;
                    self.button(r, label.unwrap_or_default(), active, focused);
                }
            }
        }
    }
}

/// The shared keyboard handles the same notes in both instruments.
pub(in crate::panel) fn draw(pixels: &mut [Color], frame: &Snapshot) {
    let mut p = Painter {
        pixels,
        scale: frame.density,
    };
    p.header(frame);
    p.player_controls(frame);
    p.keyboard(frame);
    p.status(frame);
}

/// One page of sounds, with a persistent escape route on an empty folder.
pub(in crate::panel) fn draw_browser(pixels: &mut [Color], list: &Browser, scale: i32) {
    let mut p = Painter { pixels, scale };
    p.fill(rect(0, 0, WIDTH, HEIGHT), 0x0e1e20, 0x172326, 0, 1.);
    p.mark();
    p.text(
        if list.library { "Patch library" } else { "Open patch" },
        65,
        37,
        Brand,
        IVORY,
        false,
    );
    let total = list.entries.len();
    let pages = total.div_ceil(PAGE).max(1);
    let page = format!("Page {} of {pages}", list.first / PAGE + 1);
    p.text(&page, 246, 36, Small, GOLD, false);
    let caption = if list.library {
        format!("{total} sounds   /   Kudelma contributors   /   CC0-1.0")
    } else {
        list.directory.to_string_lossy().into_owned()
    };
    p.text(&p.fitted(&caption, Small, WIDTH - 48), 23, 65, Small, GREY, false);
    if total == 0 {
        p.text("No visible folders or .ron files", WIDTH / 2, 231, Normal, GREY, true);
    }
    for (i, entry) in list.visible().iter().enumerate() {
        let r = row(i);
        let selected = i == list.focus;
        let edge = if selected { GOLD } else { 0x2d4344 };
        let face = if selected { 0x38352c } else { 0x1b2c2e };
        p.fill(r, edge, edge, 6, 1.);
        p.fill(rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2), face, face, 5, 1.);
        let tag = match entry.source {
            Source::BuiltIn(_) if entry.self_playing && entry.keys => "BOTH",
            Source::BuiltIn(_) if entry.self_playing => "AUTO",
            Source::BuiltIn(_) if entry.keys => "KEYS",
            Source::BuiltIn(_) => "",
            Source::Folder(_) => "FOLDER",
            Source::File(_) => "RON",
        };
        let width = if tag.is_empty() { r.w - 28 } else { r.w - 86 };
        p.text(
            &p.fitted(&entry.name, Normal, width),
            r.x + 13,
            r.y + 23,
            Normal,
            if selected { GOLD } else { IVORY },
            false,
        );
        p.text(tag, r.x + r.w - 36, r.y + 22, Tiny, TEAL, true);
    }
    for (index, (area, cmd, label)) in BUTTONS.into_iter().enumerate() {
        if list.enabled(cmd) {
            let active = cmd == Command::Show(list.filter);
            p.button(area, label, active, list.focus == list.visible().len() + index);
        }
    }
    if list.error.is_empty() {
        p.text(
            "Select to open   /   Arrows to browse   /   Enter to load   /   Esc to close",
            22,
            434,
            Small,
            GREY,
            false,
        );
    } else {
        p.text(&p.fitted(&list.error, Small, 565), 22, 434, Small, GOLD, false);
    }
}
