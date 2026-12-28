//! A face's mesh: a grid of points over the whole well, each with a brightness
//! and a place on the scale of hues, blended evenly between (ADR-0119). The
//! style turns the two into a colour as it is drawn, so the mesh holds none,
//! and a light that moves over it changes no point.

use bytemuck::{Pod, Zeroable};
use std::sync::Arc;

/// The most points a face's mesh holds (ADR-0119): enough for a soft picture,
/// and few enough for a `u16` index and a cheap change of a setting.
pub const MOST_POINTS: usize = 4096;

/// A grid of points, row by row from the top left.
#[derive(Clone, PartialEq, Eq)]
pub struct FaceMesh {
    /// Points across and down.
    size: [u16; 2],
    /// Each point's brightness and its place on the scale of hues, as shares
    /// of the most a `u16` holds.
    points: Vec<[u16; 2]>,
}

impl FaceMesh {
    /// A mesh `columns` points wide, or `None` when `points` does not fill
    /// whole rows, or has fewer than two each way, or more than 4,096 of them (ADR-0119).
    pub fn new(columns: usize, points: &[[f32; 2]]) -> Option<Self> {
        let rows = points.len().checked_div(columns)?;
        let whole = columns >= 2 && rows >= 2 && rows * columns == points.len();
        if !whole || points.len() > MOST_POINTS {
            return None;
        }
        crate::stats::count(crate::stats::Counter::MeshBuilds);
        let share = |value: f32| (value.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16;
        Some(Self {
            size: [columns as u16, rows as u16],
            points: points.iter().map(|point| point.map(share)).collect(),
        })
    }

    /// Points across and down.
    pub fn size(&self) -> [u16; 2] {
        self.size
    }

    /// Every point.
    pub(crate) fn points(&self) -> &[[u16; 2]] {
        &self.points
    }

    /// The triangles of a grid of `size`, two for each cell, as the points'
    /// indices.
    pub(crate) fn triangles([columns, rows]: [u16; 2]) -> Vec<u16> {
        (0..rows - 1)
            .flat_map(|row| (0..columns - 1).map(move |column| row * columns + column))
            .flat_map(|at| [at, at + 1, at + columns, at + 1, at + columns + 1, at + columns])
            .collect()
    }
}

impl std::fmt::Debug for FaceMesh {
    /// Its size alone: it has thousands of points.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FaceMesh({} by {})", self.size[0], self.size[1])
    }
}

/// A mesh as the GPU draws it: its place and its colours.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct MeshInstance {
    /// Left, top, width, height, in world units.
    pub place: [f32; 4],
    /// The scale's stops.
    pub stops: [[f32; 4]; 4],
    /// The colour that a light turns the mesh to.
    pub lit: [f32; 4],
    /// The corners' radius in world units; how far the brightest part turns to
    /// white; the points across and down.
    pub params: [f32; 4],
    /// A light's reach ahead and behind, in world units, and how far it leans
    /// across for each unit up.
    pub reach: [f32; 4],
}

/// A light over a mesh, two values, which is all that a frame of a moving one
/// changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MeshLight {
    /// The tile and the widget of its mesh.
    pub key: (u32, usize),
    /// Where it is across the mesh, from 0 to 1, or `None` for everywhere.
    pub at: Option<f32>,
    /// How strong it is, from 0 to 1.
    pub strength: f32,
}

impl MeshLight {
    /// The light as the GPU reads it: where, how strong, and 1 for everywhere.
    pub(crate) fn packed(self) -> [f32; 4] {
        [
            self.at.unwrap_or(0.0),
            self.strength,
            f32::from(u8::from(self.at.is_none())),
            0.0,
        ]
    }
}

/// One mesh on screen: the tile and widget it belongs to, and its place.
#[derive(Debug, Clone)]
pub(crate) struct DrawnMesh {
    pub key: (u32, usize),
    pub instance: MeshInstance,
    pub mesh: Arc<FaceMesh>,
}

#[cfg(test)]
mod tests;
