//! What a tile's header says of its module: the icon before the name, and the
//! word for the family.

use kudelma_core::{Family, ModuleDescriptor, Node};
use kudelma_picture::TileIcon;
use kudelma_style::{DARK, Icon};

/// The name of the sub-patch's icon, a box inside a box: a sub-patch has
/// no family, so the app names it (visual-system.md, Family icons).
pub const SUB_PATCH_ICON: &str = "sub_patch";

/// The word for the family an icon stands for: the family's name, or
/// "Sub-patch". The word a screen reader hears beside the icon, which is
/// decorative (visual-system.md, Family icons).
pub fn family_word(icon: &str) -> Option<&'static str> {
    if icon == SUB_PATCH_ICON {
        return Some("Sub-patch");
    }
    Family::ALL
        .into_iter()
        .find(|family| family.icon() == icon)
        .map(Family::label)
}

/// The drawing before a module's name in its tile's header and in the
/// inspector's title: the module's own, from the source that the patch map
/// and far zoom read (ADR-0117). A theme changes how it looks and not which
/// one it is.
pub(crate) fn header_icon(node: &Node) -> Option<Icon> {
    TileIcon::of(node).header(node.descriptor.family, &DARK)
}

/// The header's drawing for a tile that stands for module `d` and has no
/// choice of its own, such as a sub-patch's ports.
pub(super) fn kind_icon(d: &ModuleDescriptor) -> Option<Icon> {
    TileIcon::Module(d.id, None).header(d.family, &DARK)
}
