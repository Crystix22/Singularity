//! Fonts, colours and the logo.

use std::sync::Arc;

use eframe::egui::{
    Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect,
    Shape, Stroke, TextFormat, Visuals, epaint::PathStroke, text::LayoutJob, vec2,
};

pub const WHITE: Color32 = Color32::from_rgb(0xF3, 0xF4, 0xF7);
pub const DIM: Color32 = Color32::from_rgb(0xA2, 0xA6, 0xB1);

/// Codes in the Tabler icon font.
pub mod icon {
    pub const CINEMA: char = '\u{eafa}';
    pub const CLOSE: char = '\u{eb55}';
    pub const MAXIMISE: char = '\u{eb2c}';
    pub const MINIMISE: char = '\u{eaf2}';
    pub const RESTORE: char = '\u{ea7a}';
    pub const SOUND_OFF: char = '\u{f1c3}';
    pub const SOUND_ON: char = '\u{eb51}';
}

pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("title".into()))
}
pub fn icons(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}
pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let files: [(&str, &'static [u8]); 4] = [
        (
            "michroma",
            include_bytes!("../../../assets/fonts/Michroma-Regular.ttf"),
        ),
        (
            "saira",
            include_bytes!("../../../assets/fonts/Saira-Regular.ttf"),
        ),
        (
            "saira-medium",
            include_bytes!("../../../assets/fonts/Saira-Medium.ttf"),
        ),
        (
            "tabler",
            include_bytes!("../../../assets/fonts/tabler-icons.ttf"),
        ),
    ];
    for (name, bytes) in files {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "saira".into());
    for (family, font) in [
        ("title", "michroma"),
        ("medium", "saira-medium"),
        ("icons", "tabler"),
    ] {
        fonts.families.insert(
            FontFamily::Name(family.into()),
            vec![font.into(), "saira".into()],
        );
    }
    ctx.set_fonts(fonts);
    ctx.set_visuals(Visuals::dark());
}

/// Text with a gap between the letters, `spacing` points wide.
pub fn spaced_text(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    spacing: f32,
    colour: Color32,
) -> Rect {
    let format = TextFormat {
        font_id: font,
        extra_letter_spacing: spacing,
        color: colour,
        ..Default::default()
    };
    let galley = painter.layout_job(LayoutJob::single_section(text.to_owned(), format));
    let rect = align.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, colour);
    rect
}

/// A tiny black hole: a bright arc over the top, the disk across the middle, a thin arc below.
pub fn logo(painter: &Painter, rect: Rect, colour: Color32) {
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * (rect.width() / 64.0);
    let unit = rect.width() / 64.0;
    let arc = |radius: f32, from: f32, to: f32| -> Vec<Pos2> {
        (0..=24)
            .map(|i| {
                (from + (to - from) * i as f32 / 24.0)
                    .to_radians()
                    .sin_cos()
            })
            .map(|(sin, cos)| at(32.0 + cos * radius, 34.0 + sin * radius))
            .collect()
    };
    painter.add(Shape::line(
        arc(17.6, 193.0, 347.0),
        PathStroke::new(4.8 * unit, colour),
    ));
    painter.add(Shape::line(
        arc(18.6, 26.0, 154.0),
        PathStroke::new(1.9 * unit, colour),
    ));
    // The disk is a long thin lens
    let edge = |i: i32, side: f32| {
        let x = i as f32 / 16.0;
        at(x * 64.0, 35.0 + side * 2.75 * 4.0 * x * (1.0 - x))
    };
    let lens: Vec<Pos2> = (0..=16)
        .map(|i| edge(i, -1.0))
        .chain((1..16).rev().map(|i| edge(i, 1.0)))
        .collect();
    painter.add(Shape::convex_polygon(lens, colour, Stroke::NONE));
}
