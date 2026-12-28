//! The dock's top edge: a drag or the arrow keys change the dock's height (the
//! WAI-ARIA window splitter pattern).

use super::Message;
use crate::{App, Message as AppMessage, style};
use kudelma_ui::access::Action;
use kudelma_ui::paint::{Quad, TextPainter};
use kudelma_ui::{AccessRequest, Custom, CustomEvent, Moment, Out, Used};
use kudelma_ui_core::{Color, Cursor, IdKey, Key, KeyEvent, Point, PointerButton, PointerEvent, Rect, Size};

/// The edge's state: a drag of it.
#[derive(Debug, Default)]
pub(super) struct Edge {
    /// The height the drag began at, and where the pointer was.
    drag: Option<(f32, f32)>,
}

impl Edge {
    /// The height a key gives: a row more or less, or the least or the most.
    fn key(app: &App, key: &Key) -> Option<f32> {
        let now = app.dock_height()?;
        let (least, most) = app.dock_range();
        match key {
            Key::Up => Some(now + style::DOCK.row),
            Key::Down => Some(now - style::DOCK.row),
            Key::Home => Some(least),
            Key::End => Some(most),
            _ => None,
        }
    }
}

impl Custom<App> for Edge {
    fn event(&mut self, app: &App, event: &CustomEvent, moment: &Moment, out: &mut Out<'_, AppMessage>) -> Used {
        let mut height = |height: f32| out.send(AppMessage::Dock(Message::Height(height)));
        match event {
            CustomEvent::Pointer(PointerEvent::Pressed(PointerButton::Left)) => {
                self.drag = app.dock_height().zip(moment.pointer.map(|at| at.y));
                Used::Capture
            }
            CustomEvent::Pointer(PointerEvent::Moved) => match (self.drag, moment.pointer) {
                (Some((from, start)), Some(at)) => {
                    height(from + start - at.y);
                    Used::Yes
                }
                _ => Used::No,
            },
            CustomEvent::Pointer(PointerEvent::Released(PointerButton::Left)) => {
                if self.drag.take().is_some() {
                    out.send(AppMessage::Dock(Message::HeightSet));
                }
                Used::Yes
            }
            CustomEvent::CaptureLost => {
                if let Some((from, _)) = self.drag.take() {
                    height(from);
                }
                Used::Yes
            }
            CustomEvent::Key(KeyEvent::Pressed { key, modifiers, .. }) if modifiers.none() => {
                if *key == Key::Escape {
                    out.send(AppMessage::Dock(Message::Leave));
                    return Used::Yes;
                }
                let Some(to) = Self::key(app, key) else {
                    return Used::No;
                };
                height(to);
                out.send(AppMessage::Dock(Message::HeightSet));
                Used::Yes
            }
            _ => Used::No,
        }
    }

    fn cursor(&self, _app: &App, _moment: &Moment) -> Cursor {
        Cursor::ResizeVertical
    }

    fn access_action(
        &mut self,
        app: &App,
        rest: &[IdKey],
        request: &AccessRequest,
        out: &mut Out<'_, AppMessage>,
    ) -> bool {
        let key = match request.action {
            Action::Increment => Key::Up,
            Action::Decrement => Key::Down,
            _ => return false,
        };
        let Some(height) = Self::key(app, &key).filter(|_| rest.is_empty()) else {
            return false;
        };
        out.send(AppMessage::Dock(Message::Height(height)));
        out.send(AppMessage::Dock(Message::HeightSet));
        true
    }

    fn paint(&self, _app: &App, bounds: Rect, painter: &mut dyn TextPainter) {
        let mut bar = |rect: Rect, radius: f32| {
            painter.quad(Quad {
                rect,
                fill: style::EDGE,
                border: Color::TRANSPARENT,
                border_width: 0.0,
                radius,
                angle: 0.0,
                relief: Default::default(),
            });
        };
        bar(
            Rect::new(Point::new(bounds.x, bounds.y), Size::new(bounds.width, style::RULE)),
            0.0,
        );
        let [width, height] = style::DOCK.grip;
        let at = Point::new(bounds.center_x() - width * 0.5, bounds.center_y() - height * 0.5);
        bar(Rect::new(at, Size::new(width, height)), height * 0.5);
    }
}
