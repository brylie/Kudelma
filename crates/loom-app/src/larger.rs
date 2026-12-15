//! The larger view of a curve or a step grid: the editor host's modal
//! placement (panel-widgets.md, The editor host; ADR-0079).
//!
//! It is a dialog over the window, with a backdrop, a title, Close, and a
//! third view of the canvas element ([`View::Larger`]) as its body. The
//! body's scene is the module's tile as the view that opened it draws it,
//! with every widget but the one opened hidden, and that one at the body's
//! size. The widget keeps its index in the panel, so its edits, keys,
//! reader nodes, and menus are the tile's own code and need no
//! translation, and the tile follows every edit at once.

use crate::canvas::{CANVAS, View};
use crate::input_owner::InputOwner;
use crate::style::{self, Role as ButtonRole};
use crate::{App, Message};
use loom_canvas::{CanvasEvent, CanvasModel, GridView, ModuleView, Scene, WidgetViewKind};
use loom_ui::access::{Access, Action, Role, States};
use loom_ui::{Align, Effects, Element, Layer, Length, TabStep};
use loom_ui_core::{Color, Point, Size, UiId};
use std::collections::BTreeSet;

/// The UI ID of the larger view's panel.
pub(crate) fn larger_id() -> UiId {
    UiId::panel("larger")
}

/// The key of the backdrop's own panel, under the dialog's, so its press
/// is told apart from the dialog's.
fn backdrop_panel() -> UiId {
    larger_id().with("backdrop")
}

/// The UI ID of the backdrop around the dialog, a press on which closes it.
pub(crate) fn backdrop_id() -> UiId {
    backdrop_panel().with("scrim")
}

/// The UI ID of the canvas element in the dialog: [`View::Larger`].
pub(crate) fn body_id() -> UiId {
    larger_id().with("body")
}

/// The UI ID of the dialog's Close button.
pub(crate) fn close_id() -> UiId {
    larger_id().with("close")
}

/// What the larger view shows, and what is held in it. Its scene is empty
/// while it is closed, as the Panel pane's is.
#[derive(Debug)]
pub(crate) struct Larger {
    /// The widget shown, while the view is open.
    pub(crate) shown: Option<Shown>,
    /// The scene of its body: the one tile, alone.
    pub(crate) scene: Scene,
    /// The scene's one tile, always selected, so its widget takes the keys.
    pub(crate) selection: BTreeSet<u32>,
    /// The zoom of its body: [`style::LARGER_ZOOM`] for a curve, and what
    /// [`grid_zoom`] says for a step grid. Set when the view opens or changes
    /// size, so no edit moves what is under the pointer.
    pub(crate) zoom: f32,
    /// A gesture on the widget is going on now.
    gesture: bool,
}

impl Default for Larger {
    fn default() -> Self {
        Self {
            shown: None,
            scene: Scene::new(Vec::new(), Vec::new()),
            selection: BTreeSet::new(),
            zoom: style::LARGER_ZOOM,
            gesture: false,
        }
    }
}

/// The widget a larger view shows, and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shown {
    /// The view it was opened from, where the keys go back on close.
    pub(crate) from: View,
    /// The module's ID.
    pub(crate) module: u32,
    /// The widget's index in the module's panel widgets.
    pub(crate) widget: usize,
    /// The dialog's title and accessible name: the module's name and the
    /// widget's caption, "LFO: Shape", or the name once when they match.
    pub(crate) title: String,
    /// True when the keys were inside a step grid, on a cell, so they go
    /// back to the cell they are on at the close.
    inside: bool,
}

/// What the dialog draws: its title and size, its readout, and its looks.
#[derive(PartialEq)]
struct Model {
    title: String,
    /// The words for the selected point or segment, or the grid's current
    /// cell, as a screen reader says them, or nothing.
    readout: String,
    size: Size,
    scrim: Color,
    fill: Color,
    text: Color,
    radius: f32,
}

impl App {
    /// True if widget `widget` of tile `module` opens a larger view: a shown
    /// curve or step grid in a view other than the larger view itself.
    pub(crate) fn opens_larger(&self, module: u32, widget: usize) -> bool {
        let from = self.view_of_tile(module);
        from != View::Larger
            && self
                .view_tile(from, module)
                .and_then(|tile| tile.panel.widgets.get(widget))
                .and_then(larger_word)
                .is_some()
    }

    /// Opens the larger view of `widget` on `module`, as `from` draws it,
    /// and gives its widget the keys. Does nothing for a widget that has
    /// no larger view, or while another panel is open.
    pub(crate) fn open_larger(&mut self, from: View, module: u32, widget: usize) {
        if from == View::Larger || !self.no_overlay() {
            return;
        }
        let Some(tile) = self.view_tile(from, module) else {
            return;
        };
        let Some(view) = tile
            .panel
            .widgets
            .get(widget)
            .filter(|view| larger_word(view).is_some())
        else {
            return;
        };
        // A grid of several lanes draws no caption, so the title takes the
        // name its group has for a screen reader, its slot's label.
        let ids = view.label.is_empty().then(|| self.a11y_widget_ids(&self.ui_snapshot()));
        let named = ids
            .as_ref()
            .and_then(|ids| Some(ids.detail(module, widget)?.name.as_str()));
        let title = larger_title(&tile.title, named.unwrap_or(&view.label));
        let inside = self.a11y.focus_in(from) == Some((module, widget)) && self.a11y.cell.is_some();
        // What the opener holds ends first, as its widget is covered.
        self.release_view(from);
        self.session.larger.shown = Some(Shown {
            from,
            module,
            widget,
            title: title.clone(),
            inside,
        });
        self.session.seen.larger = Some(crate::seen::Seen::default());
        self.refresh_larger();
        self.focus_larger_widget();
        self.alerts.say(title);
    }

    /// Closes the larger view, and gives the keys back to the widget that
    /// opened it. What is held in it ends first.
    pub(crate) fn close_larger(&mut self) {
        let Some(shown) = self.session.larger.shown.take() else {
            return;
        };
        self.release_view(View::Larger);
        if std::mem::take(&mut self.session.larger.gesture) {
            self.view_event(View::Larger, CanvasEvent::GestureEnd);
        }
        if self.view_has_focus(View::Larger) {
            self.view_event(View::Larger, CanvasEvent::EditGroupEnd);
        }
        self.view_event(View::Larger, CanvasEvent::FocusChanged(None));
        self.a11y.view_gone(View::Larger);
        self.session.seen.larger = None;
        self.refresh_larger();
        if self.view_tile(shown.from, shown.module).is_some() {
            let control = (shown.module, shown.widget);
            let cell = self.current_cell_in(shown.from, control).filter(|_| shown.inside);
            self.request_widget(shown.from, control, cell);
            self.effect(Effects::focus(shown.from.id()));
        } else {
            self.effect(Effects::unfocus());
        }
    }

    /// Builds the larger view's scene again from the tile as its view draws
    /// it now, so it follows every edit, the bar's snap, and the signal
    /// colour. Closes it when the tile or its widget is gone, as when the
    /// module is deleted or its level is left.
    pub(crate) fn refresh_larger(&mut self) {
        let Some(shown) = self.session.larger.shown.clone() else {
            let _ = self.session.data_widgets.set_larger(None);
            self.session.larger.scene = Scene::new(Vec::new(), Vec::new());
            self.session.larger.selection.clear();
            return;
        };
        let units = self.larger_units();
        let room = self.larger_room();
        let tile = self.view_tile(shown.from, shown.module);
        let widget = tile.and_then(|tile| tile.panel.widgets.get(shown.widget));
        let grid = match widget.map(|view| &view.kind) {
            Some(WidgetViewKind::Grid(grid)) => Some(grid_zoom(&enlarged(grid, room), room)),
            _ => None,
        };
        let scene = tile.and_then(|tile| larger_scene(tile, shown.widget, units, room));
        match scene {
            Some(scene) => {
                self.session.larger.zoom = grid.unwrap_or(style::LARGER_ZOOM);
                let key = (shown.module, shown.widget);
                if self.session.data_widgets.set_larger(grid.map(|_| key)) {
                    let session = &mut self.session;
                    session
                        .data_widgets
                        .refresh(&session.controller, &session.hierarchy, session.grid.newest_any());
                }
                self.session.larger.scene = scene;
                self.session.larger.selection = [shown.module].into();
            }
            None => self.close_larger(),
        }
    }

    /// The larger view for the snapshot, while it is open.
    pub(crate) fn larger_shown(&self) -> Option<crate::snapshot::LargerShown> {
        let shown = self.session.larger.shown.as_ref()?;
        let tile = self.session.larger.scene.module(shown.module)?;
        Some(crate::snapshot::LargerShown {
            title: shown.title.clone(),
            widget: shown.widget,
            tile: self.tile_shown(tile),
        })
    }

    /// The tile `module` as `view` draws it.
    fn view_tile(&self, view: View, module: u32) -> Option<&ModuleView> {
        match view {
            View::Canvas => self.session.scene.module(module),
            View::Pane => self.session.pane.scene.module(module),
            View::Larger => None,
        }
    }

    /// The larger view's model: its one widget, at its zoom.
    pub(crate) fn larger_model(&self) -> CanvasModel<'_> {
        self.base_model(View::Larger, &self.session.larger.scene, self.larger_focus_policy())
            .level(self.session.level_key, None)
            .panel_zoom(self.session.larger.zoom)
            .in_larger_view()
    }

    /// Who else has the keyboard, for the larger view: nobody while it has
    /// the input, except a menu opened over it.
    pub(crate) fn larger_focus_policy(&self) -> loom_canvas::CanvasFocusPolicy {
        loom_canvas::CanvasFocusPolicy {
            interactive: self.input_owner() == InputOwner::Larger,
            matrix_keyboard: false,
            jump_keyboard: false,
            text_field_keys: !self.view_has_focus(View::Larger) && self.part_focus().is_some(),
            text_field_keeps_tab: [false; 2],
        }
    }

    /// [`Self::larger_focus_policy`] for a key the larger view hears itself.
    pub(crate) fn larger_key_policy(&self) -> loom_canvas::CanvasFocusPolicy {
        loom_canvas::CanvasFocusPolicy {
            text_field_keys: false,
            ..self.larger_focus_policy()
        }
    }

    /// The dialog's size on screen: 80% of the window, and at least 640 by
    /// 360 pixels while the window has the room (panel-widgets.md, Larger
    /// view).
    fn larger_size(&self) -> Size {
        let window = self.window_now.size;
        let side = |room: f32, least: f32| (room * style::LARGER_SHARE).max(least).min(room).floor();
        Size::new(
            side(window.width, style::LARGER_MIN.width),
            side(window.height, style::LARGER_MIN.height),
        )
    }

    /// The room of the dialog's body on screen: between its title and its
    /// readout.
    fn larger_room(&self) -> Size {
        let size = self.larger_size();
        let rows = style::LARGER_TITLE_HEIGHT + style::LARGER_READOUT_HEIGHT;
        Size::new(
            size.width - 2.0 * style::LARGER_PADDING,
            size.height - 2.0 * style::LARGER_PADDING_ENDS - rows,
        )
    }

    /// A curve's size in grid units at the larger view's zoom: the dialog's
    /// room under its title bar.
    fn larger_units(&self) -> (u8, u8) {
        let Size { width, height } = self.larger_room();
        let unit = loom_canvas::GRID * style::LARGER_ZOOM;
        let fit = |room: f32| (room / unit).floor().clamp(4.0, f32::from(u8::MAX)) as u8;
        // The panel's own margin around its widgets takes one unit a side.
        (fit(width).saturating_sub(2), fit(height).saturating_sub(2))
    }

    /// Adds the larger view's backdrop and dialog to the runtime's view,
    /// while it is open.
    pub(crate) fn larger_panel(&self, view: &mut loom_ui::View) {
        let Some(shown) = &self.session.larger.shown else {
            return;
        };
        let dialog = style::DIALOG;
        let model = Model {
            title: shown.title.clone(),
            readout: self.larger_readout(shown),
            size: self.larger_size(),
            scrim: style::SCRIM,
            fill: dialog.fill,
            text: dialog.text,
            radius: dialog.radius,
        };
        view.panel_with(backdrop_panel(), Layer::Overlays, model.scrim, backdrop);
        view.panel_with(larger_id(), Layer::Overlays, model, build);
    }

    /// The current cell of the step grid `control` as `view` draws it, or
    /// its first, kept inside the steps drawn there. `None` for a curve.
    fn current_cell_in(&self, view: View, control: (u32, usize)) -> Option<(usize, usize)> {
        let data = self.session.data_widgets.views_in(view).grid(control.0, control.1)?;
        let current = self.session.grid_cells.current().get(control.0, control.1);
        let (lane, step) = current.unwrap_or((0, 0));
        let lane = lane.min(data.lanes.len().checked_sub(1)?);
        Some((lane, step.min(data.drawn(lane).checked_sub(1)?)))
    }

    /// Asks `view` to give `control` the keys, inside a step grid on `cell`.
    /// What an earlier request named inside a widget is dropped.
    fn request_widget(&mut self, view: View, control: (u32, usize), cell: Option<(usize, usize)>) {
        self.a11y.focus_handle = None;
        self.a11y.focus_cell = cell;
        self.a11y.focus_piano = None;
        self.a11y.focus_curve = None;
        self.a11y.focus_typing = false;
        self.a11y.request_in(view, Some(control));
    }

    /// What the readout under the widget says. For a step grid, its current
    /// cell ([`crate::canvas::access::cell_readout`]), whatever has the
    /// keys, so the row is never empty. For a curve: the selected point of the
    /// curve, "Point 3 of 7, time 0.25, level 0.80", or segment, "Segment 2
    /// of 6, bend 0.30", in the words a screen reader says for it, while
    /// the curve has the keys. Nothing otherwise.
    pub(crate) fn larger_readout(&self, shown: &Shown) -> String {
        let tile = self.session.larger.scene.module(shown.module);
        let widget = tile.and_then(|tile| tile.panel.widgets.get(shown.widget));
        if let Some(WidgetViewKind::Grid(view)) = widget.map(|view| &view.kind) {
            let cells = self
                .session
                .data_widgets
                .cells_in(View::Larger, shown.module, shown.widget);
            return self
                .current_cell_in(View::Larger, (shown.module, shown.widget))
                .and_then(|(lane, step)| crate::canvas::access::cell_readout(view, &cells, lane, step))
                .unwrap_or_default();
        }
        let focused = self.a11y.focus_in(View::Larger) == Some((shown.module, shown.widget));
        let (Some(part), true) = (self.a11y.curve.map(|curve| curve.part), focused) else {
            return String::new();
        };
        let (Some(WidgetViewKind::Curve(view)), Some(data)) = (
            widget.map(|view| &view.kind),
            self.session.data_widgets.views().curve(shown.module, shown.widget),
        ) else {
            return String::new();
        };
        let count = data.points.len();
        match part {
            loom_canvas::CurvePart::Point(point) => data.points.get(point).map_or_else(String::new, |&at| {
                capitalised(&crate::data_widgets::point_words(
                    point,
                    count,
                    &view.x_word,
                    &view.y_word,
                    at,
                ))
            }),
            loom_canvas::CurvePart::Segment(segment) => data.bends.get(segment).map_or_else(String::new, |bend| {
                format!("Segment {} of {}, bend {bend:.2}", segment + 1, count.saturating_sub(1))
            }),
            _ => String::new(),
        }
    }

    /// The message for a click on a part of the dialog: Close and the
    /// backdrop close it.
    pub(crate) fn larger_click(&self, id: &UiId) -> Option<Message> {
        self.session.larger.shown.as_ref()?;
        (*id == close_id() || *id == backdrop_id()).then_some(Message::CloseLarger)
    }

    /// The dialog's runtime stops: Close. Its body is the canvas's.
    pub(crate) fn larger_stops(&self) -> Vec<UiId> {
        if self.session.larger.shown.is_some() {
            vec![close_id()]
        } else {
            Vec::new()
        }
    }

    /// Where Tab goes from Close: back into the widget, either way, as the
    /// dialog's two stops wrap (the WAI-ARIA modal dialog pattern).
    pub(crate) fn larger_tab(&self, from: &UiId) -> Option<TabStep<Message>> {
        (*from == close_id() && self.session.larger.shown.is_some()).then_some(TabStep::Send(Message::LargerWidget))
    }

    /// Tab out of the widget: on to Close, either way.
    pub(crate) fn tab_out_of_larger(&mut self) {
        self.effect(Effects::focus(close_id()));
    }

    /// Gives the larger view's widget the keys, inside a step grid on its
    /// current cell.
    pub(crate) fn focus_larger_widget(&mut self) {
        if let Some(shown) = &self.session.larger.shown {
            let control = (shown.module, shown.widget);
            let cell = self.current_cell_in(View::Larger, control);
            self.request_widget(View::Larger, control, cell);
            self.effect(Effects::focus(body_id()));
        }
    }

    /// Escape that the widget did not use: it closes the dialog. A grab
    /// or a selected part lets go first, which the widget does itself.
    pub(crate) fn larger_escape(&mut self) {
        self.close_larger();
    }

    /// Carries out an event of the larger view's canvas. What acts on a
    /// tile, a cable, or the view of the patch does nothing here: the view
    /// has one widget and no tile around it.
    pub(crate) fn larger_event(&mut self, event: CanvasEvent) {
        if self.session.larger.shown.is_none() {
            return;
        }
        match event {
            CanvasEvent::EditGroupEnd => self.end_arrow_presses(None),
            CanvasEvent::EditGroupDue { at } => self.end_arrow_presses(Some(at)),
            _ => {}
        }
        match event {
            CanvasEvent::PointerDown => {
                if !self.view_has_focus(View::Larger) {
                    self.effect(Effects::focus_as_input(body_id()));
                }
            }
            CanvasEvent::GestureStart | CanvasEvent::GridPress { .. } | CanvasEvent::CurvePress { .. } => {
                self.session.larger.gesture = true;
                self.view_event(View::Larger, event);
            }
            CanvasEvent::GestureEnd
            | CanvasEvent::GridRelease { .. }
            | CanvasEvent::GridCancel { .. }
            | CanvasEvent::CurveRelease { .. }
            | CanvasEvent::CurveCancel { .. } => {
                self.session.larger.gesture = false;
                self.view_event(View::Larger, event);
            }
            // The widget's own edits, focus, and reading, as on its tile.
            CanvasEvent::FocusChanged(_)
            | CanvasEvent::CellFocused(_)
            | CanvasEvent::CurveFocused(_)
            | CanvasEvent::GridScrolled { .. }
            | CanvasEvent::GridLetGo
            | CanvasEvent::GridCurrent { .. }
            | CanvasEvent::GridHint(_)
            | CanvasEvent::GridEdit { .. }
            | CanvasEvent::CurveEdit { .. }
            | CanvasEvent::TabOut { .. }
            | CanvasEvent::TileMenu { .. }
            | CanvasEvent::ArrowStep { .. }
            | CanvasEvent::ArrowPressed { .. }
            | CanvasEvent::ArrowReleased { .. }
            | CanvasEvent::EditGroupEnd
            | CanvasEvent::EditGroupDue { .. }
            | CanvasEvent::VisibleDisplays(_)
            | CanvasEvent::VisibleControls(_)
            | CanvasEvent::TraceDetail(_) => self.view_event(View::Larger, event),
            CanvasEvent::Edit(event) => self.edit_event(event),
            // A larger view opens nothing, and has no tile, cable, camera,
            // or other control to act on.
            _ => {}
        }
    }
}

/// The word a widget's larger view is titled with, before the module's
/// label, or `None` for a widget with no larger view.
fn larger_word(view: &loom_canvas::WidgetView) -> Option<&'static str> {
    if view.hidden {
        return None;
    }
    match view.kind {
        WidgetViewKind::Curve(_) => Some("Curve"),
        WidgetViewKind::Grid(_) => Some("Pattern"),
        _ => None,
    }
}

/// The dialog's title: the module's name `name` and the widget's caption
/// `caption`, or the slot's label where the widget draws no caption, "LFO: Shape", or the name alone when the two match or the
/// widget has no caption.
fn larger_title(name: &str, caption: &str) -> String {
    if caption.is_empty() || caption.eq_ignore_ascii_case(name) {
        name.to_owned()
    } else {
        format!("{name}: {caption}")
    }
}

/// `words` with its first letter in upper case.
fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    chars
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// The zoom a step grid draws at in `room`, the larger view's body: a grid
/// of one block, and a ring, as large as fits, from 100% to
/// [`style::LARGER_ZOOM`], and a grid of more blocks at 100%, where a cell
/// is still a 24 px target (panel-widgets.md, Step grid, In the larger
/// view).
fn grid_zoom(grid: &GridView, room: Size) -> f32 {
    let margin = 2.0 * style::LARGER_GRID_MARGIN;
    match grid.larger_size() {
        Some(size) if grid.blocks() == 1 => {
            let fits = ((room.width - margin) / size.width).min((room.height - margin) / size.height);
            fits.clamp(1.0, style::LARGER_ZOOM)
        }
        _ => 1.0,
    }
}

/// `grid` as the larger view draws it in `room`, its body: every step, and
/// its lane names whole as far as the view has room for them at 100%, beside
/// its scrollbar.
fn enlarged(grid: &GridView, room: Size) -> GridView {
    let beside = 2.0 * style::LARGER_GRID_MARGIN + crate::canvas::canvas_style().scroll_gutter();
    grid.enlarged().with_whole_names(room.width - beside)
}

/// The larger view's scene: `tile` alone, with only `widget` shown, at the
/// panel's corner and `units` in size. A curve leaves room left of it and
/// a row above and below for its values and axis words, and has no caption,
/// as the title names it. Every other widget stays in the
/// panel, hidden, so the widget keeps its index. `None` when the widget
/// has no larger view.
fn larger_scene(tile: &ModuleView, widget: usize, units: (u8, u8), room: Size) -> Option<Scene> {
    larger_word(tile.panel.widgets.get(widget)?)?;
    let mut tile = tile.clone();
    let mut drawn = units;
    for (index, view) in tile.panel.widgets.iter_mut().enumerate() {
        if index == widget {
            view.x = 1;
            view.y = 1;
            view.given_size = Some(units);
            view.exposed = false;
            // The view is already the larger one: its curve draws no mark
            // that would open it again, and its quarter grid and values.
            if let loom_canvas::WidgetViewKind::Curve(curve) = &mut view.kind {
                curve.expands = false;
                curve.quarters = true;
                let axis = loom_canvas::AXIS_UNITS;
                view.x = 1 + axis;
                view.y = 3;
                view.given_size = Some((units.0.saturating_sub(axis), units.1.saturating_sub(5)));
                view.label.clear();
            }
            // A grid has its own size, of every step its slot holds.
            if let WidgetViewKind::Grid(grid) = &mut view.kind {
                **grid = enlarged(grid, room);
                if let Some(size) = grid.larger_size() {
                    let units = |room: f32| (room / loom_canvas::GRID).ceil().min(253.0) as u8;
                    drawn = (units(size.width), units(size.height));
                    view.given_size = Some(drawn);
                }
                view.label.clear();
            }
        } else {
            view.hidden = true;
        }
    }
    tile.panel.width = drawn.0.saturating_add(2);
    tile.panel.height = drawn.1.saturating_add(2);
    tile.panel.labels.clear();
    tile.panel.frames.clear();
    tile.position = Point::ORIGIN;
    Some(Scene::panel(tile))
}

/// The backdrop over the window, a press on which closes the dialog.
fn backdrop(scrim: &Color) -> Element {
    Element::column([])
        .width(Length::FILL)
        .height(Length::FILL)
        .background(*scrim)
        .key("scrim")
        .opaque()
}

/// The dialog, centred over the backdrop: its title and Close, then its
/// body, the canvas element of [`View::Larger`], then its readout.
fn build(model: &Model) -> Element {
    let title = Element::row([
        Element::text(model.title.clone(), style::HEADING_TEXT).colour(model.text),
        Element::space(Length::FILL, Length::Shrink),
        close_button(),
    ])
    .align_y(Align::Center)
    .height(Length::Fixed(style::LARGER_TITLE_HEIGHT))
    .width(Length::FILL);
    let body = Element::custom(CANVAS)
        .width(Length::FILL)
        .height(Length::FILL)
        .min_height(0.0)
        .focus_target()
        .key("body")
        .access(Access::new(Role::Group, model.title.clone()));
    let readout = Element::text(model.readout.clone(), style::CONTROL_TEXT)
        .colour(model.text)
        .key("readout");
    let readout = Element::row([readout])
        .align_y(Align::Center)
        .height(Length::Fixed(style::LARGER_READOUT_HEIGHT))
        .width(Length::FILL);
    let dialog = Element::column([title, body, readout])
        .padding(loom_ui::Padding {
            top: style::LARGER_PADDING_ENDS,
            right: style::LARGER_PADDING,
            bottom: style::LARGER_PADDING_ENDS,
            left: style::LARGER_PADDING,
        })
        .width(Length::Fixed(model.size.width))
        .height(Length::Fixed(model.size.height))
        .background(model.fill)
        .radius(model.radius)
        .opaque();
    Element::column([dialog])
        .width(Length::FILL)
        .height(Length::FILL)
        .align_x(Align::Center)
        .align_y(Align::Center)
        .panel_node(Access::new(Role::Dialog, model.title.clone()).states(States {
            modal: true,
            ..States::default()
        }))
}

/// Close, in the secondary role.
fn close_button() -> Element {
    let role = ButtonRole::Secondary;
    Element::text("Close", style::CONTROL_TEXT)
        .padding(style::BUTTON_PADDING)
        .radius(role.tokens().radius)
        .looks(role.looks())
        .key("close")
        .focusable()
        .access(Access::new(Role::Button, "Close").action(Action::Click))
}

#[cfg(test)]
mod tests;
