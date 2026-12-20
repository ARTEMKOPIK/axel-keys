use eframe::egui::{self, *};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(14, 14, 17);
pub const SIDE_BG: Color32 = Color32::from_rgb(15, 15, 19);
pub const CARD: Color32 = Color32::from_rgb(21, 21, 26);
pub const CARD2: Color32 = Color32::from_rgb(25, 25, 31);
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 15);
pub const TEXT: Color32 = Color32::from_rgb(244, 244, 247);
pub const MUTED: Color32 = Color32::from_rgb(154, 154, 168);
pub const DIM: Color32 = Color32::from_rgb(103, 103, 119);
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(117, 132, 255);

pub fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h = (h.fract() + 1.0) % 1.0 * 6.0;
    let i = h.floor() as i32;
    let f = h - h.floor();
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i % 6 {
        0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t),
        3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q),
    };
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

pub fn with_a(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (c.r() as f32 * a) as u8,
        (c.g() as f32 * a) as u8,
        (c.b() as f32 * a) as u8,
        (a * 255.0) as u8,
    )
}

pub fn regular(s: f32) -> FontId { FontId::proportional(s) }
pub fn medium(s: f32) -> FontId { FontId::new(s, FontFamily::Name("medium".into())) }
pub fn semibold(s: f32) -> FontId { FontId::new(s, FontFamily::Name("semibold".into())) }
pub fn bold(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }

pub fn cr(r: f32) -> CornerRadius { CornerRadius::same(r as u8) }

pub fn label(p: &Painter, pos: Pos2, anchor: Align2, s: &str, f: FontId, c: Color32) {
    p.text(pos, anchor, s, f, c);
}

pub fn wrapped(p: &Painter, rect: Rect, s: &str, f: FontId, c: Color32) -> Rect {
    let galley = p.layout(s.to_owned(), f, c, rect.width());
    let size = galley.size();
    p.galley(rect.min, galley, c);
    Rect::from_min_size(rect.min, size)
}

pub fn card(p: &Painter, rect: Rect, radius: f32, fill: Color32, stroke: Color32) {
    p.rect_filled(rect, cr(radius), fill);
    p.rect_stroke(rect, cr(radius), Stroke::new(1.0, stroke), StrokeKind::Inside);
    // faint top sheen
    let top = Rect::from_min_size(rect.min + vec2(1.0, 1.0), vec2(rect.width() - 2.0, 1.0));
    p.rect_filled(top, cr(radius), Color32::from_rgba_unmultiplied(255, 255, 255, 6));
}

pub fn interact_at(ui: &Ui, rect: Rect) -> Response {
    let id = ui.id().with((rect.min.x.to_bits(), rect.min.y.to_bits(), rect.width().to_bits()));
    ui.interact(rect, id, Sense::click())
}
pub fn interact_drag(ui: &Ui, rect: Rect) -> Response {
    let id = ui.id().with((rect.min.x.to_bits(), rect.min.y.to_bits(), rect.width().to_bits(), 77u32));
    ui.interact(rect, id, Sense::click_and_drag())
}

pub fn switch(ui: &mut Ui, rect: Rect, on: &mut bool) {
    let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() { *on = !*on; }
    let p = ui.painter();
    let track = if *on { Color32::from_rgb(235, 235, 242) } else { Color32::from_rgb(42, 42, 52) };
    p.rect_filled(rect, cr(rect.height() * 0.5), track);
    if !*on { p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, Color32::from_white_alpha(16)), StrokeKind::Inside); }
    let r = (rect.height() * 0.5 - 3.0).max(4.0);
    let x = if *on { rect.right() - r - 3.0 } else { rect.left() + r + 3.0 };
    p.circle_filled(pos2(x, rect.center().y), r, if *on { Color32::from_rgb(14, 14, 17) } else { Color32::from_rgb(198, 198, 212) });
}

pub fn pill(ui: &mut Ui, rect: Rect, text: &str, active: bool, size: f32) -> bool {
    let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let fill = if active { Color32::WHITE } else { CARD2 };
    let stroke = if active { Color32::TRANSPARENT } else { BORDER };
    p.rect_filled(rect, cr(rect.height() * 0.5), fill);
    p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, stroke), StrokeKind::Inside);
    label(p, rect.center(), Align2::CENTER_CENTER, text, medium(size),
          if active { Color32::from_rgb(14, 14, 17) } else { Color32::from_rgb(214, 214, 224) });
    resp.clicked()
}

pub fn checkbox(ui: &mut Ui, rect: Rect, checked: &mut bool) {
    let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() { *checked = !*checked; }
    let p = ui.painter();
    if *checked {
        p.rect_filled(rect, cr(5.0), Color32::from_rgb(232, 232, 240));
        let c = rect.center();
        let pts = vec![
            pos2(c.x - 4.2, c.y + 0.2), pos2(c.x - 1.2, c.y + 3.2), pos2(c.x + 4.8, c.y - 3.2)
        ];
        p.add(Shape::line(pts, Stroke::new(1.8, Color32::from_rgb(14, 14, 17))));
    } else {
        p.rect_filled(rect, cr(5.0), Color32::from_rgb(28, 28, 35));
        p.rect_stroke(rect, cr(5.0), Stroke::new(1.0, Color32::from_white_alpha(36)), StrokeKind::Inside);
    }
}

pub fn button(ui: &mut Ui, rect: Rect, text: &str, kind: BtnKind) -> bool {
    let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let (fill, stroke, tc) = match kind {
        BtnKind::Neutral => (CARD2, Color32::from_white_alpha(28), TEXT),
        BtnKind::Danger => (Color32::from_rgb(46, 24, 28), Color32::from_rgb(118, 54, 62), Color32::from_rgb(255, 174, 180)),
    };
    p.rect_filled(rect, cr(rect.height() * 0.5), fill);
    p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, stroke), StrokeKind::Inside);
    label(p, rect.center(), Align2::CENTER_CENTER, text, medium(12.0), tc);
    resp.clicked()
}
pub enum BtnKind { Neutral, Danger }

pub fn slider(ui: &mut Ui, rect: Rect, value: &mut f32, hue_mode: bool, accent: Color32) -> bool {
    let resp = interact_drag(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let track = Rect::from_min_max(pos2(rect.left(), rect.center().y - 4.0), pos2(rect.right(), rect.center().y + 4.0));
    p.rect_filled(track.expand(1.0), cr(5.0), Color32::from_rgb(34, 34, 42));
    let n = 100;
    for i in 0..n {
        let a = i as f32 / n as f32;
        let b = (i + 1) as f32 / n as f32;
        let x0 = lerp(track.left()..=track.right(), a);
        let x1 = lerp(track.left()..=track.right(), b) + 0.5;
        let seg = Rect::from_min_max(pos2(x0, track.top()), pos2(x1.min(track.right()), track.bottom()));
        let col = if hue_mode {
            hsv(a, 0.88, 0.96)
        } else {
            let t = a * (0.35 + 0.65 * value.max(0.05));
            let base = with_a(accent, 1.0);
            let dark = Color32::from_rgb(44, 44, 54);
            Color32::from_rgb(
                (dark.r() as f32 + (base.r() as f32 - dark.r() as f32) * t) as u8,
                (dark.g() as f32 + (base.g() as f32 - dark.g() as f32) * t) as u8,
                (dark.b() as f32 + (base.b() as f32 - dark.b() as f32) * t) as u8,
            )
        };
        p.rect_filled(seg, 0.0, col);
    }
    let mut changed = false;
    if let Some(pos) = resp.interact_pointer_pos() {
        if resp.clicked() || resp.dragged() {
            *value = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            changed = true;
        }
    }
    let hx = lerp(rect.left()..=rect.right(), *value);
    let hc = pos2(hx, rect.center().y);
    p.circle_filled(hc + vec2(0.0, 1.5), 9.0, Color32::from_black_alpha(90));
    p.circle_filled(hc, 8.0, Color32::WHITE);
    p.circle_stroke(hc, 8.0, Stroke::new(1.0, Color32::from_black_alpha(40)));
    changed
}

pub fn draw_icon(p: &Painter, kind: usize, c: Pos2, col: Color32) {
    let s = Stroke::new(1.55, col);
    let r = 6.5;
    match kind {
        0 => { // home
            let pts = vec![pos2(c.x - r, c.y - 0.5), pos2(c.x, c.y - r - 1.5), pos2(c.x + r, c.y - 0.5)];
            p.add(Shape::line(pts, s));
            p.add(Shape::line(vec![pos2(c.x - r + 1.4, c.y - 0.8), pos2(c.x - r + 1.4, c.y + r), pos2(c.x + r - 1.4, c.y + r), pos2(c.x + r - 1.4, c.y - 0.8)], s));
            p.add(Shape::line(vec![pos2(c.x - 1.4, c.y + r), pos2(c.x - 1.4, c.y + 1.8), pos2(c.x + 1.4, c.y + 1.8), pos2(c.x + 1.4, c.y + r)], s));
        }
        1 => { // correction / wand sparkle
            p.line_segment([pos2(c.x - 5.5, c.y + 5.5), pos2(c.x + 3.8, c.y - 3.8)], s);
            p.circle_filled(pos2(c.x + 5.0, c.y - 5.0), 1.3, col);
            p.line_segment([pos2(c.x + 1.5, c.y - 6.5), pos2(c.x + 1.5, c.y - 3.0)], s);
            p.line_segment([pos2(c.x - 0.2, c.y - 4.8), pos2(c.x + 3.2, c.y - 4.8)], s);
        }
        2 => { // hints spark / bulb
            p.circle_stroke(pos2(c.x, c.y - 1.2), 4.2, s);
            p.line_segment([pos2(c.x - 2.0, c.y + 3.8), pos2(c.x + 2.0, c.y + 3.8)], s);
            p.line_segment([pos2(c.x - 1.2, c.y + 6.1), pos2(c.x + 1.2, c.y + 6.1)], s);
        }
        3 => { // apps grid
            for dx in [-3.3_f32, 3.3] { for dy in [-3.3_f32, 3.3] {
                p.rect_stroke(Rect::from_center_size(c + vec2(dx, dy), vec2(4.8, 4.8)), cr(1.4), s, StrokeKind::Inside);
            }}
        }
        4 => { // learning book
            p.add(Shape::line(vec![pos2(c.x, c.y - 4.8), pos2(c.x - 6.0, c.y - 3.6), pos2(c.x - 6.0, c.y + 3.8), pos2(c.x, c.y + 4.8), pos2(c.x + 6.0, c.y + 3.8), pos2(c.x + 6.0, c.y - 3.6), pos2(c.x, c.y - 4.8)], s));
            p.line_segment([pos2(c.x, c.y - 4.8), pos2(c.x, c.y + 4.8)], s);
        }
        5 => { // appearance sliders
            for (i, y) in [-4.0_f32, 0.0, 4.0].iter().enumerate() {
                p.line_segment([pos2(c.x - 6.0, c.y + y), pos2(c.x + 6.0, c.y + y)], Stroke::new(1.45, col));
                let kx = c.x + [-4.0_f32, 2.2, -1.5][i];
                p.circle_filled(pos2(kx, c.y + y), 2.2, Color32::from_rgb(15, 15, 19));
                p.circle_stroke(pos2(kx, c.y + y), 2.2, Stroke::new(1.4, col));
            }
        }
        _ => { // system gear
            p.circle_stroke(c, 3.4, s);
            p.circle_filled(c, 1.4, col);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 4.8, c + d * 6.8], s);
            }
        }
    }
}

pub fn draw_sidebar(ui: &mut Ui, app: &mut crate::App) {
    let p = ui.painter();
    let r = ui.max_rect();
    // divider
    p.line_segment([pos2(r.right() - 0.5, 0.0), pos2(r.right() - 0.5, r.bottom())], Stroke::new(1.0, Color32::from_white_alpha(12)));
    // logo
    let logo = Rect::from_min_size(pos2(20.0, 24.0), vec2(38.0, 38.0));
    p.rect_filled(logo, cr(11.0), Color32::WHITE);
    label(p, logo.center(), Align2::CENTER_CENTER, "A", bold(22.0), Color32::from_rgb(12, 12, 15));
    label(p, pos2(68.0, 34.0), Align2::LEFT_CENTER, "Axel Keys", semibold(16.0), TEXT);
    p.circle_filled(pos2(72.0, 51.0), 3.0, Color32::from_rgb(82, 214, 130));
    label(p, pos2(80.0, 51.5), Align2::LEFT_CENTER, "работает", medium(10.5), MUTED);

    let items = [
        ("Главная", crate::Section::Main, 0usize),
        ("Исправление", crate::Section::Correction, 1),
        ("Подсказки", crate::Section::Hints, 2),
        ("Приложения", crate::Section::Apps, 3),
        ("Обучение", crate::Section::Learning, 4),
        ("Внешний вид", crate::Section::Appearance, 5),
        ("Система", crate::Section::System, 6),
    ];
    let start_y = 98.0;
    for (i, (name, sec, icon)) in items.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(12.0, start_y + i as f32 * 40.0), vec2(206.0, 34.0));
        let active = app.section == *sec;
        let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
        if resp.clicked() { app.section = *sec; }
        let p = ui.painter();
        if active {
            p.rect_filled(rect, cr(10.0), Color32::from_rgba_unmultiplied(255, 255, 255, 26));
            p.rect_stroke(rect, cr(10.0), Stroke::new(1.0, Color32::from_white_alpha(20)), StrokeKind::Inside);
        } else if resp.hovered() {
            p.rect_filled(rect, cr(10.0), Color32::from_white_alpha(7));
        }
        let c = pos2(36.0, rect.center().y);
        draw_icon(p, *icon, c, if active { TEXT } else { MUTED });
        label(p, pos2(58.0, rect.center().y - 0.3), Align2::LEFT_CENTER, name, medium(12.5),
              if active { TEXT } else { Color32::from_rgb(170, 170, 184) });
    }
    let note = "Всё считается на этом\nкомпьютере, без сети";
    let mut y = r.bottom() - 62.0;
    for line in note.lines() {
        label(p, pos2(20.0, y), Align2::LEFT_CENTER, line, regular(10.0), DIM);
        y += 15.0;
    }
}
