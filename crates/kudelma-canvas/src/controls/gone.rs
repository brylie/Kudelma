//! Forgetting the values of modules that are gone.

use super::PanelValues;

impl PanelValues {
    /// Forgets every value of the modules `keep` returns false for, which are
    /// gone. Nothing draws them, so no generation moves. Without this a long
    /// session would keep a value for each control it ever showed.
    pub fn retain(&mut self, keep: impl Fn(u32) -> bool) {
        /// Drops the entries of the modules that are gone from each map.
        macro_rules! drop_gone {
            ($($($map:ident).+),+ $(,)?) => {
                $(self.$($map).+.retain(|&(module, _), _| keep(module));)+
            };
        }
        drop_gone!(
            values,
            bands,
            live_curves,
            live_marks,
            moving_lines,
            face_texts,
            face_images,
            line_live,
            ring_live,
            body_live,
            contour_live,
            taps_live,
            decay_live,
            transfer_live,
            bar_live,
            gap_live,
            time_marks,
            lamps_live,
            levels_live,
            voices_live,
            copies_live,
            slides_live,
            parts_live,
            slice_live,
            stems_live,
            lane_live,
            phrase_live,
            grid_playing,
            grid_sounding,
            curve_position,
            measured_live.function,
            measured_live.value_bars,
            measured_live.circle,
            measured_live.field,
        );
        self.singing.retain(|&(module, _)| keep(module));
        self.spoken.retain(|&module, _| keep(module));
    }
}

#[cfg(test)]
mod tests;
