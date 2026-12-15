//! What a patch's top level shows: its tiles, at the place and size they
//! have on the canvas, and the pairs of tiles that are connected.

use loom_core::{Controller, Graph, ModuleId, ModuleNames, ModuleRole, OutputRef, SignalType};
use loom_patch::hierarchy::behind::Behind;
use loom_patch::hierarchy::{Hidden, ModuleNumbers, no_part_text};
use loom_patch::placement::{PlacedTile, Sources, Spacing, place};
use loom_patch::{Direction, Hierarchy, ModulePath, PreparedPatch, Tile};
use loom_style::SignalRole;
use loom_style::tile::{COLUMN_GAP, ROW_GAP, TILE_WIDTH, grown_size, tile_size, tile_size_of};
use loom_ui_core::{Point, Rect, Size};
use std::collections::BTreeMap;

/// The icon of a sub-patch's tile.
const SUB_PATCH_ICON: &str = "sub_patch";
/// The panel of a module this build does not know, in grid units.
const UNKNOWN_PANEL: (u8, u8) = (10, 4);
/// The width of an empty slot's note, in grid units.
const NOTE_WIDTH: u8 = 10;
/// The fewest rows an empty slot's note has.
const NOTE_ROWS: usize = 3;

/// One tile of the level.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelTile {
    /// Its module's ID in the running graph.
    pub id: u32,
    /// Its name, without the number.
    pub name: String,
    /// The number that tells it from another module of its type.
    pub number: Option<u32>,
    /// The name of its family's icon, if it has one to show.
    pub icon: Option<&'static str>,
    /// Its place and size on the canvas.
    pub bounds: Rect,
    /// True for a sub-patch.
    pub sub_patch: bool,
}

impl LevelTile {
    /// The whole name, such as "Filter" or "Envelope 5".
    pub fn title(&self) -> String {
        match self.number {
            Some(number) => format!("{} {number}", self.name),
            None => self.name.clone(),
        }
    }
}

/// What connects two tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkKind {
    /// Cables, of the first one's signal.
    Cable {
        /// True when any of them carries stereo.
        stereo: bool,
    },
    /// Modulation.
    Modulation {
        /// True when any of it is on.
        enabled: bool,
    },
}

/// A pair of connected tiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    /// The source tile.
    pub from: u32,
    /// The target tile.
    pub to: u32,
    /// What connects them.
    pub kind: LinkKind,
    /// The signal of the source, which colours a cable.
    pub signal: SignalRole,
}

/// The top level of a patch.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Level {
    /// Its tiles, by ID.
    pub tiles: Vec<LevelTile>,
    /// One link per pair of tiles joined by cables, then one per pair
    /// joined by modulation, each in the order of their IDs.
    pub links: Vec<Link>,
}

/// A tile before it has a place.
struct Shape {
    tile: LevelTile,
    sink: bool,
}

/// Reads the facts one level's tiles and links come from.
struct Reader<'a> {
    controller: &'a Controller,
    graph: &'a Graph,
    hierarchy: &'a Hierarchy,
    hidden: Hidden<'a>,
    behind: Behind<'a>,
    level: ModulePath,
}

impl Level {
    /// Reads the top level of a prepared patch.
    pub fn new(prepared: &PreparedPatch) -> Self {
        let hierarchy = &prepared.hierarchy;
        let mut positions = BTreeMap::new();
        let mut sizes = BTreeMap::new();
        for (id, layout) in hierarchy.layouts(&prepared.patch) {
            if let Some(at) = layout.position {
                positions.insert(id.0, at);
            }
            if let Some(size) = layout.size {
                sizes.insert(id.0, size);
            }
        }
        let controller = &prepared.parts.controller;
        let graph = controller.graph();
        let reader = Reader {
            controller,
            graph,
            hierarchy,
            hidden: hierarchy.hidden(),
            behind: Behind::new(hierarchy, graph),
            level: ModulePath::root(),
        };
        let shapes = reader.shapes(&sizes);
        reader.place(&shapes, &mut positions);
        let tiles = shapes.into_iter().map(|mut shape| {
            if let Some(&(x, y)) = positions.get(&shape.tile.id) {
                shape.tile.bounds.x = x;
                shape.tile.bounds.y = y;
            }
            shape.tile
        });
        Self {
            tiles: tiles.collect(),
            links: reader.links(),
        }
    }
}

impl Reader<'_> {
    /// Every tile the level shows, by ID, at no place yet.
    fn shapes(&self, sizes: &BTreeMap<u32, (u8, u8)>) -> Vec<Shape> {
        let names = ModuleNumbers::new(self.graph, self.hierarchy);
        let mut shapes: Vec<Shape> = Vec::new();
        for (id, node) in self.graph.nodes() {
            if self.hierarchy.level_of(id) != self.level || self.hidden.contains(id) {
                continue;
            }
            let d = node.descriptor;
            let known = node.unknown.is_none();
            let least = if known {
                let panel = d.panel_size(&node.params);
                tile_size_of(d.inputs.len(), d.outputs.len(), panel, d.panel.beside_ports)
            } else {
                tile_size(
                    node.input_count(),
                    node.output_count(),
                    UNKNOWN_PANEL.0,
                    UNKNOWN_PANEL.1,
                )
            };
            let size = match sizes.get(&id.0) {
                Some(&saved) if known && d.is_growable(&node.params) => grown_size(least, saved),
                _ => least,
            };
            let (name, number) = names.parts(id);
            shapes.push(Shape {
                sink: matches!(d.role, ModuleRole::AudioOutput),
                tile: LevelTile {
                    id: id.0,
                    name,
                    number,
                    icon: known.then(|| d.family.icon()),
                    bounds: Rect::new(Point::ORIGIN, size),
                    sub_patch: false,
                },
            });
        }
        for (id, tile) in self.hierarchy.structural_tiles(&self.level) {
            if !self.hidden.contains(id)
                && let Some(shape) = self.structural(id, &tile, sizes.get(&id.0).copied())
            {
                shapes.push(shape);
            }
        }
        shapes.sort_by_key(|shape| shape.tile.id);
        shapes
    }

    /// A sub-patch's, a port's, or a slot's tile.
    // edge: reads a port tile's kind (ADR-0080).
    #[allow(clippy::disallowed_methods)]
    fn structural(&self, id: ModuleId, tile: &Tile, saved: Option<(u8, u8)>) -> Option<Shape> {
        let mut sink = false;
        let (size, icon) = match tile {
            Tile::Module => return None,
            Tile::Instance(_) => {
                let (inputs, outputs) = self.hierarchy.instance_ports(id);
                let (width, height) = self.hierarchy.surface_size(self.graph, id)?;
                (
                    tile_size(inputs.len(), outputs.len(), width, height),
                    Some(SUB_PATCH_ICON),
                )
            }
            Tile::Port(direction, _) => {
                sink = matches!(direction, Direction::Output);
                let d = self.controller.registry().resolve(direction.kind()).ok();
                let (width, height) = d.map_or((10, 2), |d| d.panel_size(&[]));
                let (inputs, outputs) = if sink { (1, 0) } else { (0, 1) };
                let family = d.map_or(loom_core::Family::Interface, |d| d.family);
                (tile_size(inputs, outputs, width, height), Some(family.icon()))
            }
            Tile::Slot(_) => {
                let state = self.hierarchy.slot(id)?;
                let part = self.hierarchy.part_of_slot(id);
                let node = part.and_then(|part| self.graph.node(part));
                let (inputs, outputs) = (state.role.inputs.len(), state.role.outputs.len());
                let (panel, beside) = match (part, node) {
                    (_, Some(node)) => {
                        let d = node.descriptor;
                        (d.panel_size(&node.params), d.panel.beside_ports)
                    }
                    (Some(part), None) => (self.hierarchy.surface_size(self.graph, part)?, false),
                    (None, None) => {
                        let rows = no_part_text(state.role).split_inclusive(". ").count();
                        let rows = u8::try_from(rows.max(NOTE_ROWS)).unwrap_or(u8::MAX);
                        ((NOTE_WIDTH, rows), false)
                    }
                };
                let least = tile_size_of(inputs, outputs, panel, beside);
                let size = match (saved, node) {
                    (Some(saved), Some(node)) if node.descriptor.is_growable(&node.params) => grown_size(least, saved),
                    _ => least,
                };
                (size, node.map(|node| node.descriptor.family.icon()))
            }
        };
        Some(Shape {
            sink,
            tile: LevelTile {
                id: id.0,
                name: self.hierarchy.tile_name(id).unwrap_or_default(),
                number: None,
                icon,
                bounds: Rect::new(Point::ORIGIN, size),
                sub_patch: matches!(tile, Tile::Instance(_)),
            },
        })
    }

    /// Places the tiles with no saved position, as the app does when it
    /// opens the patch (auto-placement.md).
    fn place(&self, shapes: &[Shape], positions: &mut BTreeMap<u32, (f32, f32)>) {
        if shapes.iter().all(|shape| positions.contains_key(&shape.tile.id)) {
            return;
        }
        let tiles: BTreeMap<u32, PlacedTile> = shapes
            .iter()
            .map(|shape| {
                let Size { width, height } = shape.tile.bounds.size();
                let sink = shape.sink;
                (shape.tile.id, PlacedTile { width, height, sink })
            })
            .collect();
        let mut sources: Sources = tiles.keys().map(|&id| (id, Vec::new())).collect();
        for cable in self.hierarchy.level_cables(self.graph, &self.level) {
            let (Some((from, _)), Some((to, port))) = (self.port(&cable.from, false), self.port(&cable.to, true))
            else {
                continue;
            };
            if from != to
                && tiles.contains_key(&from)
                && let Some(list) = sources.get_mut(&to)
            {
                list.push((port, from));
            }
        }
        let spacing = Spacing {
            column_gap: COLUMN_GAP,
            gap: ROW_GAP,
            min_width: TILE_WIDTH,
        };
        place(&tiles, sources, spacing, positions);
    }

    /// The tile an end of a cable is on, and its port's place there.
    // edge: reads the port names a patch saves (ADR-0080).
    #[allow(clippy::disallowed_methods)]
    fn port(&self, (lid, name): &(u32, String), input: bool) -> Option<(u32, usize)> {
        let id = self.hierarchy.id_at(&self.level, *lid)?;
        let index = if let Some(node) = self.graph.node(id) {
            if input {
                node.input_index(name)
            } else {
                node.output_index(name)
            }
        } else {
            match self.hidden.tile(self.graph, id)? {
                Tile::Instance(_) => {
                    let (inputs, outputs) = self.hierarchy.instance_ports(id);
                    let ports = if input { inputs } else { outputs };
                    ports.iter().position(|(_, port)| port == name)
                }
                Tile::Slot(_) => {
                    let role = self.hierarchy.slot(id)?.role;
                    let ports = if input { role.inputs } else { role.outputs };
                    ports.iter().position(|port| port.name == name)
                }
                Tile::Port(direction, _) => (matches!(direction, Direction::Output) == input).then_some(0),
                Tile::Module => None,
            }
        };
        Some((id.0, index?))
    }

    /// The module output that a cable's source end stands for.
    // edge: reads the port names a patch saves (ADR-0080).
    #[allow(clippy::disallowed_methods)]
    fn source(&self, end: &(u32, String)) -> Option<OutputRef> {
        let (module, name) = self.behind.source(&self.level, end)?;
        Some(OutputRef {
            module,
            port: self.graph.node(module)?.output_index(&name)?,
        })
    }

    /// The signal a cable's source end carries, as the canvas colours it.
    fn signal(&self, end: &(u32, String)) -> SignalRole {
        let slot = self.hierarchy.id_at(&self.level, end.0).and_then(|id| {
            let role = self.hierarchy.slot(id)?.role;
            role.outputs
                .iter()
                .find(|port| port.name == end.1)
                .map(|port| port.signal)
        });
        let signal = slot.or_else(|| {
            let source = self.source(end)?;
            let outputs = self.graph.node(source.module)?.descriptor.outputs;
            outputs.get(source.port).map(|port| port.signal)
        });
        match signal.unwrap_or(SignalType::Modulation) {
            SignalType::Audio => SignalRole::Audio,
            SignalType::Modulation => SignalRole::Modulation,
            SignalType::Pitch => SignalRole::Pitch,
            SignalType::Gate => SignalRole::Gate,
            SignalType::Phase => SignalRole::Phase,
        }
    }

    /// The pairs of connected tiles.
    fn links(&self) -> Vec<Link> {
        let mut cables: BTreeMap<(u32, u32), Link> = BTreeMap::new();
        for cable in self.hierarchy.level_cables(self.graph, &self.level) {
            let (Some((from, _)), Some((to, _))) = (self.port(&cable.from, false), self.port(&cable.to, true)) else {
                continue;
            };
            let report = self.controller.last_report();
            let wide = self
                .source(&cable.from)
                .is_some_and(|source| report.width(source).sides == 2);
            let link = cables.entry((from, to)).or_insert_with(|| Link {
                from,
                to,
                kind: LinkKind::Cable { stereo: false },
                signal: self.signal(&cable.from),
            });
            if let LinkKind::Cable { stereo } = &mut link.kind {
                *stereo |= wide;
            }
        }
        let mut modulation: BTreeMap<(u32, u32), Link> = BTreeMap::new();
        for (_, assignment, shown) in self.hierarchy.level_assignments(self.graph, &self.level) {
            let (Some((from, _)), Some(to)) = (
                self.port(&shown.source, false),
                self.hierarchy.id_at(&self.level, shown.target.0),
            ) else {
                continue;
            };
            let link = modulation.entry((from, to.0)).or_insert_with(|| Link {
                from,
                to: to.0,
                kind: LinkKind::Modulation { enabled: false },
                signal: self.signal(&shown.source),
            });
            if let LinkKind::Modulation { enabled } = &mut link.kind {
                *enabled |= assignment.enabled;
            }
        }
        cables.into_values().chain(modulation.into_values()).collect()
    }
}
