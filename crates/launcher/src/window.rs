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

/// True when the window is minimised, or completely covered by the one in front.
pub fn is_hidden(ctx: &Context) -> bool {
    let (info, ppp) = ctx.input(|i| (i.viewport().clone(), i.pixels_per_point));
    if info.minimized == Some(true) || info.occluded == Some(true) {
        return true;
    }
    info.focused == Some(false) && info.outer_rect.is_some_and(|rect| covered(rect * ppp))
}

/// Windows does not say when another window covers ours, so compare with the one in front.
#[cfg(windows)]
fn covered(ours: Rect) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowRect,
    };
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut class = [0u16; 32];
    // SAFETY: both calls only write into the buffers above, and cope with a window that has just closed
    let len = unsafe {
        let front = GetForegroundWindow();
        if front.is_null() || GetWindowRect(front, &mut r) == 0 {
            return false;
        }
        GetClassNameW(front, class.as_mut_ptr(), class.len() as i32)
    };
    // The desktop fills the screen too, but it is behind us
    let class = String::from_utf16_lossy(&class[..len.max(0) as usize]);
    if class == "Progman" || class == "WorkerW" {
        return false;
    }
    let front = Rect::from_min_max(
        pos2(r.left as f32, r.top as f32),
        pos2(r.right as f32, r.bottom as f32),
    );
    front.expand(1.0).contains_rect(ours)
}

#[cfg(not(windows))]
fn covered(_: Rect) -> bool {
    false
}
