//! Open the patch exactly as stored. Only the prepared engine, MIDI
//! sender and previously resolved control addresses reach the audio thread.
use super::preset::{DEFAULT, MACROS};
use crate::state::Params;
use kudelma_core::{EngineConfig, HostControl, ModuleId, ParamKey, ParamSpec};
use kudelma_modules::ui::MACRO;
use kudelma_patch::{LoadLevel, ModulePath, Patch, PreparedPatch};

const VALUE: ParamKey = kudelma_core::param!(MACRO, "value");

/// The panel keeps the starting positions even after automation moves them.
#[derive(PartialEq)]
pub(crate) struct Details {
    pub(crate) title: String,
    pub(crate) labels: Vec<String>,
    pub(crate) defaults: Params,
    pub(crate) modules: usize,
}

/// The mapping is fixed until a complete patch replaces this one.
struct Binding {
    address: HostControl,
    spec: ParamSpec,
}

/// Everything needed to render one installation. No file, registry or
/// parameter lookup is needed after preparation.
pub(super) struct Graph {
    pub(super) engine: kudelma_core::Engine,
    pub(super) midi: kudelma_core::MidiSender,
    pub(super) revision: u64,
    pub(super) values: Params,
    controls: Vec<Binding>,
}

/// Resolve one macro or continuous panel control at its selected range.
fn bind(
    patch: &mut PreparedPatch,
    module: ModuleId,
    index: usize,
    range: Option<(f32, f32)>,
) -> Option<(Binding, f64)> {
    let node = patch.parts.controller.graph().node(module)?;
    let mut spec = node.control_spec(index)?;
    if let Some((lo, hi)) = range {
        spec.min = spec.min.max(lo);
        spec.max = spec.max.min(hi);
    }
    if spec.min >= spec.max {
        return None;
    }
    let position = spec.normalize(*node.params.get(index)?);
    let address = patch.parts.host_control(module, index)?;
    Some((Binding { address, spec }, f64::from(position)))
}

/// The desktop settles widgets in reading order. Their bindings address
/// the exposure list by name, and a flowing panel follows that list directly.
fn panel_order(patch: &PreparedPatch, root: &ModulePath) -> Vec<usize> {
    let items = patch.hierarchy.surface_items(root);
    let Some(panel) = patch.hierarchy.panel_at(root) else {
        return (0..items.len()).collect();
    };
    let indices: std::collections::BTreeMap<_, _> = items.iter().enumerate().map(|(i, item)| (&item.name, i)).collect();
    panel
        .widgets
        .iter()
        .filter_map(|widget| indices.get(&widget.bind).copied())
        .collect()
}

/// Explicit Macro modules take priority. A patch with an authored front
/// panel and no macros can still be played from its continuous controls.
fn controls(patch: &mut PreparedPatch, info: &mut Details) -> Vec<Binding> {
    let mut result = Vec::new();
    let root = ModulePath::root();
    let mut targets = Vec::new();
    for stored in &patch.patch.modules {
        if let Some(module) = patch.hierarchy.id_at(&root, stored.id)
            && let Some(n) = patch.parts.controller.graph().node(module)
            && n.descriptor.id == MACRO.id
        {
            targets.push((stored.id, module, n.label.clone()));
        }
    }
    targets.sort_by_key(|t| t.0);
    if !targets.is_empty() {
        for (_, module, label) in targets.into_iter().take(MACROS) {
            if let Some((binding, value)) = bind(patch, module, VALUE.index(), None) {
                info.defaults[result.len()] = value;
                info.labels.push(
                    label
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| format!("Macro {}", result.len() + 1)),
                );
                result.push(binding);
            }
        }
        return result;
    }
    let mut seen = Vec::new();
    for i in panel_order(patch, &root) {
        let control = &patch.hierarchy.surface_items(&root)[i];
        let graph = patch.parts.controller.graph();
        let Some((module, index)) = patch.hierarchy.exposed_parameter(graph, &root, control) else {
            continue;
        };
        let range = patch.hierarchy.exposed_range(&root, control);
        let label = control.name.clone();
        if !seen.contains(&(module, index))
            && let Some((binding, value)) = bind(patch, module, index, range)
        {
            info.defaults[result.len()] = value;
            info.labels.push(label);
            result.push(binding);
            seen.push((module, index));
            if result.len() == MACROS {
                break;
            }
        }
    }
    result
}

impl Graph {
    /// Build the same initial schedule and wavetable levels as offline playback.
    pub(super) fn prepare(text: &str, rate: f32) -> Result<(Box<Self>, Details), String> {
        let mut patch = Patch::from_ron(text).map_err(|e| e.to_string())?;
        let mut external = false;
        patch.each_data(|_, _, data| external |= data.file().is_some());
        if external {
            return Err("Choose a self-contained patch. Separate .audio folders are unsupported.".into());
        }
        let mut prepared = patch
            .prepare(kudelma_modules::registry(), EngineConfig::with_sample_rate(rate), None)
            .map_err(|e| e.to_string())?;
        if let Some(problem) = prepared.notes.iter().find(|n| n.level() == LoadLevel::Warning) {
            return Err(problem.to_string());
        }
        prepared
            .parts
            .controller
            .build_levels_now()
            .map_err(|e| e.to_string())?;
        prepared.parts.engine.apply_pending();
        let name = prepared.patch.metadata.name.trim();
        let mut details = Details {
            title: if name.is_empty() {
                "Untitled".into()
            } else {
                name.into()
            },
            labels: Vec::new(),
            modules: prepared.parts.controller.graph().nodes().count(),
            defaults: DEFAULT,
        };
        let controls = controls(&mut prepared, &mut details);
        let graph = Self {
            engine: prepared.parts.engine,
            midi: prepared.parts.midi,
            revision: 0,
            values: details.defaults,
            controls,
        };
        Ok((Box::new(graph), details))
    }

    /// The engine handles the dial's own glide and any modulation on its base.
    pub(super) fn apply(&mut self, values: Params) {
        for (i, binding) in self.controls.iter().enumerate() {
            if self.values[i] != values[i] {
                self.engine
                    .set_host_control(&binding.address, binding.spec.denormalize(values[i] as f32));
            }
        }
        self.values = values;
    }
}
