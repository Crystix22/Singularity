//! The pages of the launcher. Each one draws itself and reports back what it wants done.

pub mod feedback;
pub mod home;
pub mod notifications;
pub mod settings;
pub mod sign_in;

use eframe::egui::{ScrollArea, Ui};
use singularity_scene::Event;

use crate::theme::{self, WHITE};
use crate::widgets;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Home,
    Feedback,
    Notifications,
    Settings,
}

impl Page {
    pub const ALL: [(Self, &str); 4] = [
        (Self::Home, "Home"),
        (Self::Feedback, "Feedback"),
        (Self::Notifications, "Notifications"),
        (Self::Settings, "Settings"),
    ];
}

/// Things a page can ask the launcher to do.
pub enum Action {
    /// Shows a short message at the bottom.
    Say(String),
    Fire(Event),
    /// `true` for the short one.
    Intro(bool),
    SignOut,
    BrowseForLog,
    BrowseForFolder,
    /// Shows the game folder, or the one for a profile, in Explorer.
    OpenFolder(Option<String>),
    /// Checks every file of the current profile.
    Repair,
    /// A profile was deleted that used this folder.
    Deleted(String),
}

pub fn title(ui: &mut Ui, words: &str) {
    widgets::text(ui, words, theme::title(26.0), WHITE);
    ui.add_space(8.0);
}

/// The part of a page below its title and tabs.
pub fn scroll(ui: &mut Ui, name: &str, content: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    ScrollArea::vertical()
        .id_salt(name)
        .auto_shrink(false)
        .show(ui, |ui| {
            // Leaves room for the scroll bar
            ui.set_max_width(ui.available_width() - 16.0);
            content(ui);
            ui.add_space(20.0);
        });
}
