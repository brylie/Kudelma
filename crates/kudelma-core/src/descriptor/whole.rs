//! A control of many parameters, which a surface shows whole or not at all
//! (sub-patches.md, Exposing a whole crossing grid; scene.md, On the front
//! panel).

use super::{CrossingSpec, ModuleDescriptor, Widget, WidgetKind};

/// The key that a file names a Scene's controls by.
const SCENES_KEY: &str = "scenes";

/// The names of the parameters that a Scene's item on a panel sets: the scene,
/// and the bar with its two ends, in the order of the keys.
pub const SCENE_PARTS: [&str; 4] = ["scene", "from", "position", "to"];

/// The width and height of a Scene's item on a panel, in grid units. It is the
/// same for one scene and for eight, so a new scene moves nothing else.
pub const SCENE_ITEM_SIZE: (u8, u8) = (25, 9);

/// Where each of [`SCENE_PARTS`] stands on the item, and its size, in grid
/// units: the buttons with their words, From, Position, and To.
pub const SCENE_ITEM_PLACES: [((u8, u8), (u8, u8)); 4] = [
    ((0, 0), (25, 6)),
    ((0, 6), (7, 3)),
    ((7, 6), (11, 3)),
    ((18, 6), (7, 3)),
];

/// A control of a module's panel that a surface has as one item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WholeControl {
    /// A crossing grid.
    Crossings(&'static CrossingSpec),
    /// The buttons and the bar of a Scene.
    Scenes,
}

impl WholeControl {
    /// The key that a file names it by.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Crossings(spec) => spec.key,
            Self::Scenes => SCENES_KEY,
        }
    }

    /// Every parameter it sets, by name.
    pub fn params(self) -> Vec<&'static str> {
        match self {
            Self::Crossings(spec) => spec.params().collect(),
            Self::Scenes => SCENE_PARTS.to_vec(),
        }
    }

    /// The widget that stands for it on a surface.
    pub const fn widget(self) -> WidgetKind {
        match self {
            Self::Crossings(spec) => WidgetKind::Crossings { spec },
            Self::Scenes => WidgetKind::Scenes,
        }
    }
}

impl WidgetKind {
    /// The whole control that this widget is, if it is one.
    pub const fn whole_control(&self) -> Option<WholeControl> {
        match self {
            Self::Crossings { spec } => Some(WholeControl::Crossings(spec)),
            Self::Scenes => Some(WholeControl::Scenes),
            _ => None,
        }
    }
}

impl ModuleDescriptor {
    /// The whole controls of the panel.
    pub fn whole_controls(&self) -> impl Iterator<Item = WholeControl> + use<> {
        let widgets: &'static [Widget] = self.panel.widgets;
        widgets.iter().filter_map(|widget| widget.kind.whole_control())
    }

    /// The whole control whose key is `key`, if the panel has one.
    pub fn whole_control(&self, key: &str) -> Option<WholeControl> {
        self.whole_controls().find(|control| control.key() == key)
    }

    /// True for a module whose own parameters are [`SCENE_PARTS`], as a Scene's
    /// are.
    pub(super) fn has_scene_parts(&self) -> bool {
        self.role.scene_params().is_some_and(|own| {
            own.all()
                .iter()
                .zip(SCENE_PARTS)
                .all(|(&index, name)| self.params.get(index).is_some_and(|p| p.name == name))
        })
    }
}
