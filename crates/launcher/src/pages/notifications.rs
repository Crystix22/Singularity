//! News from the launcher.

use eframe::egui::{Sense, Ui, vec2};

use super::{scroll, title};
use crate::data::{Data, ago, now};
use crate::theme::{self, DIM, WHITE, icon};
use crate::widgets;

pub fn show(ui: &mut Ui, data: &mut Data) {
    title(ui, "Notifications");
    if data.notices.is_empty() {
        widgets::dim(
            ui,
            "Nothing new. Updates and replies to your feedback will show up here.",
        );
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 22.0;
        if data.unread() > 0 && widgets::link(ui, Some(icon::CHECK), "Mark all as read").clicked() {
            data.notices.iter_mut().for_each(|n| n.read = true);
        }
        if widgets::link(ui, Some(icon::DELETE), "Clear all").clicked() {
            data.notices.clear();
        }
    });
    scroll(ui, "notices", |ui| {
        let time = now();
        for (i, notice) in data.notices.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                widgets::line(ui);
                ui.add_space(10.0);
                widgets::centred(ui, 26.0, |ui| {
                    if !notice.read {
                        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 3.5, WHITE);
                    }
                    widgets::text(ui, &notice.title, theme::medium(17.0), WHITE);
                });
                widgets::dim(ui, &notice.text);
                widgets::centred(ui, 32.0, |ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    widgets::text(ui, &ago(notice.time, time), theme::body(13.5), DIM);
                    if !notice.read && widgets::link(ui, None, "Mark as read").clicked() {
                        notice.read = true;
                    }
                });
                ui.add_space(6.0);
            });
        }
    });
}
