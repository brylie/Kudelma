//! Display values and probes: one group of [`Controller`]'s methods.

use super::*;

/// # Display values and probes
///
/// What the engine shows back: display values, live modulated values, and
/// probes for meters and scopes (`docs/design/telemetry.md`).
impl Controller {
    /// Display value `index` of a module, as of the last block the engine
    /// ran, for a light on its panel (ADR-0013). `None` if the module does
    /// not exist or has no such value. A module the engine has not run yet
    /// reads 0. Reading a trigger value clears it (see [`DisplayReader::read`]).
    pub fn display(&self, module: ModuleId, index: usize) -> Option<f32> {
        self.display_source(module, index)
            .map(|source| self.display_reader().read(source))
    }

    /// Copies a module's read-out, as of the last block in which it changed,
    /// into `words` (telemetry.md, Module read-outs). Returns true when it
    /// is newer than the last call, so a face rebuilds its picture only
    /// then. False, and `words` untouched, for a module with no read-out.
    /// Never waits. Call it from one thread.
    pub fn readout(&self, module: ModuleId, words: &mut [u32]) -> bool {
        let Some(store) = self.readouts.get(&module) else {
            return false;
        };
        let fresh = store.update();
        store.read(words);
        fresh
    }

    /// The live value of a modulated parameter: the last frame of the
    /// latest block, as a position from 0 to 1, before any module input
    /// adds to it. `None` when the parameter is not modulated, has no cell
    /// (see [`CompileReport::without_live_value`]), or the engine has not
    /// swapped in the schedule that gives it one yet. Never waits.
    pub fn modulated(&self, module: ModuleId, param: usize) -> Option<f32> {
        self.live.modulated(module, param)
    }

    /// Where display value `index` of a module lives, for reading it with a
    /// [`DisplayReader`] on another thread. `None` if the module does not
    /// exist or has no such value.
    pub fn display_source(&self, module: ModuleId, index: usize) -> Option<DisplaySource> {
        let node = self.graph.nodes.get(&module)?;
        let slot = node.slot?;
        let spec = node.descriptor.displays.get(index)?;
        Some(DisplaySource::new(slot, module.0, index, spec.kind))
    }

    /// A handle that reads display values from any thread.
    pub fn display_reader(&self) -> DisplayReader {
        self.live.display_reader()
    }

    /// Starts watching an output port. The engine sends its telemetry from
    /// the next [`Controller::commit`] on (FR-VIS-04).
    ///
    /// Probes are view state: they are not part of the graph and are not
    /// saved in patches. Removing the module removes its probes.
    ///
    /// `target` is an output, or the transport's bar or beat phase
    /// ([`ProbeTarget`]); an [`OutputRef`] converts into one.
    pub fn add_probe(&mut self, target: impl Into<ProbeTarget>, kind: ProbeKind) -> Result<ProbeId, LoomError> {
        let target = target.into();
        if let ProbeTarget::Output(output) = target {
            self.check_output(output)?;
        }
        let id = self.probes.add(target, kind);
        self.mark_dirty();
        Ok(id)
    }

    /// Starts watching two outputs as one, so a sample of `x_output` is never
    /// paired with a sample of `y_output` from another block
    /// (`docs/design/telemetry.md`, Paired probes). `y_input` is the input that
    /// feeds `y_output`, if there is one: with no cable in it and a stereo
    /// `x_output`, the pair reads the two sides of `x_output`. It must be an
    /// input of the module `y_output` belongs to, so it cannot outlive the pair.
    ///
    /// Remove it with [`Controller::remove_probe`].
    pub fn add_probe_pair(
        &mut self,
        x_output: OutputRef,
        y_output: OutputRef,
        y_input: Option<InputRef>,
    ) -> Result<ProbeId, LoomError> {
        self.check_output(x_output)?;
        self.check_output(y_output)?;
        // A wrong input would read as one with no cable, and the pair would
        // silently draw the two sides of `x_output`.
        if let Some(input) = y_input {
            self.check_input(input)?;
            if input.module != y_output.module {
                return Err(LoomError::NoSuchPort {
                    module: y_output.module,
                    direction: "input",
                    port: input.port.to_string(),
                });
            }
        }
        let id = self.probes.add_pair(PairProbe::Ports {
            x: x_output,
            y: y_output,
            y_input,
        });
        self.mark_dirty();
        Ok(id)
    }

    /// Starts watching a module's own state as points, for an XY scope bound
    /// to its state (`docs/design/telemetry.md`, State probes). The points
    /// come from its first voice, as its display values do, and arrive as
    /// [`PairChunk`](crate::PairChunk)s of kind
    /// [`PairKind::State`](crate::PairKind::State).
    ///
    /// Remove it with [`Controller::remove_probe`].
    pub fn add_state_probe(&mut self, module: ModuleId) -> Result<ProbeId, LoomError> {
        self.node(module)?;
        let id = self.probes.add_pair(PairProbe::State(module));
        self.mark_dirty();
        Ok(id)
    }

    /// True if this probe is a paired probe or a state probe that still exists.
    pub fn has_probe_pair(&self, id: ProbeId) -> bool {
        self.probes.pairs().contains_key(&id)
    }

    /// Stops watching a port or a pair, from the next [`Controller::commit`]
    /// on. Telemetry already in the queues may still arrive.
    pub fn remove_probe(&mut self, id: ProbeId) -> Result<(), LoomError> {
        self.probes.remove(id).ok_or(LoomError::UnknownProbe(id))?;
        self.mark_dirty();
        Ok(())
    }

    /// What a probe watches, and its kind.
    pub fn probe(&self, id: ProbeId) -> Option<(ProbeTarget, ProbeKind)> {
        self.probes.get(id)
    }

    /// Every probe, sorted by ID.
    pub fn probes(&self) -> impl Iterator<Item = (ProbeId, ProbeTarget, ProbeKind)> + '_ {
        self.probes.iter()
    }
}

/// The ports the UI watches, by probe id (FR-VIS-04). View state: not part
/// of the graph, and not saved.
pub(super) struct Probes {
    watched: BTreeMap<ProbeId, (ProbeTarget, ProbeKind)>,
    /// The pairs the UI watches, sharing the IDs.
    pairs: BTreeMap<ProbeId, PairProbe>,
    /// The id the next probe gets.
    next: u32,
}

impl Probes {
    /// No probes yet.
    pub(super) fn new() -> Self {
        Self {
            watched: BTreeMap::new(),
            pairs: BTreeMap::new(),
            next: 1,
        }
    }

    /// Watches `target`, and returns the new probe's id.
    pub(super) fn add(&mut self, target: ProbeTarget, kind: ProbeKind) -> ProbeId {
        let id = ProbeId(self.next);
        self.next += 1;
        self.watched.insert(id, (target, kind));
        id
    }

    /// Watches a pair, and returns the new probe's id.
    pub(super) fn add_pair(&mut self, pair: PairProbe) -> ProbeId {
        let id = ProbeId(self.next);
        self.next += 1;
        self.pairs.insert(id, pair);
        id
    }

    /// Stops a probe or a pair. Returns `None` for an unknown id.
    pub(super) fn remove(&mut self, id: ProbeId) -> Option<()> {
        let port = self.watched.remove(&id).map(|_| ());
        let pair = self.pairs.remove(&id).map(|_| ());
        port.or(pair)
    }

    /// Every pair, as the compiler takes them.
    pub(super) fn pairs(&self) -> &BTreeMap<ProbeId, PairProbe> {
        &self.pairs
    }

    /// Stops every probe on a module's outputs, for a removed module.
    pub(super) fn remove_on(&mut self, module: ModuleId) {
        self.watched
            .retain(|_, (target, _)| target.output().is_none_or(|from| from.module != module));
        self.pairs.retain(|_, pair| pair.modules().all(|m| m != module));
    }

    /// What a probe watches, and its kind.
    pub(super) fn get(&self, id: ProbeId) -> Option<(ProbeTarget, ProbeKind)> {
        self.watched.get(&id).copied()
    }

    /// Every probe, sorted by id.
    pub(super) fn iter(&self) -> impl Iterator<Item = (ProbeId, ProbeTarget, ProbeKind)> + '_ {
        self.watched.iter().map(|(&id, &(from, kind))| (id, from, kind))
    }

    /// Every probe, as the compiler takes them.
    pub(super) fn as_map(&self) -> &BTreeMap<ProbeId, (ProbeTarget, ProbeKind)> {
        &self.watched
    }
}

/// Values the engine shows back: display values for lights, and live
/// values of modulated parameters, with the cell each one has in the live
/// table (`docs/design/modulation.md`, Live value). The tables are shared
/// with the engine; the cells are assigned here, at each commit.
pub(super) struct LiveValues {
    displays: Arc<DisplayTable>,
    live: Arc<LiveTable>,
    cells: LiveCells,
}

impl LiveValues {
    /// Reads the engine's `displays` and `live` tables. No parameter has a
    /// live cell yet.
    pub(super) fn new(displays: Arc<DisplayTable>, live: Arc<LiveTable>, cells: usize) -> Self {
        Self {
            displays,
            live,
            cells: LiveCells::new(cells),
        }
    }

    /// The live value of parameter `param` of `module`, if it has a cell
    /// and the engine has written it.
    pub(super) fn modulated(&self, module: ModuleId, param: usize) -> Option<f32> {
        let key = live_key(module, param);
        self.live.read(self.cells.cell(key)?, key)
    }

    /// A handle that reads display values from any thread.
    pub(super) fn display_reader(&self) -> DisplayReader {
        DisplayReader::new(self.displays.clone())
    }

    /// Gives cells to the modulated parameters in `keys`, keeping the ones
    /// they had. Returns the cells taken back, for the engine to release,
    /// and how many parameters got no cell because the table is full.
    pub(super) fn assign(&mut self, keys: &[u64]) -> (Vec<u32>, usize) {
        self.cells.assign(keys)
    }

    /// The cell of the parameter with `key`, if it has one.
    pub(super) fn cell(&self, key: u64) -> Option<u32> {
        self.cells.cell(key)
    }
}

/// The live-table key of a parameter, as the engine takes it from the fill of
/// voice 1, left side.
fn live_key(module: ModuleId, param: usize) -> u64 {
    crate::compile::FillKey::new(module, param, 0).live()
}

#[cfg(test)]
mod tests;
