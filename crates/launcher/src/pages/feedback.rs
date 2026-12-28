//! Ideas, bugs and crash logs, plus the roadmap and the voting board.

use eframe::egui::{Frame, Margin, ScrollArea, Stroke, Ui};

use super::{Action, scroll, title};
use crate::data::{Data, IDEAS, Kind, ROADMAP, Report, Stage, ago, check_name, now};
use crate::logs;
use crate::theme::{self, DIM, LINE, WARN, WHITE, icon};
use crate::widgets::{self, Field};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Write(Kind),
    Roadmap,
    Votes,
}

pub struct Feedback {
    pub tab: Tab,
    title: String,
    details: String,
    log: Option<(String, String)>,
    log_problem: Option<&'static str>,
    /// Mistakes are only pointed out after the first try.
    tried: bool,
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            tab: Tab::Write(Kind::Feature),
            title: String::new(),
            details: String::new(),
            log: None,
            log_problem: None,
            tried: false,
        }
    }
}

impl Feedback {
    pub fn show(&mut self, ui: &mut Ui, data: &mut Data, out: &mut Vec<Action>) {
        title(ui, "Feedback");
        let kinds = [Kind::Feature, Kind::Bug, Kind::Crash, Kind::Interface];
        let mut tabs: Vec<_> = kinds.map(|k| (Tab::Write(k), k.name())).into();
        tabs.extend([(Tab::Roadmap, "Roadmap"), (Tab::Votes, "Voting board")]);
        widgets::tabs(ui, &mut self.tab, &tabs);
        match self.tab {
            Tab::Write(kind) => scroll(ui, kind.name(), |ui| {
                self.write(ui, kind, data, out);
                saved(ui, kind, data);
            }),
            Tab::Roadmap => scroll(ui, "roadmap", roadmap),
            Tab::Votes => scroll(ui, "votes", |ui| votes(ui, data)),
        }
    }

    pub fn attach(&mut self, path: &std::path::Path) {
        self.tab = Tab::Write(Kind::Crash);
        match logs::read(path) {
            Ok(log) => (self.log, self.log_problem) = (Some(log), None),
            Err(problem) => self.log_problem = Some(problem),
        }
    }

    fn write(&mut self, ui: &mut Ui, kind: Kind, data: &mut Data, out: &mut Vec<Action>) {
        widgets::dim(
            ui,
            "Our server isn't up yet, so for now reports are saved on this PC and nobody else sees them.",
        );
        let (title_hint, details_hint) = match kind {
            Kind::Feature => (
                "What should we add?",
                "How would it work, and when would you use it?",
            ),
            Kind::Bug => (
                "What went wrong?",
                "What did you do, what happened, and what did you expect?",
            ),
            Kind::Crash => ("When did it crash?", "What were you doing at the time?"),
            Kind::Interface => ("Which part?", "What feels off, and what would be better?"),
        };
        let player_check = check_name(data.player.trim());
        let need = |value: &str, words| (self.tried && value.trim().is_empty()).then_some(words);
        let (title_error, details_error) = (
            need(&self.title, "Give it a short title"),
            need(&self.details, "Add a few words about it"),
        );
        let options = Field {
            hint: "Your name in the game",
            limit: 16,
            error: player_check.err().filter(|_| self.tried),
            ..Default::default()
        };
        widgets::field(ui, "Minecraft username", &mut data.player, options);
        let options = Field {
            hint: title_hint,
            limit: 80,
            error: title_error,
            ..Default::default()
        };
        widgets::field(ui, "Title", &mut self.title, options);
        let options = Field {
            hint: details_hint,
            lines: 5,
            limit: 4000,
            error: details_error,
            ..Default::default()
        };
        widgets::field(ui, "Details", &mut self.details, options);
        if kind == Kind::Crash {
            self.log_picker(ui, out);
        }
        ui.add_space(8.0);
        if widgets::solid(ui, "Save report").clicked() {
            self.tried = true;
            let log_missing = kind == Kind::Crash && self.log.is_none();
            if log_missing {
                self.log_problem = Some("Add a log first");
            }
            let filled = !self.title.trim().is_empty() && !self.details.trim().is_empty();
            if player_check.is_ok() && filled && !log_missing {
                data.player = data.player.trim().into();
                let log = self.log.take();
                data.reports.insert(
                    0,
                    Report {
                        kind,
                        player: data.player.clone(),
                        title: self.title.trim().into(),
                        details: self.details.trim().into(),
                        // A log picked earlier only belongs in a crash report
                        log: log.filter(|_| kind == Kind::Crash),
                        time: now(),
                    },
                );
                *self = Self {
                    tab: self.tab,
                    ..Default::default()
                };
                out.push(Action::Say("Saved on this PC".into()));
            }
        }
    }

    fn log_picker(&mut self, ui: &mut Ui, out: &mut Vec<Action>) {
        widgets::text(ui, "Log", theme::body(14.0), DIM);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = eframe::egui::vec2(8.0, 8.0);
            if widgets::outline(ui, "Choose a file", false).clicked() {
                out.push(Action::BrowseForLog);
            }
            if widgets::outline(ui, "Use my newest one", false).clicked() {
                match logs::newest() {
                    Some(path) => self.attach(&path),
                    None => self.log_problem = Some("No Minecraft logs found on this PC"),
                }
            }
            widgets::text(ui, "or drop it on this window", theme::body(14.0), DIM);
        });
        if let Some(problem) = self.log_problem {
            widgets::text(ui, problem, theme::body(14.0), WARN);
        }
        let mut remove = false;
        if let Some((name, text)) = &self.log {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                widgets::text(ui, name, theme::medium(15.0), WHITE);
                remove = widgets::icon_button(ui, icon::DELETE, "Remove log").clicked();
            });
            Frame::new()
                .stroke(Stroke::new(1.0, LINE))
                .corner_radius(4)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    let lines: Vec<&str> = text.lines().collect();
                    ScrollArea::both()
                        .id_salt("log")
                        .max_height(150.0)
                        .auto_shrink([false, true])
                        .show_rows(ui, 16.0, lines.len(), |ui, rows| {
                            for line in &lines[rows] {
                                let line = eframe::egui::RichText::new(*line)
                                    .font(theme::body(13.0))
                                    .color(DIM);
                                ui.add(eframe::egui::Label::new(line).extend());
                            }
                        });
                });
            widgets::text(
                ui,
                "Login tokens, email and IP addresses, and your Windows name have been taken out. Have a look before you save it.",
                theme::body(14.0),
                DIM,
            );
        }
        if remove {
            self.log = None;
        }
    }
}

fn saved(ui: &mut Ui, kind: Kind, data: &mut Data) {
    if !data.reports.iter().any(|r| r.kind == kind) {
        return;
    }
    ui.add_space(24.0);
    widgets::heading(ui, "Saved on this PC");
    let (time, mut delete) = (now(), None);
    for (i, report) in data
        .reports
        .iter()
        .enumerate()
        .filter(|(_, r)| r.kind == kind)
    {
        ui.push_id((report.time, &report.title), |ui| {
            widgets::line(ui);
            ui.horizontal(|ui| {
                widgets::text(ui, &report.title, theme::medium(16.0), WHITE);
                if widgets::delete_button(ui, "Delete report") {
                    delete = Some(i);
                }
            });
            let log = report
                .log
                .as_ref()
                .map_or(String::new(), |log| format!(", with {}", log.0));
            let note = format!("{} as {}{log}", ago(report.time, time), report.player);
            widgets::text(ui, &note, theme::body(13.5), DIM);
            ui.add_space(4.0);
        });
    }
    if let Some(i) = delete {
        data.reports.remove(i);
    }
}

fn roadmap(ui: &mut Ui) {
    for (stage, name, about) in ROADMAP {
        widgets::line(ui);
        ui.add_space(8.0);
        widgets::centred(ui, 26.0, |ui| {
            let (mark, words) = match stage {
                Stage::Done => (icon::DONE, "Done"),
                Stage::Now => (icon::CLOCK, "Up next"),
                Stage::Later => (icon::CIRCLE, "Coming later"),
            };
            let colour = if stage == Stage::Later { DIM } else { WHITE };
            widgets::text(ui, &mark.to_string(), theme::icons(18.0), colour);
            widgets::text(ui, name, theme::medium(17.0), WHITE);
            widgets::text(ui, words, theme::body(14.0), DIM);
        });
        widgets::dim(ui, about);
        ui.add_space(8.0);
    }
}

fn votes(ui: &mut Ui, data: &mut Data) {
    widgets::dim(
        ui,
        "Pick as many as you like. Votes stay on this PC until our server is up, then everyone's get counted together.",
    );
    ui.add_space(8.0);
    for (name, about) in IDEAS {
        widgets::line(ui);
        ui.add_space(6.0);
        let on = data.votes.contains(name);
        ui.push_id(name, |ui| {
            widgets::centred(ui, 58.0, |ui| {
                let width = ui.available_width() - widgets::OUTLINE - ui.spacing().item_spacing.x;
                ui.allocate_ui(eframe::egui::vec2(width, 50.0), |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        widgets::text(ui, name, theme::medium(17.0), WHITE);
                        widgets::dim(ui, about);
                    });
                });
                let button = if on { "Voted" } else { "Vote" };
                if widgets::outline(ui, button, on).clicked() {
                    data.toggle_vote(name);
                }
            });
        });
        ui.add_space(6.0);
    }
}
