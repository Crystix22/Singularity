//! How the launcher looks and sounds, your account, and who made it.

use eframe::egui::{OpenUrl, Ui};
use singularity_scene::Event;

use super::{Action, scroll, title};
use crate::data::{Data, version};
use crate::settings::{INTRO_MODES, INTROS, PALETTES, QUALITIES, Settings};
use crate::theme::{self, WHITE, icon};
use crate::widgets;

const PROJECT: &str = "https://github.com/Crystix22/Singularity";
pub const LEGAL: &str =
    "Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Look,
    Game,
    Account,
    About,
}

pub fn show(
    ui: &mut Ui,
    tab: &mut Tab,
    settings: &mut Settings,
    data: &mut Data,
    out: &mut Vec<Action>,
) {
    title(ui, "Settings");
    let all = [
        (Tab::Look, "Look and sound"),
        (Tab::Game, "Game"),
        (Tab::Account, "Account"),
        (Tab::About, "About"),
    ];
    widgets::tabs(ui, tab, &all);
    scroll(ui, "settings", |ui| match tab {
        Tab::Look => look(ui, settings, out),
        Tab::Game => game(ui, settings, data, out),
        Tab::Account => account(ui, data, out),
        Tab::About => about(ui),
    });
}

fn look(ui: &mut Ui, settings: &mut Settings, out: &mut Vec<Action>) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::select_row(ui, "Colours", &mut settings.palette, &PALETTES.map(|p| p.0));
        widgets::select_row(
            ui,
            "Quality",
            &mut settings.quality,
            &QUALITIES.map(|q| q.0),
        );
        widgets::toggle_row(ui, "Film effects", &mut settings.film);
        widgets::toggle_row(ui, "Softer flashes", &mut settings.soft_flashes);
        let mut intro = settings.intro as usize;
        widgets::select_row(ui, "Intro on launch", &mut intro, &INTROS);
        settings.intro = INTRO_MODES[intro];
        widgets::toggle_row(ui, "Sound", &mut settings.sound);
        widgets::slider_row(ui, "Volume", &mut settings.volume);
    });
    ui.add_space(20.0);
    widgets::heading(ui, "Watch something happen");
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = eframe::egui::vec2(8.0, 8.0);
        for (event, name) in [
            (Event::Star, "Star torn apart"),
            (Event::Rocks, "Fly-by"),
            (Event::Meteors, "Meteors"),
            (Event::Supernova, "Supernova"),
            (Event::Jets, "Jets"),
        ] {
            if widgets::outline(ui, name, false).clicked() {
                out.push(Action::Fire(event));
            }
        }
        for (short, name) in [(false, "Full intro"), (true, "Short intro")] {
            if widgets::outline(ui, name, false).clicked() {
                out.push(Action::Intro(short));
            }
        }
    });
}

fn game(ui: &mut Ui, settings: &Settings, data: &Data, out: &mut Vec<Action>) {
    widgets::heading(ui, "Game folder");
    widgets::text(
        ui,
        &settings.game_folder().to_string_lossy(),
        theme::body(16.0),
        WHITE,
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if widgets::outline(ui, "Open", false).clicked() {
            out.push(Action::OpenFolder(None));
        }
        if widgets::outline(ui, "Change", false).clicked() {
            out.push(Action::BrowseForFolder);
        }
    });
    ui.add_space(6.0);
    widgets::dim(
        ui,
        "Minecraft, Java, mods and every profile's worlds. Changing it does not move anything: worlds you already have stay in the old folder.",
    );
    ui.add_space(24.0);
    widgets::heading(ui, "Repair");
    widgets::dim(
        ui,
        &format!(
            "Reads every file {} needs and downloads any that are damaged or missing. Your worlds, settings and own mods are left alone.",
            data.profile().name
        ),
    );
    ui.add_space(6.0);
    if widgets::outline(ui, "Check and repair", false).clicked() {
        out.push(Action::Repair);
    }
}

fn account(ui: &mut Ui, data: &mut Data, out: &mut Vec<Action>) {
    if let Some(account) = &mut data.account {
        widgets::text(ui, &account.username, theme::medium(20.0), WHITE);
        widgets::dim(ui, &account.email);
        ui.add_space(6.0);
        widgets::toggle_row(ui, "Two-step sign-in", &mut account.two_step);
        // Signing in again should ask for whatever was chosen here
        for known in &mut data.known {
            if known.email == account.email {
                known.two_step = account.two_step;
            }
        }
        ui.add_space(4.0);
        if widgets::link(ui, Some(icon::SIGN_OUT), "Sign out").clicked() {
            out.push(Action::SignOut);
        }
    }
    ui.add_space(18.0);
    widgets::heading(ui, "Minecraft account");
    widgets::dim(
        ui,
        "Not connected. You'll be able to sign in with Microsoft here once Singularity has been approved for it.",
    );
}

fn about(ui: &mut Ui) {
    widgets::text(
        ui,
        &format!("Singularity {}", version()),
        theme::medium(20.0),
        WHITE,
    );
    widgets::dim(ui, "An early preview, made by Crystix22.");
    ui.add_space(12.0);
    widgets::text(ui, LEGAL, theme::body(16.0), WHITE);
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        for (name, end) in [("What's new", "/releases"), ("Project page", "")] {
            if widgets::outline(ui, name, false).clicked() {
                ui.ctx()
                    .open_url(OpenUrl::new_tab(format!("{PROJECT}{end}")));
            }
        }
    });
    ui.add_space(18.0);
    widgets::heading(ui, "Licences");
    widgets::dim(
        ui,
        "The Michroma and Saira fonts are under the SIL Open Font License. Tabler Icons and the libraries inside Singularity are listed, with their licences, next to each release.",
    );
}
