//! Which cables two modules could have: the marks on their ports and the
//! function that matches them (`docs/design/join.md`).
//!
//! Nothing here knows the graph, a sub-patch, or the canvas. The caller
//! hands in the ports of two tiles, the ones a player sees, with each
//! sub-patch jack already given the mark of the port behind it.

use crate::descriptor::{ModuleDescriptor, PortSpec};
use crate::signal::SignalType;
use crate::{KudelmaError, Registry};

/// What a port is for when two modules are joined. Names are never
/// compared, so a module says which of its ports is a note's pitch
/// ([`JoinMarks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum JoinMark {
    /// Nothing a join connects, or a port whose module has only one audio
    /// port on that side: that port is the main sound without a mark.
    #[default]
    None,
    /// A note's pitch.
    NotePitch,
    /// A note's gate.
    NoteGate,
    /// A note's velocity.
    NoteVelocity,
    /// A note's pressure.
    NotePressure,
    /// A note's timbre.
    NoteTimbre,
    /// The module's main sound, or one of several inputs for it.
    MainSound,
}

impl JoinMark {
    /// The parts of a note, in the order they are offered and named.
    pub const NOTE: [Self; 5] = [
        Self::NotePitch,
        Self::NoteGate,
        Self::NoteVelocity,
        Self::NotePressure,
        Self::NoteTimbre,
    ];

    /// True when a port with this signal can be this.
    fn fits(self, signal: SignalType) -> bool {
        match self {
            Self::None => false,
            Self::NotePitch => signal == SignalType::Pitch,
            Self::NoteGate => signal == SignalType::Gate,
            Self::NoteVelocity | Self::NotePressure | Self::NoteTimbre => signal == SignalType::Modulation,
            Self::MainSound => signal == SignalType::Audio,
        }
    }
}

/// One port of a tile, as a join sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoinPort {
    /// The port's place in the tile's list of inputs or outputs.
    pub index: usize,
    /// What the port is for.
    pub mark: JoinMark,
    /// True for an input that has a cable. Never read on an output, which
    /// can feed many.
    pub taken: bool,
}

/// One cable a join would make: an output of the first tile into an input
/// of the second, by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoinCable {
    /// The output's index on the first tile.
    pub output: usize,
    /// The input's index on the second tile.
    pub input: usize,
}

/// A port's index with what it is for.
pub type MarkedPort = (usize, JoinMark);

/// What the ports of one module are for. Only a module with something to
/// say has one ([`Registry::mark_joins`]); a port that is not listed has no
/// mark.
#[derive(Debug)]
pub struct JoinMarks {
    /// The module.
    pub module: &'static ModuleDescriptor,
    /// The marked inputs. Several can carry the same mark: a join fills
    /// them in the module's order.
    pub inputs: &'static [MarkedPort],
    /// The marked outputs. Each mark is there once.
    pub outputs: &'static [MarkedPort],
}

impl JoinMarks {
    /// What is wrong with these marks, if anything: a port that is not
    /// there or is listed twice, a mark that does not fit its signal, or two
    /// outputs with the same mark.
    fn fault(&self) -> Option<String> {
        let mut faults = [
            ("input", self.module.inputs, self.inputs),
            ("output", self.module.outputs, self.outputs),
        ]
        .into_iter()
        .flat_map(|(side, ports, marked)| {
            marked.iter().enumerate().filter_map(move |(at, &(index, mark))| {
                let Some(port) = ports.get(index) else {
                    return Some(format!("a join mark on {side} {index}, which is not there"));
                };
                let earlier = &marked[..at];
                if earlier.iter().any(|(other, _)| *other == index) {
                    return Some(format!("{side} `{}` has two join marks", port.name));
                }
                if side == "output" && earlier.iter().any(|(_, other)| *other == mark) {
                    return Some(format!("output `{}` repeats the join mark {mark:?}", port.name));
                }
                (!mark.fits(port.signal)).then(|| format!("{side} `{}` cannot be {mark:?}", port.name))
            })
        });
        faults.next()
    }
}

impl Registry {
    /// Adds what the ports of a registered module are for. Fails when a
    /// mark does not fit the module, or the module has marks already.
    pub fn mark_joins(&mut self, marks: &'static JoinMarks) -> Result<(), KudelmaError> {
        let id = marks.module.id;
        let fault = if !self.iter().any(|known| std::ptr::eq(known, marks.module)) {
            Some("join marks for a module that is not registered".to_string())
        } else if self.joins.contains_key(id) {
            Some("join marks given twice".to_string())
        } else {
            marks.fault()
        };
        if let Some(reason) = fault {
            return Err(KudelmaError::InvalidDescriptor {
                id: id.to_string(),
                reason,
            });
        }
        self.joins.insert(id, marks);
        Ok(())
    }

    /// The marks of a module's inputs, one for each, in order.
    pub fn input_marks(&self, module: &ModuleDescriptor) -> Vec<JoinMark> {
        let marked = self.joins.get(module.id).map_or(&[][..], |marks| marks.inputs);
        port_marks(module.inputs, marked)
    }

    /// The marks of a module's outputs, one for each, in order.
    pub fn output_marks(&self, module: &ModuleDescriptor) -> Vec<JoinMark> {
        let marked = self.joins.get(module.id).map_or(&[][..], |marks| marks.outputs);
        port_marks(module.outputs, marked)
    }
}

/// The marks of `ports`, one for each, with the main sound filled in: where
/// no port is marked as it and exactly one port is audio, that one is.
fn port_marks(ports: &[PortSpec], marked: &[MarkedPort]) -> Vec<JoinMark> {
    let mut marks: Vec<JoinMark> = (0..ports.len())
        .map(|index| {
            let own = marked.iter().find(|(port, _)| *port == index);
            own.map_or(JoinMark::None, |(_, mark)| *mark)
        })
        .collect();
    let mut audio = ports
        .iter()
        .enumerate()
        .filter(|(_, port)| port.signal == SignalType::Audio);
    if !marks.contains(&JoinMark::MainSound)
        && let (Some((only, _)), None) = (audio.next(), audio.next())
        && marks[only] == JoinMark::None
    {
        marks[only] = JoinMark::MainSound;
    }
    marks
}

/// The cables a join from a tile with `outputs` to a tile with `inputs`
/// would make, all of them or none.
///
/// One set at a time: the parts of a note that both sides have, and without
/// one the main sound. Where several inputs carry the same mark they stand
/// in rows, as the inputs of a mixer do, and the first row with every input
/// free takes the set. So no set is ever split over two rows, and no cable
/// is replaced.
pub fn join_cables(outputs: &[JoinPort], inputs: &[JoinPort]) -> Vec<JoinCable> {
    let notes = shared(&JoinMark::NOTE, outputs, inputs);
    let set = if notes.is_empty() {
        shared(&[JoinMark::MainSound], outputs, inputs)
    } else {
        notes
    };
    let rows = set
        .iter()
        .map(|mark| inputs.iter().filter(|port| port.mark == *mark).count())
        .min()
        .unwrap_or(0);
    (0..rows)
        .find_map(|row| {
            set.iter()
                .map(|mark| {
                    let output = outputs.iter().find(|port| port.mark == *mark)?;
                    let input = inputs.iter().filter(|port| port.mark == *mark).nth(row)?;
                    (!input.taken).then_some(JoinCable {
                        output: output.index,
                        input: input.index,
                    })
                })
                .collect::<Option<Vec<_>>>()
        })
        .unwrap_or_default()
}

/// The marks of `of` that both an output and an input carry.
fn shared(of: &[JoinMark], outputs: &[JoinPort], inputs: &[JoinPort]) -> Vec<JoinMark> {
    let has = |ports: &[JoinPort], mark: JoinMark| ports.iter().any(|port| port.mark == mark);
    of.iter()
        .copied()
        .filter(|mark| has(outputs, *mark) && has(inputs, *mark))
        .collect()
}

#[cfg(test)]
mod tests;
