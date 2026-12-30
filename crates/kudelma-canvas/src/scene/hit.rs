//! What lies under a point of the canvas.

use crate::PortRef;

/// Result of [`Scene::hit`](super::Scene::hit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    /// A port.
    Port(PortRef),
    /// A module tile (not on a port or control).
    Module(u32),
    /// A handle on a face: within its target, ahead of the tile under it
    /// (module-faces.md, A face as a focus stop).
    Handle {
        /// Module ID.
        module: u32,
        /// The face's index in the module's panel widgets.
        widget: usize,
        /// The handle's index in the face's handles.
        handle: usize,
    },
    /// The mark that opens a phrase picture's notes, ahead of the caption row
    /// it stands in (note-editor.md, Where it opens).
    NotesMark {
        /// Module ID.
        module: u32,
        /// The face's index in the module's panel widgets.
        widget: usize,
    },
    /// A step grid, ahead of the tile under it: a press there never moves
    /// the tile (panel-widgets.md, Step grid).
    Grid {
        /// Module ID.
        module: u32,
        /// The grid's index in the module's panel widgets.
        widget: usize,
        /// The drawn cell under the point, as (lane, step), or `None` on
        /// the grid's other parts: its column of lane names, its marker
        /// row, and the room past a lane's drawn steps.
        cell: Option<(usize, usize)>,
    },
    /// A key of a Keys widget (panel-widgets.md, Keys), or a button of a
    /// Letters widget. It is no control, so it has a hit of its own, as a step
    /// grid's cell has.
    Key {
        /// Module ID.
        module: u32,
        /// The Keys widget's index in the module's panel widgets.
        widget: usize,
        /// The key, from C, or the button's number.
        key: u8,
    },
    /// A curve, ahead of the tile under it (panel-widgets.md, Curve).
    Curve {
        /// Module ID.
        module: u32,
        /// The curve's index in the module's panel widgets.
        widget: usize,
        /// The part of the curve under the point.
        part: crate::input::CurvePart,
        /// The section that shows its bend handle: the one a drag
        /// here would bend, or whose column holds the point. `None` over a
        /// point or a flag, where a bend changes nothing, and where the
        /// tile draws no handles (panel-widgets.md, Curve, The bend
        /// handle).
        section: Option<usize>,
    },
    /// A control on a module's panel.
    Widget {
        /// Module ID.
        module: u32,
        /// Index in the module's panel widgets.
        widget: usize,
    },
    /// A cable, by index in [`Scene::cables`](super::Scene::cables).
    Cable(usize),
    /// The assignment count badge of an output.
    Badge(PortRef),
    /// Empty canvas.
    Nothing,
}
