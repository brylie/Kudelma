//! The pipeline for faces' meshes (ADR-0119): one buffer of points for each
//! mesh on screen, sent when the mesh changes and at no other time. A light
//! that moves over one is a buffer of its own, of four numbers a mesh.

use super::OverlayPart;
use crate::face::mesh::{DrawnMesh, FaceMesh, MeshInstance, MeshLight};
use kudelma_ui::paint::InstanceBuffer;
use std::rc::Rc;
use std::sync::Arc;
use wgpu::util::DeviceExt as _;

/// The mesh shader's source: the UI layer's paint shaders, which hold the
/// globals, then the mesh's own stages.
pub(super) fn shader() -> String {
    [kudelma_ui::paint::SHADER, include_str!("../mesh.wgsl")].concat()
}

/// A point: its brightness and its place on the scale of hues.
const POINT: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Unorm16x2];
/// A mesh's place and colours, in [`MeshInstance`]'s order.
const INSTANCE: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
    1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
    5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4
];
/// The light over it.
const LIGHT: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![9 => Float32x4];

/// The triangles of one size of grid, shared by every mesh of that size.
#[derive(Clone)]
struct Triangles {
    size: [u16; 2],
    count: u32,
    buffer: Rc<wgpu::Buffer>,
}

/// One mesh the graphics card holds.
struct Kept {
    key: (u32, usize),
    mesh: Arc<FaceMesh>,
    points: wgpu::Buffer,
    triangles: Triangles,
}

/// Draws faces' meshes.
pub(super) struct MeshRenderer {
    pipeline: wgpu::RenderPipeline,
    instances: InstanceBuffer,
    lights: OverlayPart,
    /// The meshes last prepared, in the order they are drawn.
    kept: Vec<Kept>,
}

impl MeshRenderer {
    /// The pipeline, for a target of `format`, reading the canvas's globals
    /// through `globals`.
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat, globals: &wgpu::BindGroupLayout) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kudelma-canvas mesh shaders"),
            source: wgpu::ShaderSource::Wgsl(shader().into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kudelma-canvas mesh pipeline layout"),
            bind_group_layouts: &[globals],
            push_constant_ranges: &[],
        });
        let buffer = |stride: usize, step_mode, attributes| wgpu::VertexBufferLayout {
            array_stride: stride as u64,
            step_mode,
            attributes,
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kudelma-canvas meshes"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_mesh"),
                buffers: &[
                    buffer(size_of::<[u16; 2]>(), wgpu::VertexStepMode::Vertex, &POINT),
                    buffer(size_of::<MeshInstance>(), wgpu::VertexStepMode::Instance, &INSTANCE),
                    buffer(size_of::<[f32; 4]>(), wgpu::VertexStepMode::Instance, &LIGHT),
                ],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_mesh"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        Self {
            pipeline,
            instances: InstanceBuffer::new(device, "kudelma-canvas meshes"),
            lights: OverlayPart::new(device, "kudelma-canvas lights on meshes"),
            kept: Vec::new(),
        }
    }

    /// Takes the meshes to draw. One the card holds already is not sent
    /// again, and one no longer drawn is dropped.
    pub(super) fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, meshes: &[DrawnMesh]) {
        let mut held = std::mem::take(&mut self.kept);
        for drawn in meshes {
            let found = held.iter().position(|kept| kept.key == drawn.key);
            let kept = match found.map(|index| held.swap_remove(index)) {
                // One pointer or the same points: a setting that the picture
                // does not read gives a new mesh of the same points.
                Some(kept) if kept.mesh == drawn.mesh => kept,
                Some(mut kept) if kept.mesh.size() == drawn.mesh.size() => {
                    crate::stats::count(crate::stats::Counter::MeshUploads);
                    queue.write_buffer(&kept.points, 0, bytemuck::cast_slice(drawn.mesh.points()));
                    kept.mesh = drawn.mesh.clone();
                    kept
                }
                _ => {
                    let size = drawn.mesh.size();
                    let mut all = self.kept.iter().chain(&held).map(|kept| &kept.triangles);
                    let triangles = all.find(|triangles| triangles.size == size).cloned();
                    keep(device, drawn, triangles)
                }
            };
            self.kept.push(kept);
        }
        let instances: Vec<MeshInstance> = meshes.iter().map(|drawn| drawn.instance).collect();
        self.instances.upload(device, queue, &instances);
    }

    /// Takes the lights over the meshes last prepared: none on a mesh that
    /// `lights` does not name. Returns whether any changed.
    pub(super) fn light(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, lights: &[MeshLight]) -> bool {
        let of = |kept: &Kept| lights.iter().find(|light| light.key == kept.key);
        let packed: Vec<[f32; 4]> = (self.kept.iter())
            .map(|kept| of(kept).map_or([0.0; 4], |light| light.packed()))
            .collect();
        self.lights.upload(device, queue, &packed)
    }

    /// Draws the meshes last prepared. The canvas's globals are bound as
    /// group 0 already, and stay so.
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.kept.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(1, self.instances.slice());
        pass.set_vertex_buffer(2, self.lights.buffer.slice());
        for (index, kept) in (0..).zip(&self.kept) {
            pass.set_vertex_buffer(0, kept.points.slice(..));
            pass.set_index_buffer(kept.triangles.buffer.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..kept.triangles.count, 0, index..index + 1);
        }
    }
}

/// New buffers for a mesh, with the `triangles` of another of its size.
fn keep(device: &wgpu::Device, drawn: &DrawnMesh, triangles: Option<Triangles>) -> Kept {
    crate::stats::count(crate::stats::Counter::MeshUploads);
    let points = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("kudelma-canvas mesh"),
        contents: bytemuck::cast_slice(drawn.mesh.points()),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
    });
    let triangles = triangles.unwrap_or_else(|| {
        let size = drawn.mesh.size();
        let indices = FaceMesh::triangles(size);
        Triangles {
            size,
            count: indices.len() as u32,
            buffer: Rc::new(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("kudelma-canvas mesh triangles"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            })),
        }
    });
    Kept {
        key: drawn.key,
        mesh: drawn.mesh.clone(),
        points,
        triangles,
    }
}
