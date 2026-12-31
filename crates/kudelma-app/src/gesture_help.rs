//! The list of gestures and shortcuts the inspector shows with nothing selected.

/// Inspector help text, shown with nothing selected. It lists every canvas
/// gesture and shortcut (#16), so keep it in step with `PatchCanvas::handle`
/// and the key handling in `kudelma-canvas/src/widget/input.rs` and `panel_input.rs`.
pub(crate) const HELP: &str = "Double-click or right-click empty canvas to open the module browser there.\n\
Drag from a port to patch a cable. Drag a connected input to move or remove its cable.\n\
Drag tiles to move them. They land on the nearest free place, never on another tile, and Escape puts them back. Shift-click or drag a box to select several. Cmd/Ctrl+A selects all.\n\
Delete or Backspace removes the selection.\n\
Drag a knob up or down; Shift for fine steps; double-click resets it.\n\
Tab and Shift-Tab select modules in reading order. Enter focuses the selected module's first control.\n\
With a control focused, Tab moves between controls and arrow keys change values. Enter or a digit starts typing a value on a knob, fader, or number. Space or Enter opens a list, and acts on a toggle or button.\n\
On a curve, Enter goes in to its points. Left and Right choose a point or a line, and Enter grabs it. On a point, C turns it smooth or into a corner, and Delete removes it.\n\
Escape clears control focus, then the selection. With a module selected and no control focused, arrow keys move it, past any tile in the way.\n\
While a patch or a library item is being checked, Escape cancels the check. An open menu, a field, or a selection takes Escape first.\n\
Right-drag or two-finger scroll to pan. Wheel or Cmd/Ctrl-scroll to zoom. In the note editor, Cmd/Ctrl+= and Cmd/Ctrl+- zoom the notes in time.\n\
F1, or Cmd/Ctrl+/, opens help for the selected module, or this page.\n\
Shift+F10, the menu key, or Alt+Enter (Option+Return) opens the selected module's menu.\n\
Ctrl+Tab and Ctrl+Shift+Tab, or F6 and Shift+F6, move between the canvas, the Panel pane (while it is open), the sidebar (while it is open), and the toolbar.\n\
Cmd/Ctrl+I opens or closes the sidebar.\n\
M cycles the patch map. O opens the Outline. The bracket keys follow a cable, and Cmd/Ctrl+[ goes back.\n\
Right-click an output or a cable to add a scope or a meter fed by it.\n\
Click a modulation badge to pin its lines; click again or press Escape to hide them.\n\
Cmd/Ctrl+C copies, X cuts, V pastes at the pointer, and D duplicates the selection.\n\
Cmd/Ctrl+Z undoes, and Cmd/Ctrl+Shift+Z redoes.\n\
Cmd/Ctrl+G makes a sub-patch of the selection; Cmd/Ctrl+Shift+G dissolves the selected one.\n\
Double-click a sub-patch's header, or press Cmd/Ctrl+Enter with it selected, to open it. Escape with nothing selected goes back up; so does a name in the breadcrumb bar.\n\
MIDI learn: click a control, then move a knob on your controller. Escape ends it.\n\
Pick, on a Scene: click each control that the Scene should change, or press Enter on it. Escape ends it.";
