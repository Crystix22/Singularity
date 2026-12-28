//! Pick what to play.

use eframe::egui::{Id, ScrollArea, Ui};

use super::Action;
use crate::data::{Data, SETUPS, VERSIONS};
use crate::theme::{self, DIM, WHITE, icon};
use crate::widgets::{self, Field};

#[derive(Default)]
pub struct Home {
    /// The new name while it is being typed.
    renaming: Option<String>,
    /// How tall everything was last time, to keep it centred.
    height: f32,
}

impl Home {
    pub fn show(&mut self, ui: &mut Ui, data: &mut Data, out: &mut Vec<Action>) {
        let room = ui.available_height();
        ScrollArea::vertical()
            .id_salt("home")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.add_space(((room - self.height) / 2.0).max(0.0));
                self.height = ui
                    .scope(|ui| self.content(ui, data, out))
                    .response
                    .rect
                    .height();
            });
    }

    fn content(&mut self, ui: &mut Ui, data: &mut Data, out: &mut Vec<Action>) {
        widgets::dim(ui, "Continue");
        self.name(ui, data, out);
        ui.add_space(14.0);

        let gap = 28.0;
        let width = (ui.available_width() - gap) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let profile = data.profile_mut();
            let mut version = VERSIONS
                .iter()
                .position(|v| *v == profile.version)
                .unwrap_or(0);
            ui.vertical(|ui| {
                widgets::text(ui, "Version", theme::body(14.0), DIM);
                widgets::select(ui, "Version", &mut version, &VERSIONS, width);
            });
            ui.vertical(|ui| {
                widgets::text(ui, "Setup", theme::body(14.0), DIM);
                widgets::select(ui, "Setup", &mut profile.setup, &SETUPS, width);
            });
            profile.version = VERSIONS[version].into();
        });
        if data.profile().lacks_shaders() {
            ui.add_space(8.0);
            widgets::dim(
                ui,
                "Nobody has made shaders for this version, so it will be the same as Performance.",
            );
        }
        ui.add_space(24.0);

        ui.spacing_mut().item_spacing.y = 0.0;
        let mut pick = None;
        for (i, profile) in data.profiles.iter().enumerate() {
            if i == data.chosen {
                continue;
            }
            let clicked = ui
                .push_id(i, |ui| {
                    widgets::list_button(ui, &profile.name, SETUPS[profile.setup], &profile.version)
                })
                .inner
                .clicked();
            if clicked {
                pick = Some(i);
            }
        }
        if let Some(i) = pick {
            self.renaming = None;
            data.chosen = i;
        }
        widgets::line(ui);
        ui.add_space(6.0);
        if widgets::link(ui, Some(icon::ADD), "New profile").clicked() {
            data.add_profile();
            self.start_renaming(ui, data);
        }
    }

    fn start_renaming(&mut self, ui: &Ui, data: &Data) {
        self.renaming = Some(data.profile().name.clone());
        ui.data_mut(|d| d.insert_temp(Id::unique("rename profile"), true));
    }

    /// The profile's name, with buttons to rename or delete it.
    fn name(&mut self, ui: &mut Ui, data: &mut Data, out: &mut Vec<Action>) {
        let Some(name) = &mut self.renaming else {
            widgets::text(ui, &data.profile().name, theme::title(27.0), WHITE);
            let (mut rename, mut delete) = (false, false);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                rename = widgets::link(ui, Some(icon::EDIT), "Rename").clicked();
                if widgets::link(ui, Some(icon::FOLDER), "Folder").clicked() {
                    out.push(Action::OpenFolder(Some(data.profile().folder.clone())));
                }
                if data.profiles.len() > 1 {
                    // The number keeps "are you sure?" from moving on to the next profile
                    ui.push_id((data.chosen, data.profiles.len()), |ui| {
                        delete = widgets::delete_button(ui, "Delete profile");
                    });
                }
            });
            if rename {
                self.start_renaming(ui, data);
            }
            if delete {
                out.push(Action::Deleted(data.profile().folder.clone()));
                data.delete_profile();
            }
            return;
        };
        let options = Field {
            limit: 24,
            ..Default::default()
        };
        let response = widgets::field(ui, "Profile name", name, options);
        let focus = Id::unique("rename profile");
        if ui.data_mut(|d| d.remove_temp::<bool>(focus)).is_some() {
            response.request_focus();
        } else if response.lost_focus() || !response.has_focus() {
            let name = name.trim();
            if !name.is_empty() {
                data.profile_mut().name = name.into();
            }
            self.renaming = None;
        }
    }
}
