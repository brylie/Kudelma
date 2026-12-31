//! The command line, and what it says about the run: where the patch comes from,
//! who watches, and where recovery copies go.

use crate::{Source, bench, control, devices, layout, module_sheet, module_view, recovery, screenshot};
use clap::Parser;
use kudelma_core::OutputSafety;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(name = "kudelma-app", version, about = "Kudelma desktop app")]
pub(crate) struct Args {
    /// Patch file (.ron) to open.
    pub(crate) patch: Option<PathBuf>,
    /// Instead of a file, generate a test patch with about this many modules.
    #[arg(long, value_name = "N")]
    pub(crate) generate: Option<usize>,
    /// Do not open an audio device.
    #[arg(long)]
    pub(crate) no_audio: bool,
    /// Open no audio device, but play the engine from a timer at 48 kHz, so
    /// live values, lights, and meters move. Nothing is heard. For machines
    /// without audio and for scripts.
    #[arg(long, conflicts_with = "no_audio")]
    pub(crate) fake_audio: bool,
    /// Save what the engine plays to this WAV file (32-bit float, stereo),
    /// until the app quits. Opening a patch, New, and a device change keep
    /// recording into the same file; a device at another sample rate ends
    /// the recording. Standard WAV is limited to 4 GiB (about 3 hours at 48 kHz).
    #[arg(long, value_name = "WAV", conflicts_with = "no_audio")]
    pub(crate) record: Option<PathBuf>,
    /// Benchmark options.
    #[command(flatten)]
    pub(crate) bench: bench::Options,
    /// The control channel: --control, --control-script.
    #[command(flatten)]
    pub(crate) control: control::Options,
    /// Safety stage on the output for this run: low-latency, clean, or off
    /// (ADR-0019). Without it, the saved preference applies. Not saved.
    #[arg(long)]
    pub(crate) output_safety: Option<OutputSafety>,
    /// Devices and the preferences file: --preferences, --device,
    /// --sample-rate, --buffer, --midi, --no-midi.
    #[command(flatten)]
    pub(crate) devices: devices::Options,
    /// Saving a still image of the canvas instead of opening a window.
    #[command(flatten)]
    pub(crate) view: screenshot::Options,
    /// One module alone, for developers: --module, --drive.
    #[command(flatten)]
    pub(crate) module_view: module_view::Options,
    /// A picture of a module's states: --module-sheet.
    #[command(flatten)]
    pub(crate) module_sheet: module_sheet::Options,
    /// Print what the UI shows (tiles, inspector, status bar, undo steps,
    /// window title) as JSON and exit, without a window, audio, or MIDI.
    #[arg(long, conflicts_with = "screenshot", groups = ["inspect", "focusable_output"])]
    pub(crate) dump_ui: bool,
    /// With --dump-ui or --screenshot-window: select this module, so the
    /// inspector shows it. Repeat to select several.
    #[arg(long, value_name = "MODULE", requires = "inspect")]
    pub(crate) select: Vec<u32>,
    /// With --dump-ui or --screenshot-window: open the sidebar, so the
    /// window shows the inspector. The app starts with it closed
    /// (visual-system.md, The sidebar).
    #[arg(long, requires = "inspect")]
    pub(crate) sidebar: bool,
    /// With --dump-ui or --screenshot-window, open help for the selected tile.
    #[arg(long, requires_all = ["inspect", "select"])]
    pub(crate) show_help: bool,
    /// With --dump-ui or --screenshot-window: first run the engine for N
    /// frames at 48 kHz on silent input, so live values, lights, and meters
    /// show where the engine left them.
    #[arg(long, value_name = "N", requires = "inspect")]
    pub(crate) frames: Option<usize>,
    /// With --frames: hold a note (A3, as the Hold note button plays it)
    /// while the engine runs, so a voice patch sounds and its scopes show a
    /// wave.
    #[arg(long, requires = "frames")]
    pub(crate) hold_note: bool,
    /// Keep autosave recovery copies in this folder instead of the
    /// per-user one (docs/design/autosave.md). For tests and scripts.
    #[arg(long, value_name = "FOLDER", conflicts_with = "no_recovery")]
    pub(crate) recovery_dir: Option<PathBuf>,
    /// No autosave and no crash recovery for this run.
    #[arg(long)]
    pub(crate) no_recovery: bool,
    /// For developers: also load the `test.` modules, which have every
    /// panel widget, and list them in the module browser. A patch that
    /// uses them, such as examples/dev/test-widgets.ron, loads only with
    /// this flag.
    #[arg(long)]
    pub(crate) test_modules: bool,
    /// For developers: show the frame meter's Measure and Move camera
    /// switches in the status bar. They also show with --measure,
    /// --measure-idle, or --bench (docs/design/visual-system.md).
    #[arg(long)]
    pub(crate) dev: bool,
}

impl Args {
    /// Where the patch comes from.
    pub(crate) fn source(&self) -> Source<'_> {
        if self.module_view.module.is_some() {
            return Source::Module(&self.module_view);
        }
        match (&self.patch, self.generate) {
            (_, Some(modules)) => Source::Generated(layout::Generate {
                modules,
                moving: self.bench.moving,
            }),
            (Some(path), None) => Source::File(path),
            (None, None) => Source::Empty,
        }
    }

    /// Whether the control channel drives this run, so its client answers questions.
    pub(crate) fn is_driven(&self) -> bool {
        !self.control.listeners().is_empty()
    }

    /// Whether this run measures itself, so nobody answers.
    pub(crate) fn is_measured(&self) -> bool {
        self.bench.reporter().is_some()
    }

    /// Whether nobody watches this run: the control channel drives it, or it
    /// measures itself.
    fn is_unattended(&self) -> bool {
        self.is_driven() || self.is_measured()
    }

    /// Where this run keeps recovery copies, or `None` when it keeps none:
    /// with --no-recovery, in runs nobody watches, which must not stop at a
    /// dialog or use up a user's copy, and with --module, whose patch is no
    /// work to give back (`docs/design/autosave.md`).
    pub(crate) fn recovery_root(&self) -> Option<Result<PathBuf, String>> {
        if self.no_recovery || self.is_unattended() || self.module_view.module.is_some() {
            return None;
        }
        match &self.recovery_dir {
            Some(dir) => Some(Ok(dir.clone())),
            // Tests never touch the real folder.
            None if cfg!(test) => None,
            None => Some(recovery::default_root()),
        }
    }
}
