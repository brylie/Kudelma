//! What a lamp column needs from its module (module-faces.md, The lamp
//! column): which ports it stands beside, how many are in use, and which
//! one is lit.

use crate::descriptor::{DisplayKind, FaceDraw, FaceSpec, ModuleDescriptor};

/// What a lamp column needs from its module: a cell beside each port of a
/// routed group, lit for the one in use now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LampsDraw {
    /// True for a column beside outputs, false beside inputs.
    pub outputs: bool,
    /// The index of the first routed port on its side. The group is the
    /// ports from here on, as many as the count parameter's top.
    pub first: usize,
    /// The whole-number parameter that says how many ports are in use: a
    /// port past it has no cell.
    pub count: &'static str,
    /// The display value of the port in use, counted from 1, and 0 when
    /// none is.
    pub lit: &'static str,
    /// For a module that fades between its ports: the display value of the
    /// port it fades from, counted from 1 and 0 when no fade runs, and the
    /// one of how far the fade has gone, from 0 to 1.
    pub fade: Option<(&'static str, &'static str)>,
    /// What the ports in use are, after the count in the spoken line:
    /// "steps" in "Step Select, 4 steps."
    pub noun: &'static str,
    /// What the lit port does, after its name: "high" in "Gate 3 high."
    pub verb: &'static str,
    /// The words while no port is lit, as "Off: Enable is low.", or `None`
    /// for a module that always has one lit.
    pub off: Option<&'static str>,
}

impl LampsDraw {
    /// Every display value it reads, in a fixed order: the lit port, then
    /// the fade's two.
    pub fn reads(&self) -> impl Iterator<Item = &'static str> + use<> {
        let fade = self.fade.map(|(from, mix)| [from, mix]);
        core::iter::once(self.lit).chain(fade.into_iter().flatten())
    }
}

impl ModuleDescriptor {
    /// Checks a lamp column: its ports, its count, and the displays it
    /// reads.
    pub(crate) fn check_lamps_draw(&self, face: &FaceSpec) -> Result<(), String> {
        let FaceDraw::Lamps(draw) = face.draws else {
            return Ok(());
        };
        for name in draw.reads() {
            if !face.reads.contains(&name) {
                return Err(format!("a lamp column draws `{name}`, so it must read it"));
            }
            if self
                .display_index(name)
                .is_none_or(|i| self.displays[i].kind != DisplayKind::Level)
            {
                return Err(format!("a lamp column reads `{name}` as a level display"));
            }
        }
        let Some(count) = self.param_index(draw.count).map(|i| &self.params[i]) else {
            return Err(format!("a lamp column counts by `{}`: no such parameter", draw.count));
        };
        if !count.options.integer || count.min < 1.0 {
            return Err(format!(
                "a lamp column counts by `{}`, a whole number from 1",
                draw.count
            ));
        }
        let side = if draw.outputs {
            self.outputs.len()
        } else {
            self.inputs.len()
        };
        if draw.first + count.max as usize > side {
            return Err("a lamp column needs a port for each cell up to its count's top".to_string());
        }
        if !face.handles.is_empty() {
            return Err("a lamp column has no handles: its inputs move it".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
