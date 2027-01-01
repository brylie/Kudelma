//! Which cables two modules could have: the marks on their ports and the
//! functions that match them, for two modules side by side
//! (`docs/design/join.md`) and for one that goes into a cable
//! (`docs/design/insert-on-cable.md`).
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
    /// The one control signal that the module shapes. Only a module that
    /// goes into a cable uses it: a join makes no cable for it.
    MainControl,
    /// The one phase that the module shapes, used as [`Self::MainControl`]
    /// is.
    MainPhase,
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

    /// True for a mark that a join reads. The others say only how a cable
    /// goes through a module.
    pub fn joins(self) -> bool {
        !matches!(self, Self::None | Self::MainControl | Self::MainPhase)
    }

    /// True when a port with this signal can be this.
    fn fits(self, signal: SignalType) -> bool {
        match self {
            Self::None => false,
            Self::NotePitch => signal == SignalType::Pitch,
            Self::NoteGate => signal == SignalType::Gate,
            Self::NoteVelocity | Self::NotePressure | Self::NoteTimbre => signal == SignalType::Modulation,
            Self::MainSound => signal == SignalType::Audio,
            Self::MainControl => signal == SignalType::Modulation,
            Self::MainPhase => signal == SignalType::Phase,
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
    /// True for a port that has a cable. A join reads it on an input only,
    /// because an output can feed many. A module that goes into a cable
    /// needs both of its ports free.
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
    in_one_row(&set, outputs, inputs)
}

/// A cable for each mark of `set`, into the first row of `inputs` with every
/// input free. Empty when there is no such row.
fn in_one_row(set: &[JoinMark], outputs: &[JoinPort], inputs: &[JoinPort]) -> Vec<JoinCable> {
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

/// What one cable of the patch carries, for a module that goes into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carried {
    /// The part of a note it is, or [`JoinMark::None`].
    note: JoinMark,
    /// The kind of signal its source sends.
    signal: SignalType,
}

impl Carried {
    /// What a cable carries that leaves an output marked `source`, which
    /// sends `signal`, and goes into an input marked `target`. The output
    /// says first which part of a note it is, then the input. A pitch with
    /// no mark on either end is still a note's pitch.
    pub fn new(source: JoinMark, target: JoinMark, signal: SignalType) -> Self {
        let pitch = if signal == SignalType::Pitch {
            JoinMark::NotePitch
        } else {
            JoinMark::None
        };
        let note = [source, target, pitch]
            .into_iter()
            .find(|mark| JoinMark::NOTE.contains(mark) && mark.fits(signal));
        Self {
            note: note.unwrap_or_default(),
            signal,
        }
    }

    /// The mark of the ports it goes through as one signal, and not as a
    /// part of a note. A pitch and a gate have none.
    fn alone(self) -> Option<JoinMark> {
        match self.signal {
            SignalType::Audio => Some(JoinMark::MainSound),
            SignalType::Modulation => Some(JoinMark::MainControl),
            SignalType::Phase => Some(JoinMark::MainPhase),
            SignalType::Pitch | SignalType::Gate => None,
        }
    }
}

/// How one cable goes through a module: into an input and on from an
/// output, by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Through {
    /// The cable's place in the list that was asked about.
    pub cable: usize,
    /// The input it goes into.
    pub input: usize,
    /// The output that goes on to the cable's old end.
    pub output: usize,
}

/// How a module with `inputs` and `outputs` goes into the cable at `at` of
/// `cables`, which all run between the same two tiles. Empty when it does
/// not fit.
///
/// The parts of a note go through together, those that the module both takes
/// and sends. A module that passes a pitch and a gate needs both there,
/// because a new pitch with the old gate plays wrong notes. Any other cable
/// goes through alone. Only free ports are used, so a module that is wired
/// already is never wired again by accident.
pub fn through_ports(cables: &[Carried], at: usize, inputs: &[JoinPort], outputs: &[JoinPort]) -> Vec<Through> {
    let Some(hit) = cables.get(at) else {
        return Vec::new();
    };
    let passed = shared(&JoinMark::NOTE, outputs, inputs);
    // The cable at `at` stands for its part, where two carry the same one.
    let cable_of = |mark: JoinMark| {
        if hit.note == mark {
            return Some(at);
        }
        cables.iter().position(|cable| cable.note == mark)
    };
    let whole = [JoinMark::NotePitch, JoinMark::NoteGate];
    let split = whole.iter().all(|mark| passed.contains(mark)) && whole.iter().any(|mark| cable_of(*mark).is_none());
    let notes: Vec<JoinMark> = if passed.contains(&hit.note) && !split {
        passed.into_iter().filter(|mark| cable_of(*mark).is_some()).collect()
    } else {
        Vec::new()
    };
    let note = through(&notes, inputs, outputs, cable_of);
    if note.is_empty() {
        let alone: Vec<JoinMark> = hit.alone().into_iter().collect();
        through(&shared(&alone, outputs, inputs), inputs, outputs, |_| Some(at))
    } else {
        note
    }
}

/// The way through a module for each mark of `set`, on free ports, or none.
/// `cable_of` names the cable that carries a mark.
fn through(
    set: &[JoinMark],
    inputs: &[JoinPort],
    outputs: &[JoinPort],
    cable_of: impl Fn(JoinMark) -> Option<usize>,
) -> Vec<Through> {
    let free: Vec<JoinPort> = outputs.iter().filter(|port| !port.taken).copied().collect();
    let ports = in_one_row(set, &free, inputs);
    (set.iter().zip(&ports))
        .filter_map(|(mark, ports)| {
            Some(Through {
                cable: cable_of(*mark)?,
                input: ports.input,
                output: ports.output,
            })
        })
        .collect()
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
