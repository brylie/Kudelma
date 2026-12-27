//! The lines on a tile's own edge: the white edge of a selected tile, the
//! focus ring outside it, and the ring's glow (visual-system.md, Selection
//! and focus). The ports sit on the same edge and lie over the lines, each
//! with a margin that the lines stop short of.

use super::*;

impl CanvasModel<'_> {
    /// The edges of the selected tiles, and the ring and the glow of the
    /// tile the keys are on. No tile is rebuilt for them.
    pub(super) fn tile_edges(&self, state: &CanvasInput, overlay: &mut Overlay) {
        if self.is_panel() {
            return;
        }
        let p = self.style;
        let px = 1.0 / state.camera.zoom;
        // The edge has its token's width on screen, over the tile's own
        // edge. Close up, the tile's edge is wider on screen than the token,
        // so the white takes its width and no grey shows inside it.
        let width = (p.canvas.selection.edge * px).max(p.canvas.tile.edge);
        let selected = || self.selection.iter().filter_map(|id| self.scene.module(*id));
        for module in selected() {
            overlay.edges.push(marks::ring(
                module.bounds(),
                p.canvas.tile.radius,
                width,
                p.roles.selection,
            ));
        }
        // The tile the keyboard reached: the focus ring outside its white
        // edge, with the gap between, unless a part of it has the focus
        // (one ring at a time). Far out, the tile of a port that the keys
        // follow has the focus, and it need not be selected.
        let far = detail(state.camera.zoom) == Detail::Far;
        let mut ringed = None;
        if let Some(id) = self.focused_tile
            && (far || self.selection.contains(&id))
            && state.focus.control().is_none_or(|(module, _)| module != id)
            && let Some(module) = self.scene.module(id)
        {
            let reach = (p.chrome.focus.gap + p.chrome.focus.width) * px;
            let (rect, radius) = (module.bounds().expand(reach), p.canvas.tile.radius + reach);
            let glow = &p.canvas.focus_glow;
            overlay.glows.push(Shape::shadow(
                rect,
                radius,
                p.roles.focus.faded(glow.strength),
                glow.blur * px,
            ));
            overlay
                .edges
                .push(marks::ring(rect, radius, p.chrome.focus.width * px, p.roles.focus));
            ringed = (!self.selection.contains(&id)).then_some(module);
        }
        for module in selected().chain(ringed) {
            self.port_margins(module, overlay);
        }
    }

    /// The margin of each port of `module`: its shape in the colour it sits
    /// on, the tile's or its output band's, larger by the gap of the activity
    /// ring, so no line on the tile's edge touches a port. It is layout, as the port is.
    fn port_margins(&self, module: &crate::ModuleView, overlay: &mut Overlay) {
        let layout = &kudelma_style::DARK;
        let bands = module.bands();
        let inputs = module.inputs.iter().enumerate();
        let outputs = module.outputs.iter().enumerate();
        let ports = inputs
            .map(|(i, port)| (module.input_position(i), port.shape))
            .chain(outputs.map(|(i, port)| (module.output_position(i), port.shape)));
        for (centre, shape) in ports {
            let (width, height) = layout.jack_size(shape);
            let more = 2.0 * layout.canvas.ring.gap;
            let size = (width + more, height + more);
            let rect = Rect::new(
                Point::new(centre.x - size.0 * 0.5, centre.y - size.1 * 0.5),
                Size::new(size.0, size.1),
            );
            let radius = layout.round_jack(shape, size);
            // A band reaches the tile's right edge, where its ports sit.
            let banded = bands
                .iter()
                .any(|(band, _)| centre.x == band.x + band.width && (band.y..band.y + band.height).contains(&centre.y));
            let surfaces = &self.style.surfaces;
            let fill = if banded { surfaces.well } else { surfaces.tile };
            overlay
                .edges
                .push(Shape::new(rect, radius, fill, Color::TRANSPARENT, 0.0));
        }
    }
}

#[cfg(test)]
mod tests;
