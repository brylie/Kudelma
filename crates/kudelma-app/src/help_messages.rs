//! The help overlay's messages: opening a page, its example, and its links.

use crate::{App, Message, help, whole_audio};
use kudelma_patch::Patch;

impl App {
    /// Opens, closes, or follows a link of the help overlay.
    pub(crate) fn help_message(&mut self, message: Message) {
        match message {
            Message::ShowHelp => {
                if self.overlays.help.is_none() {
                    let page = if let Some(browser) = self.overlays.browser() {
                        browser.highlighted().map(help::Help::new)
                    } else if self.session.selection.len() == 1 {
                        self.session.selection.first().and_then(|&id| self.tile_help(id))
                    } else {
                        None
                    };
                    // With nothing to describe, F1 shows the shortcuts.
                    self.overlays.help = Some(page.unwrap_or_else(help::Help::shortcuts));
                }
            }
            Message::ShowShortcuts => {
                if self.overlays.preferences().is_none() {
                    self.overlays.help = Some(help::Help::shortcuts());
                }
            }
            Message::CloseHelp => self.overlays.help = None,
            Message::HelpExample => self.open_help_example(),
            Message::HelpLink(link) => self.follow_help_link(&link),
            other => debug_assert!(false, "not the help overlay's: {other:?}"),
        }
    }

    /// Opens the page's example as a patch.
    fn open_help_example(&mut self) {
        let example = self.overlays.help.as_ref().and_then(|help| help.model.example.clone());
        if let Some(example) = example {
            match Patch::from_ron(&example) {
                Ok(patch) => {
                    self.begin_open(whole_audio::Opens::Example(Box::new(patch)), true);
                }
                Err(error) => self.alerts.warn(format!("Could not open example: {error}")),
            }
        }
    }

    /// Shows the page of the module or the role that `link` names.
    fn follow_help_link(&mut self, link: &str) {
        let descriptor = link
            .strip_suffix(".md")
            .and_then(|id| self.modules.iter().find(|d| d.id == id))
            .copied();
        if let Some(descriptor) = descriptor {
            self.overlays.help = Some(help::Help::new(descriptor));
            self.help_to_top();
        } else if let Some(role) = link
            .strip_suffix(".md")
            .and_then(|id| self.session.controller.registry().role(id))
        {
            self.overlays.help = Some(help::Help::role(role, self.session.controller.registry()));
            self.help_to_top();
        } else {
            self.alerts.warn(format!("Linked document is not bundled: {link}"));
        }
    }
}
