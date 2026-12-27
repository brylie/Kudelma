//! A patch's canvas far out (zoom.md): a tile is its icon and its name, and
//! farther out its icon alone, in its own place.
//!
//! Nothing moves. The step follows from the zoom alone (`detail`), so what
//! is kept here is only what the change takes: the part that had the keys,
//! which has them again on the way in. A header's name is worked out here
//! too, since it keeps its size on screen while its tile gets smaller.

use super::*;
use kudelma_style::text::text_width;
use kudelma_ui::paint::{Align, IconRun, Quad, TextPainter, TextRun, TextStyle, VectorIcon, Vertical, Weight};

/// The most lines a far tile's name takes (zoom.md, rule 9).
const NAME_LINES: usize = 3;

/// What one tile shows far out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FarTile {
    /// Its module's name alone, with no number.
    pub name: String,
    /// The choice that picks its icon, such as "Saw".
    pub choice: Option<&'static str>,
    /// The choice that modulation holds now, where it is another one.
    pub live: Option<&'static str>,
    /// Its module's own icon. `None` for a tile with none, such as an empty
    /// slot.
    pub icon: Option<kudelma_style::Icon>,
}

impl FarTile {
    /// `name` with the choice its icon shows: "Oscillator (Saw)", and
    /// "Oscillator (Saw, now Sine)" while modulation holds another one
    /// (zoom.md, rule 22).
    pub fn with_choice(&self, name: &str) -> String {
        match (self.choice, self.live.filter(|&live| self.choice != Some(live))) {
            (Some(choice), Some(live)) => format!("{name} ({choice}, now {live})"),
            (Some(choice), None) => format!("{name} ({choice})"),
            (None, _) => name.to_owned(),
        }
    }
}

/// What the tiles of the level on screen show far out.
#[derive(Debug, Clone, Default)]
pub struct FarTiles {
    /// Moves when a tile's entry changes, so the canvas draws again.
    pub key: u64,
    /// Each tile, by its module's ID.
    pub tiles: std::collections::BTreeMap<u32, FarTile>,
}

/// The canvas in the far steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FarView {
    /// The control that had the keys on the way out.
    returns: Option<(u32, usize)>,
}

/// Where a far tile's icon and name stand on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct FarPlace {
    /// The module.
    pub module: u32,
    /// The icon's square. `None` for a tile with no icon.
    pub icon: Option<Rect>,
    /// The size of the name's text.
    pub size: f32,
    /// The name's lines. Empty where names are left out.
    pub lines: Vec<String>,
    /// The room the name's lines take.
    pub name: Rect,
    /// True where the name stands under its tile, on a box of its own.
    pub under: bool,
}

/// A header's name as it is drawn at one zoom.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct HeaderName<'a> {
    /// The words, cut only where they are cut at 100% too.
    pub text: Cow<'a, str>,
    /// Their size on screen.
    pub size: f32,
    /// Their room on screen.
    pub width: f32,
    /// How far they start from the tile's left edge, in world units.
    pub start: f32,
    /// True while the header's icon has its room.
    pub icon: bool,
    /// True while POLY has its room.
    pub badge: bool,
}

impl CanvasModel<'_> {
    /// True for a canvas with far steps: a patch's, and not a panel's or a
    /// larger view's (zoom.md, rule 24).
    pub(super) fn has_far(&self) -> bool {
        !self.is_panel() && !self.larger
    }

    /// True while the canvas is at a far step.
    pub(super) fn is_far(&self, state: &CanvasInput) -> bool {
        self.steps(state).zoom == Detail::Far
    }

    /// Notes that the zoom passed the far edge, either way (zoom.md, rules
    /// 20 and 21). On the way out what is held is let go, and the tile takes
    /// the keys from its part; on the way in the part has them again.
    pub(super) fn follow_far(&self, state: &mut CanvasInput, out: &mut Reaction) {
        match (self.is_far(state), state.far) {
            (true, None) => {
                self.release_pointer_hold(state, out);
                self.release_every_key_hold(state, out);
                // A drag of the view or of a selection box goes on.
                if !matches!(
                    state.interaction,
                    Interaction::Panning { .. } | Interaction::Selecting { .. }
                ) {
                    self.end_gestures(state, out);
                    state.interaction = Interaction::Idle;
                }
                self.end_edit_group(out, false);
                state.far = Some(FarView { returns: None });
                self.keep_focus_on_tiles(state, out);
                out.emit(CanvasEvent::Far(true));
                out.redraw();
            }
            // A focus request can reach a control that is not drawn.
            (true, Some(_)) => self.keep_focus_on_tiles(state, out),
            (false, Some(far)) => {
                state.far = None;
                if let Some((module, widget)) = far.returns
                    && state.focus.control().is_none()
                    && self.focused_tile.is_none_or(|tile| tile == module)
                    && self.selection.iter().all(|&selected| selected == module)
                {
                    state.focus.set(module, widget, true);
                }
                out.emit(CanvasEvent::Far(false));
                out.redraw();
            }
            (false, None) => {}
        }
    }

    /// Moves the keys from a control, which a far tile does not draw, to its
    /// tile, and keeps the control for the way in.
    fn keep_focus_on_tiles(&self, state: &mut CanvasInput, out: &mut Reaction) {
        let Some(held) = state.focus.control() else { return };
        if let Some(far) = state.far.as_mut() {
            far.returns = Some(held);
        }
        out.emit(CanvasEvent::SelectByKey(held.0));
        state.focus.clear();
        out.redraw();
    }

    /// Enter on a far tile, which goes to its module. Returns false for
    /// every other key, which does what it does on working tiles.
    pub(super) fn far_key(
        &self,
        state: &mut CanvasInput,
        event: Option<&Event>,
        bounds: Rect,
        out: &mut Reaction,
    ) -> bool {
        let Some(Event::Key(KeyEvent::Pressed {
            key: Key::Enter,
            modifiers: Modifiers::NONE,
            ..
        })) = event
        else {
            return false;
        };
        let mut selected = self.selection.iter();
        let (Some(&module), None) = (selected.next(), selected.next()) else {
            return false;
        };
        if !self.is_far(state) || self.scene.module(module).is_none() {
            return false;
        }
        self.go_to_tile(state, module, true, bounds, out);
        out.take();
        true
    }

    /// Shows `module` close up, at the zoom a patch opens at, selected and in
    /// view (zoom.md, rule 17). With `keys` its first control has the keys.
    pub(super) fn go_to_tile(
        &self,
        state: &mut CanvasInput,
        module: u32,
        keys: bool,
        bounds: Rect,
        out: &mut Reaction,
    ) {
        let Some(tile) = self.scene.module(module) else { return };
        out.emit(CanvasEvent::SelectByKey(module));
        let area = tile.bounds();
        let middle = state.camera.to_screen(area.center());
        state.camera.zoom_to(middle, crate::DEFAULT_ZOOM);
        let view = Rect::new(Point::ORIGIN, bounds.size());
        if let Some(camera) = reveal_clear_of(state.camera, area, area, view, self.map_in_view(state.camera, bounds)) {
            state.camera = camera;
        }
        if let Some(far) = state.far.as_mut() {
            // The part that had the keys has them again only on its own tile.
            far.returns = far.returns.filter(|held| held.0 == module && !keys);
        }
        if keys && let Some(&first) = super::panel_input::focusable(&tile.panel).first() {
            state.focus.set(module, first, true);
        }
        out.emit(CanvasEvent::Camera(state.camera));
        out.redraw();
    }

    /// F or Home: the whole patch in view, or, where the view is still the
    /// one the last F gave, the view from before it (zoom.md, rule 4).
    pub(super) fn frame_or_go_back(&self, state: &mut CanvasInput, size: Size) {
        if let Some((before, shown)) = state.framed.take()
            && shown == state.camera
        {
            state.camera = before;
            return;
        }
        let Some(world) = self.scene.bounds() else { return };
        let before = state.camera;
        state.camera.frame(world, size);
        if state.camera != before {
            state.framed = Some((before, state.camera));
        }
    }

    /// What a point hits far out: a tile whole, and else a cable (zoom.md,
    /// rules 15 and 16).
    pub(super) fn far_hit(&self, state: &CanvasInput, world: Point) -> Hit {
        let tiles = self.scene.modules().iter().rev();
        if let Some(tile) = tiles.into_iter().find(|tile| tile.bounds().contains(world)) {
            return Hit::Module(tile.id);
        }
        let px = state.camera.zoom * self.display_scale;
        self.scene
            .cable_at(world, state.hit_radius() * 0.5, px, &self.style.canvas.cable)
            .map_or(Hit::Nothing, Hit::Cable)
    }

    /// The name of `module`'s header at `zoom`: at least `canvas.far.name` on
    /// screen while it fits. Where it does not, POLY leaves first, then the
    /// icon, and then the name gets smaller, down to the size the zoom gives
    /// it (zoom.md, rule 8).
    pub(super) fn header_name<'m>(&self, module: &'m crate::ModuleView, zoom: f32) -> HeaderName<'m> {
        let quantise = |size: f32| (size * 2.0).round() / 2.0;
        let scaled = quantise(tile_text::TITLE_SIZE * zoom);
        let pad = self.style.canvas.header_pad;
        let seen = zoom >= DARK.detail_zooms().icon;
        let icon = tile_text::header_icon(module, self.style)
            .filter(|_| seen)
            .map_or(0.0, |icon| icon.width + self.style.canvas.header_icon_gap);
        let whole = module.width() - 2.0 * pad;
        let poly = tile_text::header_badge(module, self.style);
        let size = scaled.max(self.style.canvas.far.name);
        let wide = text_width(&module.title, size) / zoom;
        let badge = poly > 0.0 && wide + poly <= whole - icon;
        let reserved = if badge { poly } else { 0.0 };
        // At the size the zoom gives, the icon keeps its room, as at 100%.
        let shown = icon > 0.0 && (size <= scaled || wide <= whole - icon);
        let start = if shown { icon } else { 0.0 };
        let width = (whole - start - reserved) * zoom;
        let least = scaled.min(size);
        let size = if text_width(&module.title, size) <= width {
            size
        } else {
            // Down to the half pixel under what fits.
            let fits = size * width / text_width(&module.title, size).max(1.0);
            ((fits * 2.0).floor() / 2.0).max(least)
        };
        HeaderName {
            text: crate::scene::fit_label(&module.title, width, size),
            size,
            width,
            start: pad + start,
            icon: shown,
            badge,
        }
    }

    /// Paints `item` as `name` has it, when it is the title of the header
    /// whose tile starts at `left`. True
    /// when nothing is left to paint of it: its title, or a badge that gave
    /// its room to the name (zoom.md, rule 8).
    pub(super) fn paint_header_name(
        &self,
        name: &HeaderName<'_>,
        item: &tile_text::TextItem<'_>,
        left: f32,
        to_screen: &impl Fn(Point) -> Point,
        clip: Rect,
        painter: &mut dyn TextPainter,
    ) -> bool {
        match item.kind {
            tile_text::TextKind::Title => {
                painter.text(&super::paint::one_line(
                    &name.text,
                    name.size,
                    name.width,
                    item.align,
                    to_screen(Point::new(left + name.start, item.anchor.y)),
                    self.style.surfaces.text,
                    clip,
                ));
                true
            }
            tile_text::TextKind::Badge => !name.badge,
            _ => false,
        }
    }

    /// Where `module`'s icon and name stand on screen, relative to the
    /// canvas's corner, at a far step (zoom.md, rules 9 to 11). `named` keeps
    /// the name under the edge where names leave.
    fn far_place(&self, camera: Camera, module: &crate::ModuleView, named: bool) -> FarPlace {
        let far = &self.style.canvas.far;
        let tile = Rect::new(camera.to_screen(module.position), module.bounds().size() * camera.zoom);
        let entry = self.far.and_then(|tiles| tiles.tiles.get(&module.id));
        let room = Size::new(
            (tile.width - 2.0 * far.pad).max(0.0),
            (tile.height - 2.0 * far.pad).max(0.0),
        );
        let icon = self.far_icon(module).is_some();
        let step = camera.zoom >= DARK.detail_zooms().names;
        let mut name = if named || step {
            let name = entry.map_or(module.title.as_str(), |tile| tile.name.as_str());
            FarName::new(name, room.width, far.name, far)
        } else {
            FarName::default()
        };
        // A narrow tile's icon is small with or without the name beside it.
        let least = far.icon_least.min(room.width);
        let shares = |name: &FarName| name.high + far.gap + least <= room.height;
        let mut inside = name.lines.is_empty() || (name.fits(room) && (!icon || shares(&name)));
        let mut has_icon = icon;
        // Where another tile has the place under this one, the name takes
        // its own tile, and gets as small as it must for its sides to keep
        // their margin. The icon leaves where the two have no room. In the
        // icon step the one name there is stands over what is under it.
        if !inside && step && self.meets_a_tile(camera, module.id, name.under(tile, far)) {
            name = name.shrunk(room, far);
            (has_icon, inside) = (icon && shares(&name), true);
        }
        let FarName {
            size,
            lines,
            wide,
            high,
        } = name;
        let gap = if has_icon && !lines.is_empty() { far.gap } else { 0.0 };
        let beside = far.icon.min(room.width).min(room.height - high - gap);
        let side = match (has_icon, inside) {
            (false, _) => 0.0,
            (true, true) => beside,
            (true, false) => far.icon.min(room.width).min(room.height),
        };
        let middle = tile.center();
        let top = if inside {
            middle.y - (side + gap + high) / 2.0
        } else {
            middle.y - side / 2.0
        };
        FarPlace {
            module: module.id,
            icon: has_icon.then(|| Rect::new(Point::new(middle.x - side / 2.0, top), Size::new(side, side))),
            lines,
            name: if inside {
                Rect::new(
                    Point::new(middle.x - wide / 2.0, top + side + gap),
                    Size::new(wide, high),
                )
            } else {
                under(tile, wide, high, far)
            },
            size,
            under: !inside,
        }
    }

    /// True when `rect` on screen meets the tile of another module than `own`.
    fn meets_a_tile(&self, camera: Camera, own: u32, rect: Rect) -> bool {
        let world = Rect::new(camera.to_world(rect.position()), rect.size() * (1.0 / camera.zoom));
        let mut others = self.scene.modules().iter().filter(|other| other.id != own);
        others.any(|other| other.bounds().intersects(world))
    }

    /// The icon `module` shows far out: its own, or where the app gave none,
    /// its header's.
    fn far_icon(&self, module: &crate::ModuleView) -> Option<kudelma_style::Icon> {
        match self.far.and_then(|tiles| tiles.tiles.get(&module.id)) {
            Some(tile) => tile.icon,
            None => module
                .choice_icon
                .or_else(|| module.icon.and_then(|name| self.style.icon(name))),
        }
    }

    /// Where every tile's icon and name stand at `camera`, for a check of
    /// how the names meet. Empty at a step that draws the tiles' parts.
    pub fn far_places(&self, camera: Camera) -> Vec<FarPlace> {
        if !self.has_far() || detail(camera.zoom) != Detail::Far {
            return Vec::new();
        }
        let modules = self.scene.modules().iter();
        modules.map(|module| self.far_place(camera, module, false)).collect()
    }

    /// Paints the icons and the names of the far steps.
    pub(super) fn paint_far(&self, state: &CanvasInput, bounds: Rect, painter: &mut dyn TextPainter) {
        let camera = state.camera;
        let visible = camera.visible(bounds.size());
        let far = &self.style.canvas.far;
        for module in self.scene.modules() {
            let tile = module.bounds();
            // A name can stand under its tile, and be wider than it, so a
            // tile just out of view may still have words in it. No name is
            // wider than it is on one line.
            let entry = self.far.and_then(|tiles| tiles.tiles.get(&module.id));
            let name = entry.map_or(module.title.as_str(), |tile| tile.name.as_str());
            let pad = far.box_pad / camera.zoom;
            let wide = text_width(name, far.name) / camera.zoom + 2.0 * pad;
            let side = ((wide - tile.width) / 2.0).max(0.0);
            let below = NAME_LINES as f32 * far.name_line / camera.zoom + pad;
            let seen = Rect::new(
                tile.position() - Vector::new(side, 0.0),
                Size::new(tile.width + 2.0 * side, tile.height + below),
            );
            if !seen.intersects(visible) {
                continue;
            }
            let focused = self.focused_tile == Some(module.id);
            let place = self.far_place(camera, module, focused);
            if let (Some(rect), Some((stroke, fill))) = (place.icon, self.far_icon(module)) {
                painter.icon(&IconRun {
                    icon: VectorIcon { stroke, fill },
                    grid: kudelma_style::Icons::GRID,
                    rect: moved(rect, bounds),
                    stroke: (far.icon_stroke * rect.width / far.icon).max(self.style.icons.stroke),
                    colour: self.style.icons.colour,
                    clip: bounds,
                });
            }
            self.paint_far_name(&place, bounds, painter);
        }
        self.paint_far_hover(state, bounds, painter);
    }

    /// Paints one far tile's name, on a box in the canvas colour where it
    /// stands under its tile.
    fn paint_far_name(&self, place: &FarPlace, bounds: Rect, painter: &mut dyn TextPainter) {
        let far = &self.style.canvas.far;
        let name = moved(place.name, bounds);
        if place.under && !place.lines.is_empty() {
            let pad = far.box_pad;
            let rect = Rect::new(
                Point::new(name.x - pad, name.y),
                Size::new(name.width + 2.0 * pad, name.height),
            );
            painter.quad(Quad::filled(rect, self.style.surfaces.canvas, far.box_radius));
        }
        let line_high = far.name_line * place.size / far.name;
        for (at, line) in place.lines.iter().enumerate() {
            painter.text(&TextRun {
                text: line,
                anchor: Point::new(name.center().x, name.y + (at as f32 + 0.5) * line_high),
                bounds: Size::new(name.width.ceil() + place.size, line_high),
                align: Align::Center,
                vertical: Vertical::Center,
                style: TextStyle {
                    size: place.size,
                    line_height: far.name_line / far.name,
                    weight: Weight::Regular,
                },
                wrap: false,
                colour: self.style.surfaces.text,
                clip: bounds,
            });
        }
    }

    /// Paints the whole name of the tile under the pointer, with its choice,
    /// above the tile: where names are left out or this one is cut, and
    /// where the choice says more than the name (zoom.md, rules 9, 10, and 22).
    fn paint_far_hover(&self, state: &CanvasInput, bounds: Rect, painter: &mut dyn TextPainter) {
        let pointed = match state.hover {
            Some(Hit::Module(module)) if matches!(state.interaction, Interaction::Idle) => Some(module),
            _ => None,
        };
        let shown = pointed.or(self.focused_tile);
        let Some(tile) = shown.and_then(|module| self.scene.module(module)) else {
            return;
        };
        let entry = self.far.and_then(|tiles| tiles.tiles.get(&tile.id));
        let named = state.camera.zoom >= DARK.detail_zooms().names || pointed.is_none();
        let cut = || {
            let place = self.far_place(state.camera, tile, pointed.is_none());
            place.lines.iter().any(|line| line.ends_with('…'))
        };
        if named && entry.is_none_or(|entry| entry.choice.is_none()) && !cut() {
            return;
        }
        let words = entry.map_or_else(|| tile.title.clone(), |entry| entry.with_choice(&entry.name));
        let hover = &self.style.canvas.hover;
        let style = TextStyle {
            size: hover.text,
            line_height: self.style.type_scale.line_height,
            weight: Weight::Regular,
        };
        let measured = painter.measure(&words, style, None);
        let size = Size::new(
            measured.width.ceil() + 2.0 * hover.padding,
            measured.height.ceil() + 2.0 * hover.padding,
        );
        let on_screen = Rect::new(
            state.camera.to_screen(tile.position),
            tile.bounds().size() * state.camera.zoom,
        );
        let at = crate::hover::place(size, moved(on_screen, bounds), bounds, self.style);
        painter.begin_layer(bounds);
        painter.quad(Quad {
            relief: Default::default(),
            angle: 0.0,
            rect: Rect::new(at, size),
            fill: self.style.surfaces.tile,
            border: self.style.surfaces.tile_edge,
            border_width: hover.border,
            radius: hover.radius,
        });
        painter.text(&TextRun {
            text: &words,
            anchor: Point::new(at.x + hover.padding, at.y + hover.padding),
            bounds: measured,
            align: Align::Left,
            vertical: Vertical::Top,
            style,
            wrap: false,
            colour: self.style.surfaces.text,
            clip: bounds,
        });
        painter.end_layer();
    }
}

/// The room of a name that is `wide` and `high` under `tile`, on screen.
fn under(tile: Rect, wide: f32, high: f32, far: &kudelma_style::Far) -> Rect {
    let corner = Point::new(tile.center().x - wide / 2.0, tile.y + tile.height + far.box_pad);
    Rect::new(corner, Size::new(wide, high))
}

/// `rect` on the canvas, moved into the window of a canvas at `bounds`.
fn moved(rect: Rect, bounds: Rect) -> Rect {
    Rect::new(Point::new(bounds.x + rect.x, bounds.y + rect.y), rect.size())
}

/// A far tile's name at one size.
#[derive(Debug, Clone, Default)]
struct FarName {
    /// The size of its text.
    size: f32,
    /// Its lines.
    lines: Vec<String>,
    /// How wide its widest line is.
    wide: f32,
    /// How high its lines are together.
    high: f32,
}

impl FarName {
    /// `name` at `size`, in lines as wide as `width` where its words allow.
    fn new(name: &str, width: f32, size: f32, far: &kudelma_style::Far) -> Self {
        let lines = wrap_name(name, width, size);
        Self {
            size,
            wide: lines.iter().map(|line| text_width(line, size)).fold(0.0, f32::max),
            high: lines.len() as f32 * far.name_line * size / far.name,
            lines,
        }
    }

    /// True when the name stays in `room`.
    fn fits(&self, room: Size) -> bool {
        self.wide <= room.width && self.high <= room.height
    }

    /// Its room under `tile`.
    fn under(&self, tile: Rect, far: &kudelma_style::Far) -> Rect {
        under(tile, self.wide, self.high, far)
    }

    /// The name at the largest size at which it stays in `room`, down to
    /// `canvas.far.name_least`. There the lines that the room has no height
    /// for are left out, but for the first, and a line that goes on or is
    /// still too long is cut with "…".
    fn shrunk(self, room: Size, far: &kudelma_style::Far) -> Self {
        let name = join_name(&self.lines);
        let mut shown = self;
        while !shown.fits(room) && shown.size > far.name_least {
            let size = (shown.size - 0.5).max(far.name_least);
            shown = Self::new(&name, room.width, size, far);
        }
        if shown.lines.is_empty() {
            return shown;
        }
        let line_high = shown.high / shown.lines.len() as f32;
        let count = ((room.height / line_high) as usize).clamp(1, shown.lines.len());
        if count < shown.lines.len() {
            // The last line takes the rest of the name, and so is cut.
            let rest = join_name(&shown.lines.split_off(count - 1));
            shown
                .lines
                .push(crate::scene::fit_label(&rest, room.width, shown.size).into_owned());
            shown.high = count as f32 * line_high;
            let wide = shown.lines.iter().map(|line| text_width(line, shown.size));
            shown.wide = wide.fold(0.0, f32::max);
        }
        if shown.wide > room.width {
            for line in &mut shown.lines {
                *line = crate::scene::fit_label(line, room.width, shown.size).into_owned();
            }
            shown.wide = room.width;
        }
        shown
    }
}

/// The name that `lines` hold: a line that ends in a hyphen goes on with no
/// space.
fn join_name(lines: &[String]) -> String {
    let mut name = String::new();
    for line in lines {
        if !name.is_empty() && !name.ends_with('-') {
            name.push(' ');
        }
        name.push_str(line);
    }
    name
}

/// `name` in at most [`NAME_LINES`] lines, each as wide as `width` where its
/// words allow it. A word breaks only after a hyphen of its own, so a line
/// of one long word, and the last line of a long name, run past it.
fn wrap_name(name: &str, width: f32, size: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in name.split_whitespace() {
        for (at, part) in word.split_inclusive('-').enumerate() {
            let space = if at == 0 { " " } else { "" };
            let full = lines.len() == NAME_LINES;
            match lines.last_mut() {
                Some(line) if full || text_width(&format!("{line}{space}{part}"), size) <= width => {
                    line.push_str(space);
                    line.push_str(part);
                }
                _ => lines.push(part.to_owned()),
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests;
