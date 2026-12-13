//! Send and Receive (MT-ROUTE-05): a named link, joined as a cable by the
//! control thread before the graph compiles (ADR-0083, routing.md, Send and
//! receive). Neither module runs while joined. An unjoined Receive runs, and
//! outputs 0.

use loom_core::{
    Channels, DataDefault, DataKind, DataSlotSpec, LinkEnd, LinkState, Module, ModuleDescriptor, ModuleRole, Panel,
    PanelRead, PortDefault, PortIo, PortSpec, ProcessContext, SignalType, TextSpec, Widget,
};

/// The most characters a link's name holds.
pub const MAX_NAME: usize = 32;

/// The name of a new Send or Receive, so a new pair joins at once.
const DEFAULT_NAME: &str = "send";

/// The readout's width in grid units: the widest a readout with its own
/// text may be, so "No send named drums" fits (panel-widgets.md, Readout).
const READOUT_UNITS: u8 = 12;
/// The panel's width: the readout with a unit of room on each side, so its
/// box does not touch the tile's border.
const PANEL_UNITS: u8 = READOUT_UNITS + 2;

/// The name slot both ends have, first.
const fn name_slot(description: &'static str) -> DataSlotSpec {
    DataSlotSpec {
        name: "name",
        label: "Name",
        description,
        kind: DataKind::Text(TextSpec {
            max_chars: MAX_NAME,
            formula: false,
        }),
        saved: true,
        default: DataDefault::Text(DEFAULT_NAME),
    }
}

/// `loom.route.send`: gives its input to every Receive of its name.
pub static SEND: ModuleDescriptor = ModuleDescriptor {
    id: "loom.route.send",
    version: 1,
    name: "Send",
    category: "Route",
    family: loom_core::Family::LevelAndRouting,
    description: "Passes its input, with no cable, to every Receive of the same name on this level of the patch. \
                  The name is set in the inspector.",
    inputs: &[PortSpec {
        name: "in",
        label: "In",
        signal: SignalType::Audio,
        description: "The signal every Receive of this name plays.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    outputs: &[],
    params: &[],
    role: ModuleRole::Link {
        create: |_| Box::new(SendEnd),
        end: LinkEnd::Send,
    },
    panel: Panel::new(
        PANEL_UNITS,
        2,
        &[Widget::readout_text(1, 0, READOUT_UNITS, "name", send_readout)],
    )
    .spoken(send_spoken),
    displays: &[],
    data: &[name_slot(
        "The name of the link, at most 32 characters. Every Receive of this name on this level plays the input.",
    )],
    roles: &[],
};

/// `loom.route.receive`: plays the input of the Send of its name.
pub static RECEIVE: ModuleDescriptor = ModuleDescriptor {
    id: "loom.route.receive",
    version: 1,
    name: "Receive",
    category: "Route",
    family: loom_core::Family::LevelAndRouting,
    description: "Plays the input of the Send of the same name on this level of the patch, as a cable would. \
                  With no Send of its name, it outputs 0.",
    inputs: &[],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "What the Send of this name takes in. 0 with no Send of the name.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[],
    role: ModuleRole::Link {
        create: |_| Box::new(ReceiveEnd),
        end: LinkEnd::Receive,
    },
    panel: Panel::new(
        PANEL_UNITS,
        2,
        &[Widget::readout_text(1, 0, READOUT_UNITS, "name", receive_readout)],
    )
    .spoken(receive_spoken),
    displays: &[],
    data: &[name_slot(
        "The name of the Send to play, at most 32 characters, on this level of the patch.",
    )],
    roles: &[],
};

/// The link's name: the slot's text, or the default while the slot is at
/// its default.
fn name_of<'a>(read: &PanelRead<'a>) -> &'a str {
    read.data
        .first()
        .and_then(loom_core::SlotData::text)
        .unwrap_or(DEFAULT_NAME)
}

/// The Send's readout (routing.md, Send and receive, rule 10).
pub(crate) fn send_readout(read: &PanelRead<'_>) -> String {
    let name = name_of(read);
    match read.link {
        Some(LinkState::NoName) => "No name".to_string(),
        Some(LinkState::SendTaken) => format!("{name}: used by another send"),
        Some(LinkState::Send { receives: 0 }) => format!("{name} → none"),
        Some(LinkState::Send { receives }) => format!("{name} → {receives}"),
        _ => name.to_string(),
    }
}

/// The Send's spoken line (rule 10).
pub(crate) fn send_spoken(read: &PanelRead<'_>) -> String {
    let name = name_of(read);
    match read.link {
        Some(LinkState::Send { receives: 0 }) => format!("Send {name}: no receives"),
        Some(LinkState::Send { receives: 1 }) => format!("Send {name}: 1 receive"),
        Some(LinkState::Send { receives }) => format!("Send {name}: {receives} receives"),
        _ => format!("Send {}", send_readout(read)),
    }
}

/// The Receive's readout (rule 10).
pub(crate) fn receive_readout(read: &PanelRead<'_>) -> String {
    let name = name_of(read);
    match read.link {
        Some(LinkState::NoName) => "No name".to_string(),
        Some(LinkState::Joined) => format!("← {name}"),
        Some(LinkState::NoSend) => format!("No send named {name}"),
        _ => name.to_string(),
    }
}

/// The Receive's spoken line (rule 10).
pub(crate) fn receive_spoken(read: &PanelRead<'_>) -> String {
    match read.link {
        Some(LinkState::Joined) => format!("Receive {}", name_of(read)),
        _ => format!("Receive: {}", receive_readout(read)),
    }
}

/// A Send, which has no outputs, so it never feeds anything.
#[derive(Clone)]
struct SendEnd;

impl Module for SendEnd {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, _io: &mut PortIo<'_>) {}
}

/// A Receive runs only while no Send plays to it, so it outputs 0 (rule 5).
#[derive(Clone)]
struct ReceiveEnd;

impl ReceiveEnd {
    const OUT: usize = loom_core::output_index!(RECEIVE, "out");
}

impl Module for ReceiveEnd {
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        io.output(Self::OUT).fill(0.0);
    }
}

#[cfg(test)]
mod tests;
