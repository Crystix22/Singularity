//! What Windows normally does for a window: moving, resizing, and knowing when nobody can see it.

use eframe::egui::{
    Context, CursorIcon, Id, PointerButton, Rect, ResizeDirection, Sense, Ui, ViewportCommand, pos2,
};

const EDGE: f32 = 6.0;

pub fn is_maximised(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Drag the top strip to move the window, double-click it to maximise.
pub fn title_bar(ui: &Ui, height: f32) {
    let all = ui.max_rect();
    let bar = Rect::from_min_max(all.min, pos2(all.max.x, all.min.y + height));
    let bar = ui.interact(bar, Id::unique("title bar"), Sense::click_and_drag());
    if bar.double_clicked() {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!is_maximised(ui.ctx())));
    } else if bar.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// Drag any edge or corner to resize. Returns true while the mouse is on one.
pub fn resize_edges(ctx: &Context, all: Rect) -> bool {
    use ResizeDirection as D;
    if is_maximised(ctx) {
        return false;
    }
    let Some(p) = ctx.input(|i| i.pointer.latest_pos()) else {
        return false;
    };
    let (left, right) = (p.x < all.left() + EDGE, p.x > all.right() - EDGE);
    let (top, bottom) = (p.y < all.top() + EDGE, p.y > all.bottom() - EDGE);
    let (direction, cursor) = match (left, right, top, bottom) {
        (true, _, true, _) => (D::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, _, true) => (D::SouthEast, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (D::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (D::SouthWest, CursorIcon::ResizeNeSw),
        (true, ..) => (D::West, CursorIcon::ResizeHorizontal),
        (_, true, ..) => (D::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (D::North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (D::South, CursorIcon::ResizeVertical),
        _ => return false,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
    true
}

pub fn is_minimised(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().minimized == Some(true))
}

/// True when this is the window being used: not minimised, hidden or behind another one.
pub fn is_active(ctx: &Context) -> bool {
    ctx.input(|i| {
        let info = i.viewport();
        info.focused != Some(false) && info.minimized != Some(true) && info.occluded != Some(true)
    })
}
