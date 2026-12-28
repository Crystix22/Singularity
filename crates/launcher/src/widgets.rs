//! Buttons, fields and rows in the launcher's own style.

use eframe::egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Label, Layout, Margin, Popup,
    Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};

use crate::theme::{self, DIM, LINE, PANEL, WARN, WHITE, icon};

pub fn text(ui: &mut Ui, text: &str, font: FontId, colour: Color32) -> Response {
    ui.add(Label::new(RichText::new(text).font(font).color(colour)).selectable(false))
}

pub fn dim(ui: &mut Ui, words: &str) -> Response {
    text(ui, words, theme::body(15.0), DIM)
}

pub fn heading(ui: &mut Ui, words: &str) -> Response {
    text(ui, words, theme::title(13.0), WHITE)
}

pub fn line(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, LINE);
}

/// A row whose contents all sit on the same middle line.
pub fn centred(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui)) {
    let size = vec2(ui.available_width(), height);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), add);
}

/// Everything clickable goes through here, so it all gets a hand, a name for screen readers and a focus ring.
fn finish(ui: &Ui, response: Response, kind: Role, name: &str) -> Response {
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(kind, enabled, name));
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(3.0),
            4.0,
            Stroke::new(1.5, WHITE),
            StrokeKind::Outside,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn lit(response: &Response) -> bool {
    response.hovered() || response.has_focus()
}

/// The one main button on a page.
pub fn solid(ui: &mut Ui, name: &str) -> Response {
    let words = ui
        .painter()
        .layout_no_wrap(name.into(), theme::medium(16.0), Color32::BLACK);
    let size = vec2(words.size().x + 44.0, 44.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let fill = if response.hovered() {
        WHITE
    } else {
        Color32::from_gray(222)
    };
    ui.painter().rect_filled(rect, 22.0, fill);
    ui.painter()
        .galley(rect.center() - words.size() / 2.0, words, Color32::BLACK);
    finish(ui, response, Role::Button, name)
}

/// The narrowest an outlined button gets.
pub const OUTLINE: f32 = 76.0;

/// A quieter button with an outline. `on` fills it in.
pub fn outline(ui: &mut Ui, name: &str, on: bool) -> Response {
    let colour = if on { Color32::BLACK } else { WHITE };
    let words = ui
        .painter()
        .layout_no_wrap(name.into(), theme::body(15.0), colour);
    let size = vec2((words.size().x + 32.0).max(OUTLINE), 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let (fill, edge) = match (on, lit(&response)) {
        (true, _) => (WHITE, WHITE),
        (false, true) => (Color32::from_white_alpha(20), WHITE),
        (false, false) => (Color32::TRANSPARENT, Color32::from_white_alpha(70)),
    };
    ui.painter()
        .rect(rect, 18.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    ui.painter()
        .galley(rect.center() - words.size() / 2.0, words, colour);
    finish(ui, response, Role::Button, name)
}

/// Plain words that light up, with an icon in front.
pub fn link(ui: &mut Ui, icon: Option<char>, name: &str) -> Response {
    let words = ui
        .painter()
        .layout_no_wrap(name.into(), theme::body(15.0), Color32::PLACEHOLDER);
    let gap = if icon.is_some() { 24.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(words.size().x + gap, 32.0), Sense::click());
    let colour = if lit(&response) { WHITE } else { DIM };
    if let Some(icon) = icon {
        ui.painter().text(
            rect.left_center(),
            Align2::LEFT_CENTER,
            icon,
            theme::icons(17.0),
            colour,
        );
    }
    let at = pos2(rect.left() + gap, rect.center().y - words.size().y / 2.0);
    ui.painter().galley(at, words, colour);
    finish(ui, response, Role::Button, name)
}

pub fn icon_button(ui: &mut Ui, icon: char, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let colour = if lit(&response) { WHITE } else { DIM };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon,
        theme::icons(17.0),
        colour,
    );
    finish(ui, response, Role::Button, name).on_hover_text(name)
}

/// A row of words where one is picked. Wraps if the window is narrow.
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, now: &mut T, all: &[(T, &str)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(22.0, 2.0);
        for (value, name) in all {
            let on = *now == *value;
            let words = ui.painter().layout_no_wrap(
                (*name).into(),
                theme::body(15.0),
                Color32::PLACEHOLDER,
            );
            let (rect, response) =
                ui.allocate_exact_size(vec2(words.size().x, 32.0), Sense::click());
            let colour = if on || lit(&response) { WHITE } else { DIM };
            ui.painter()
                .galley(rect.center() - words.size() / 2.0, words, colour);
            if on {
                let under = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.5), rect.max);
                ui.painter().rect_filled(under, 0.0, WHITE);
            }
            if finish(ui, response, Role::Tab, name).clicked() {
                *now = *value;
            }
        }
    });
}

/// A drop-down list `width` wide.
pub fn select(ui: &mut Ui, name: &str, now: &mut usize, options: &[&str], width: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    let bright = lit(&response);
    let painter = ui.painter();
    painter.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        options.get(*now).unwrap_or(&""),
        theme::body(16.0),
        WHITE,
    );
    painter.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        icon::DOWN,
        theme::icons(15.0),
        if bright { WHITE } else { DIM },
    );
    let under = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max);
    painter.rect_filled(under, 0.0, if bright { WHITE } else { LINE });
    let response = finish(ui, response, Role::ComboBox, name);
    let frame = Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(4)
        .inner_margin(Margin::same(6));
    Popup::menu(&response).gap(4.0).frame(frame).show(|ui| {
        ui.set_width(width.max(130.0));
        ScrollArea::vertical().max_height(264.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, option) in options.iter().enumerate() {
                let (rect, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                if lit(&response) {
                    ui.painter()
                        .rect_filled(rect, 3.0, Color32::from_white_alpha(22));
                }
                ui.painter().text(
                    rect.left_center() + vec2(8.0, 0.0),
                    Align2::LEFT_CENTER,
                    option,
                    theme::body(15.0),
                    if i == *now || lit(&response) {
                        WHITE
                    } else {
                        DIM
                    },
                );
                if i == *now {
                    ui.painter().text(
                        rect.right_center() - vec2(12.0, 0.0),
                        Align2::RIGHT_CENTER,
                        icon::CHECK,
                        theme::icons(15.0),
                        WHITE,
                    );
                }
                if finish(ui, response, Role::Button, option).clicked() {
                    *now = i;
                    ui.close();
                }
            }
        });
    });
}

const ROW: f32 = 48.0;

/// A name on the left with something to change on the right.
fn row(ui: &mut Ui, name: &str, sense: Sense) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        name,
        theme::body(16.0),
        WHITE,
    );
    let under = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max);
    ui.painter().rect_filled(under, 0.0, LINE);
    (rect, response)
}

pub fn toggle_row(ui: &mut Ui, name: &str, on: &mut bool) {
    let (rect, response) = row(ui, name, Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    let slide = ui.ctx().animate_bool_with_time(response.id, *on, 0.15);
    let switch = Rect::from_center_size(rect.right_center() - vec2(21.0, 0.0), vec2(40.0, 22.0));
    let edge = if *on || lit(&response) {
        WHITE
    } else {
        Color32::from_white_alpha(110)
    };
    ui.painter().rect(
        switch,
        11.0,
        WHITE.gamma_multiply(slide),
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    let knob = pos2(switch.left() + 11.0 + 18.0 * slide, switch.center().y);
    let colour = if slide > 0.5 { Color32::BLACK } else { WHITE };
    ui.painter().circle_filled(knob, 6.0, colour);
    let (enabled, is_on) = (ui.is_enabled(), *on);
    let response = finish(ui, response, Role::CheckBox, name);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, is_on, name));
}

pub fn select_row(ui: &mut Ui, name: &str, now: &mut usize, options: &[&str]) {
    let (rect, _) = row(ui, name, Sense::hover());
    let width = 140.0;
    let place = Rect::from_min_size(
        pos2(rect.right() - width, rect.top() + 6.0),
        vec2(width, 36.0),
    );
    // Not a scope, because that would change where the next row goes
    let mut place = ui.new_child(UiBuilder::new().max_rect(place).id_salt(name));
    select(&mut place, name, now, options, width);
}

/// Drag, or focus it and use the arrow keys. Goes from 0 to 1.
pub fn slider_row(ui: &mut Ui, name: &str, value: &mut f32) {
    use eframe::egui::Key;
    let (rect, _) = row(ui, name, Sense::hover());
    let track = Rect::from_min_max(
        pos2(rect.right() - 190.0, rect.top() + 12.0),
        pos2(rect.right() - 50.0, rect.bottom() - 12.0),
    );
    let response = ui.interact(track, ui.scope_id().with(name), Sense::click_and_drag());
    if let Some(at) = response.interact_pointer_pos() {
        *value = ((at.x - track.left()) / track.width()).clamp(0.0, 1.0);
    }
    if response.has_focus() {
        let step = ui.input(|i| {
            i32::from(i.key_pressed(Key::ArrowRight)) - i32::from(i.key_pressed(Key::ArrowLeft))
        });
        *value = (*value + step as f32 * 0.05).clamp(0.0, 1.0);
    }
    let y = track.center().y;
    let knob = pos2(track.left() + track.width() * *value, y);
    let painter = ui.painter();
    painter.line_segment([track.left_center(), track.right_center()], (2.0, LINE));
    painter.line_segment([track.left_center(), knob], (2.0, WHITE));
    let size = if lit(&response) { 8.0 } else { 6.5 };
    painter.circle_filled(knob, size, WHITE);
    painter.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        format!("{:.0}%", *value * 100.0),
        theme::body(14.0),
        DIM,
    );
    finish(ui, response, Role::Slider, name);
}

#[derive(Clone, Copy, Default)]
pub struct Field<'a> {
    pub hint: &'a str,
    pub password: bool,
    /// More than one makes it a box for longer writing.
    pub lines: usize,
    pub limit: usize,
    pub error: Option<&'a str>,
}

pub fn field(ui: &mut Ui, name: &str, value: &mut String, options: Field) -> Response {
    let many = options.lines > 1;
    ui.add_space(4.0);
    text(ui, name, theme::body(14.0), DIM);
    let edit = if many {
        TextEdit::multiline(value).desired_rows(options.lines)
    } else {
        TextEdit::singleline(value)
    };
    let margin = if many {
        Margin::symmetric(12, 9)
    } else {
        Margin::symmetric(0, 6)
    };
    // The name goes into the id so every field keeps its own cursor
    let response = ui.add(
        edit.id_salt(name)
            .password(options.password)
            .char_limit(if options.limit == 0 {
                200
            } else {
                options.limit
            })
            .hint_text(
                RichText::new(options.hint)
                    .font(theme::body(16.0))
                    .color(Color32::from_rgb(0x6F, 0x73, 0x7E)),
            )
            .font(theme::body(16.0))
            .text_color(WHITE)
            .frame(Frame::NONE.inner_margin(margin))
            .desired_width(f32::INFINITY),
    );
    let colour = match (options.error, response.has_focus() || response.hovered()) {
        (Some(_), _) => WARN,
        (None, true) => WHITE,
        (None, false) => Color32::from_white_alpha(60),
    };
    if many {
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::same(4),
            Stroke::new(1.0, colour),
            StrokeKind::Inside,
        );
    } else {
        let under = Rect::from_min_max(
            pos2(response.rect.left(), response.rect.bottom() - 1.0),
            response.rect.max,
        );
        ui.painter().rect_filled(under, 0.0, colour);
    }
    let (enabled, shown) = (ui.is_enabled(), if options.password { "" } else { value });
    response.widget_info(|| {
        let mut info = WidgetInfo::text_edit(enabled, "", shown, options.hint);
        info.label = Some(name.into());
        info
    });
    if let Some(error) = options.error {
        text(ui, error, theme::body(14.0), WARN);
    }
    ui.add_space(6.0);
    response
}

/// Something in a list you can pick: a name, a smaller line, and words on the right.
pub fn list_button(ui: &mut Ui, name: &str, note: &str, right: &str) -> Response {
    let size = vec2(ui.available_width(), 54.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let move_in = ui
        .ctx()
        .animate_bool_with_time(response.id.with("arrow"), lit(&response), 0.2);
    let painter = ui.painter();
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), 1.0));
    painter.rect_filled(
        top,
        0.0,
        Color32::from_white_alpha(31 + (90.0 * move_in) as u8),
    );
    let short = |words: &str, size: f32, colour: Color32, width: f32| {
        let mut job = eframe::egui::text::LayoutJob::simple_singleline(
            words.into(),
            theme::body(size),
            colour,
        );
        job.wrap = eframe::egui::text::TextWrapping::truncate_at_width(width);
        painter.layout_job(job)
    };
    let room = rect.width() - 100.0;
    painter.galley(
        rect.min + vec2(0.0, 7.0),
        short(name, 16.0, WHITE, room),
        WHITE,
    );
    painter.galley(
        rect.min + vec2(0.0, 29.0),
        short(note, 13.5, DIM, room),
        DIM,
    );
    painter.text(
        rect.right_center() - vec2(24.0 * move_in, 0.0),
        Align2::RIGHT_CENTER,
        right,
        theme::body(15.0),
        if lit(&response) { WHITE } else { DIM },
    );
    painter.text(
        rect.right_center() + vec2(-6.0 * (1.0 - move_in), 0.0),
        Align2::RIGHT_CENTER,
        icon::ARROW,
        theme::icons(16.0),
        WHITE.gamma_multiply(move_in),
    );
    finish(ui, response, Role::Button, name)
}

/// Remembers which row asked "are you sure?", so deleting takes two clicks.
pub fn delete_button(ui: &mut Ui, name: &str) -> bool {
    let id = ui.scope_id().with(("sure", name));
    let asking = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if !asking {
        if icon_button(ui, icon::DELETE, name).clicked() {
            ui.data_mut(|d| d.insert_temp(id, true));
        }
        return false;
    }
    let yes = link(ui, None, "Delete").clicked();
    if yes || link(ui, None, "Keep").clicked() {
        ui.data_mut(|d| d.remove::<bool>(id));
    }
    yes
}
