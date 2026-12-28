//! A port as the canvas draws it, and the words its hover text starts with.

use crate::face::PortResponse;

use super::{HoverText, PortShape, SignalRole, TransportSignal};

/// One input or output port.
#[derive(Debug, Clone)]
pub struct PortView {
    /// Label shown next to the port when zoomed in.
    pub label: String,
    /// Shown below the label when the pointer rests on the port.
    pub hover: HoverText,
    /// The signal it carries: the canvas draws its jack and its cables in
    /// this role's colour, read from the style (ADR-0054).
    pub signal: SignalRole,
    /// Marker shape.
    pub shape: PortShape,
    /// On an output: how many modulation assignments it drives, counting
    /// those that are off. 0 shows no badge (`docs/design/modulation.md`,
    /// Seeing assignments).
    pub badge: u32,
    /// On an input with no cable: the transport signal it follows, if its
    /// default is one. `Some` shows the clock mark (panels.md, Clock mark on
    /// transport inputs). The app sets it from the descriptor and the cables.
    pub follows_transport: Option<TransportSignal>,
    /// True while the module does not use this port as it is set, as an
    /// output past its count: its label is dim, and so is its jack while it
    /// has no cable. It still takes one. The app says why in the hover text
    /// (module-faces.md, Past the count).
    pub unused: bool,
    /// On an output that is one of several responses in one graph: its small
    /// shape, between its name and its jack, and its hue (module-faces.md,
    /// Multimode Filter's responses).
    pub response: Option<PortResponse>,
}

impl PortView {
    /// This output, whose hover text says what it `sends` as its row is set,
    /// "Row 2 value: a note of the scale", if a row's kind says that.
    #[must_use]
    pub fn sending(mut self, sends: Option<&str>) -> Self {
        if let Some(sends) = sends {
            self.hover.title = format!("{}: {sends}", self.label);
        }
        self
    }

    /// The first line of its hover text: its title where it has one, else
    /// its label.
    pub fn hover_title(&self) -> &str {
        if self.hover.title.is_empty() {
            &self.label
        } else {
            &self.hover.title
        }
    }

    /// A port in use, with no badge and no clock mark.
    pub fn new(label: String, hover: HoverText, signal: SignalRole, shape: PortShape) -> Self {
        Self {
            label,
            hover,
            signal,
            shape,
            badge: 0,
            follows_transport: None,
            unused: false,
            response: None,
        }
    }
}
