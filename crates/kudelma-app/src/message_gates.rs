//! Which messages are let through: none from a covered text field, and only some
//! while a question is open.

use crate::Message;
use crate::input_owner::InputOwner;
use crate::{audio_data, browser, inspector, licence_chooser, patch_info, patches, settings};
use kudelma_canvas::CanvasEvent;

impl Message {
    /// The view whose text field sent this message, for a message only a
    /// focused text field sends (its typing, or Enter in it): the main
    /// view's inspector and patch info (`InputOwner::Canvas`), Preferences,
    /// Your patches, the module browser, or the licence chooser. `None` for
    /// every other message.
    ///
    /// A text field keeps its focus when an overlay opens over it without a
    /// left press (a right-click that opens the probe menu, a screen
    /// reader's Click on Choose), and typing then reached it: Enter even
    /// committed a value into the patch under the probe menu (found
    /// 2026-11-20). [`App::apply_at`](crate::App::apply_at) drops such a message unless its view
    /// owns the input, so a covered field changes nothing. An open overlay
    /// also takes the focus, so this check is the second guard.
    ///
    /// Each view's own messages are matched in full, so a field message
    /// added there must choose a side.
    pub(crate) fn field_view(&self) -> Option<InputOwner> {
        let from = |field: bool, view: InputOwner| field.then_some(view);
        match self {
            Self::Inspector(message) => from(typed_in_inspector(message), InputOwner::Canvas),
            Self::PatchInfo(message) => from(typed_in_patch_info(message), InputOwner::Canvas),
            Self::Preferences(message) => from(typed_in_preferences(message), InputOwner::Preferences),
            Self::Patches(message) => from(typed_in_patches(message), InputOwner::Patches),
            Self::Browser(message) => from(typed_in_browser(message), InputOwner::Browser),
            Self::Licence(message) => from(typed_in_chooser(message), InputOwner::Chooser),
            Self::Dock(message) => from(message.is_typing(), InputOwner::Canvas),
            // No other message comes from a view's text field.
            _ => None,
        }
    }

    /// True for what still runs while a question is open: the question
    /// itself, and everything that keeps the music going and the screen
    /// honest. A hardware knob keeps working, and a stray click or key does
    /// not reach the patch (files.md, Asking before losing work).
    ///
    /// No wildcard, on purpose: a new message must choose a side.
    pub(crate) fn allowed_during_question(&self) -> bool {
        match self {
            // A screen reader action becomes ordinary messages, each checked on
            // its own, so a Click on one of the question's answers is heard and
            // one on anything below it waits, as a press would.
            Self::A11y(_) | Self::Question(_)
            | Self::Panic
            | Self::MidiPoll
            | Self::AudioPoll
            | Self::InputAudio(_)
            | Self::BenchDone
            | Self::Control(_)
            | Self::ControlReply
            | Self::StartWatching
            | Self::RetryCommit(_)
            // It sends what a drag already changed, and the drag's end
            // lands as the question opens.
            | Self::SendGrid
            | Self::WindowRescaled
            | Self::SystemMotion
            | Self::SystemContrast
            | Self::ToolbarMeasured(_)
            // It only says a refused paste in the status line.
            | Self::FieldPasteRefused
            | Self::FieldCopyRefused
            // What the window's graphics did must be said whatever is open.
            | Self::Graphics(_)
            // A copy or cut asked for before the question: what it was
            // asked for is already decided, as a dialog's answer is, and a
            // refusal must never pass silently.
            | Self::ClipboardWritten { .. }
            | Self::ControlFrame(_)
            | Self::Located { .. }
            | Self::Captured { .. }
            | Self::Frame(_)
            | Self::Tick
            | Self::Audio(_)
            | Self::LiveFrame
            | Self::ChoiceWords
            | Self::Lights(_)
            | Self::Meters(_)
            | Self::Telemetry(_)
            | Self::Autosave
            | Self::Midi
            // Where focus went: the window has already moved it.
            | Self::FocusMoved(_)
            // A native dialog's answer: what it was asked for is already
            // decided, as a question's answer is.
            | Self::Dialog(_)
            | Self::AskRecovery
            // What waits for a check was asked for already.
            | Self::AudioChecked(_)
            | Self::AudioLooked(..)
            | Self::AudioCheckLimit(_)
            // And so was a save, and a Quit.
            | Self::AudioMade(..)
            | Self::QuitLimit
            // These say they were ignored, so they must arrive.
            | Self::FileDropped(_)
            | Self::DropsDone
            | Self::ReadingDone => true,
            // A row's drag ends as the question opens; its cancel is heard,
            // as a tile's is.
            Self::RowDrag(_, phase, _) => matches!(phase, kudelma_ui::DragPhase::Cancel { .. }),
            Self::Canvas(event) | Self::Pane(event) | Self::Larger(event) => ends_a_gesture(event),
            Self::Dock(message) => message.ends_a_gesture(),
            // A close asks over the browser, and Cancel returns to it: rows
            // read meanwhile must not go missing.
            Self::Patches(message) => matches!(message, patches::Message::Found { .. }),
            Self::AudioData(message) => was_asked_for(message),
            Self::Key(_)
            | Self::Tuning(_)
            | Self::MidiGhosts
            | Self::OpenBrowser
            | Self::CablePort { .. }
            | Self::ShowHelp
            | Self::ShowShortcuts
            | Self::ShowModuleHelp(_)
            | Self::ResetClip(_)
            | Self::GridReset { .. }
            | Self::GridRemoveStep { .. }
            | Self::GridSetValue { .. }
            | Self::CrossingMenu { .. }
            | Self::SceneMenu { .. }
            | Self::ResetCounts(_)
            | Self::CloseHelp
            | Self::CloseLarger
            | Self::OpenLarger { .. }
            | Self::LargerWidget { .. }
            | Self::LargerLane(_)
            | Self::HelpExample
            | Self::HelpLink(_)
            | Self::CloseTileMenu
            | Self::OpenLevel(_)
            | Self::OpenTile(_)
            | Self::OpenJoin(_)
            | Self::Insert(_)
            | Self::MakeSubPatch(_)
            | Self::DissolveSubPatch(_)
            | Self::SaveToLibrary(_)
            | Self::SaveSelectionToLibrary(_)
            | Self::Unlink(_)
            | Self::MakeSlot { .. }
            | Self::SwapSlot { .. }
            | Self::DissolveSlot(_)
            | Self::Mode(_)
            | Self::Browser(_)
            | Self::ProbeMenu(_)
            | Self::AddProbe { .. }
            | Self::HoldNote
            | Self::File(_)
            | Self::Measure(_)
            | Self::Animate(_)
            | Self::Learn(_)
            | Self::Inspector(_)
            | Self::Modulation(_)
            | Self::Undo
            | Self::Redo
            | Self::WindowUnfocused
            | Self::PressedOutside { .. }
            | Self::TogglePane
            | Self::ToggleSidebar
            | Self::EnterPane { .. }
            | Self::LeavePane
            | Self::PaneMenu(_)
            | Self::PanelEdit(_)
            | Self::CanvasKey(_)
            | Self::EnterFields { .. }
            | Self::ToolbarFocus(_)
            | Self::MenuTab { .. }
            | Self::MenuMove { .. }
            | Self::FocusStep { .. }
            | Self::FocusCanvasPart(_)
            | Self::InputKind { .. }
            | Self::SliderReleased
            | Self::Matrix(_)
            | Self::Preferences(_)
            | Self::OutlineRow(_)
            | Self::JumpChoice(_)
            | Self::OutlineKey { .. }
            | Self::DismissJump
            | Self::PatchInfo(_)
            | Self::Licence(_)
            | Self::OpenRecent
            | Self::BarMenu(_)
            | Self::Recent(_)
            | Self::DismissError(_) => false,
            Self::Pasted { text, .. } => is_refused_read(text),
        }
    }
}

/// True for a message that the inspector's value, depth, label, or name field sends.
fn typed_in_inspector(message: &inspector::Message) -> bool {
    use inspector::Message as M;
    match message {
        M::ValueText { .. }
        | M::ValueOpen { .. }
        | M::ValueSubmit { .. }
        | M::DepthOpen { .. }
        | M::DepthText { .. }
        | M::DepthSubmit { .. }
        | M::UnknownLabelDraft { .. }
        | M::UnknownLabelApply { .. }
        | M::TextDraft { .. }
        | M::TextApply { .. }
        | M::SubPatchNameDraft { .. }
        | M::SubPatchNameApply { .. } => true,
        M::Param { .. }
        | M::ParamValue { .. }
        | M::ValueDraftClear
        | M::Choice { .. }
        | M::SetToNow { .. }
        | M::Range { .. }
        | M::FullRange { .. }
        | M::Slid { .. }
        | M::DepthSlid { .. }
        | M::SpreadSlid { .. }
        | M::SelectModule(_)
        | M::DropRow(_)
        | M::Expose { .. }
        | M::ExposeDisplay { .. }
        | M::Unexpose { .. }
        | M::WidgetExposure { .. }
        | M::SceneControls { .. } => false,
    }
}

/// True for a message that a field of patch info sends.
fn typed_in_patch_info(message: &patch_info::Message) -> bool {
    use patch_info::Message as M;
    match message {
        // A key on a focused part of patch info, as a field's typing is.
        M::Authors(_)
        | M::PartAuthors(..)
        | M::CreditText(..)
        | M::CreditSubmit(_)
        | M::TagDraft(_)
        | M::TagSubmit
        | M::FocusTag(_)
        | M::Leave => true,
        M::AddCredit | M::RemoveCredit(_) | M::RemoveTag(_) | M::ChooseLicence => false,
    }
}

/// True for a message that the author field of Preferences sends.
fn typed_in_preferences(message: &settings::Message) -> bool {
    use settings::Message as M;
    match message {
        M::Author(_) | M::SaveAuthor => true,
        M::ClockSource(_)
        | M::SendClock(..)
        | M::Open
        | M::Close
        | M::Refresh
        | M::Safety(_)
        | M::Activity(_)
        | M::Map(_)
        | M::ReducedMotion(_)
        | M::Audio(_)
        | M::Input(_)
        | M::Midi(..)
        | M::PanicLearn
        | M::PanicClear
        | M::ChooseLicence => false,
    }
}

/// True for a message that a field of Your patches sends.
fn typed_in_patches(message: &patches::Message) -> bool {
    use patches::Message as M;
    match message {
        M::Search(_) | M::Author(_) | M::Tag(_) | M::Submit => true,
        M::Found { .. } | M::Licence(..) | M::Hover(_) | M::Pick(_) | M::Step(_) | M::Close | M::FocusTag(_) => false,
    }
}

/// True for a message that the module browser's search sends.
fn typed_in_browser(message: &browser::Message) -> bool {
    use browser::Message as M;
    match message {
        M::Query(_) | M::Submit => true,
        M::Hover(_)
        | M::Pick(_)
        | M::Menu { .. }
        | M::InsertLinked(_)
        | M::Library(_)
        | M::CloseMenu
        | M::Key(_)
        | M::Close => false,
    }
}

/// True for a message that the licence chooser's own-words field sends.
fn typed_in_chooser(message: &licence_chooser::Message) -> bool {
    use licence_chooser::Message as M;
    match message {
        M::OtherText(_) | M::Use => true,
        M::Answer(_) | M::Commercial(_) | M::Clear | M::Cancel => false,
    }
}

/// True for a canvas event that ends what the canvas was doing when it lost
/// its input. Those must land while a question is open, or a button stays held
/// behind it.
fn ends_a_gesture(event: &CanvasEvent) -> bool {
    matches!(
        event,
        CanvasEvent::ButtonReleased { .. }
            | CanvasEvent::KeyUp { .. }
            | CanvasEvent::GestureEnd
            | CanvasEvent::GridRelease { .. }
            | CanvasEvent::GridCancel { .. }
            | CanvasEvent::EditGroupEnd
            | CanvasEvent::AssignCancel
            | CanvasEvent::ExposeCancel { .. }
    )
}

/// True for audio that arrives, since it was asked for already, and false for
/// what asks for more.
fn was_asked_for(message: &audio_data::Message) -> bool {
    use audio_data::Message as M;
    match message {
        M::Arrived(_) | M::BuildDue => true,
        M::Choose { .. } | M::Table { .. } | M::FrameLength { .. } => false,
    }
}

/// True for a refused read of the clipboard. It says so even under a question,
/// since a read that began before the question opened can end during it, and
/// a refusal must never pass silently; it changes no patch. A read with text
/// waits out the question, as other edits do.
fn is_refused_read(text: &kudelma_ui::ClipboardText) -> bool {
    *text == kudelma_ui::ClipboardText::Refused
}
