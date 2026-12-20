use eframe::egui::{self, *};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub const BG: Color32 = Color32::from_rgb(14, 14, 17);
pub const SIDE_BG: Color32 = Color32::from_rgb(15, 15, 19);
pub const CARD: Color32 = Color32::from_rgb(21, 21, 26);
pub const CARD2: Color32 = Color32::from_rgb(25, 25, 31);
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 15);
pub const TEXT: Color32 = Color32::from_rgb(244, 244, 247);
pub const MUTED: Color32 = Color32::from_rgb(154, 154, 168);
pub const DIM: Color32 = Color32::from_rgb(103, 103, 119);
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(117, 132, 255);

static GLASS: AtomicBool = AtomicBool::new(false);
pub fn set_glass(v: bool) { GLASS.store(v, Ordering::Relaxed); }
pub fn is_glass() -> bool { GLASS.load(Ordering::Relaxed) }

pub fn blob(p: &Painter, center: Pos2, radius: f32, color: Color32, strength: f32) {
    let layers = 16;
    for i in (1..=layers).rev() {
        let t = i as f32 / layers as f32;
        let r = radius * t;
        p.circle_filled(center, r, with_a(color, strength * 0.036));
    }
}

/// Paints the full liquid-glass backdrop in window coordinates.
/// The painter clip decides whether the sidebar or the main panel sees it,
/// so both panels can call this and get one continuous canvas.
pub fn draw_glass_background(ui: &Ui) {
    let p = ui.painter();
    let full = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 660.0));
    p.rect_filled(full, 0.0, Color32::from_rgb(8, 11, 20));
    let tt = crate::motion::t();
    let drift = |i: usize| -> Vec2 {
        let f = i as f32;
        vec2((tt * 0.09 + f * 1.3).sin() * 16.0, (tt * 0.07 + f * 2.1).cos() * 11.0)
    };
    blob(p, pos2(120.0, 95.0) + drift(0), 390.0 + (tt * 0.17).sin() * 10.0, Color32::from_rgb(54, 92, 255), 0.90);
    blob(p, pos2(880.0, 180.0) + drift(1), 430.0 + (tt * 0.13 + 1.0).sin() * 12.0, Color32::from_rgb(125, 68, 255), 0.72);
    blob(p, pos2(105.0, 625.0) + drift(2), 370.0 + (tt * 0.15 + 2.0).sin() * 9.0, Color32::from_rgb(0, 164, 184), 0.56);
    blob(p, pos2(905.0, 595.0) + drift(3), 360.0 + (tt * 0.11 + 3.0).sin() * 13.0, Color32::from_rgb(255, 74, 138), 0.42);
    blob(p, pos2(520.0, 370.0) + drift(4), 330.0 + (tt * 0.19 + 4.0).sin() * 8.0, Color32::from_rgb(37, 99, 235), 0.40);

    // flowing liquid ribbons
    let ribbons = [
        (300.0_f32, 62.0_f32, 1.15_f32, 0.7_f32, Color32::from_rgb(96, 165, 250), 0.12_f32),
        (430.0, 46.0, 1.65, 2.1, Color32::from_rgb(192, 132, 252), 0.10),
        (545.0, 54.0, 1.30, 4.0, Color32::from_rgb(45, 212, 191), 0.08),
        (190.0, 36.0, 1.80, 5.2, Color32::from_rgb(244, 114, 182), 0.07),
    ];
    for (ri, (base, amp, freq, phase, color, alpha)) in ribbons.into_iter().enumerate() {
        // ленты медленно текут: фаза волны смещается во времени
        let live = phase + tt * (0.35 + 0.07 * ri as f32);
        let lift = (tt * 0.21 + ri as f32 * 1.7).sin() * 7.0;
        let wave: Vec<Pos2> = (0..=80).map(|i| {
            let t = i as f32 / 80.0;
            let x = t * 1000.0;
            let y = base + lift + (t * freq * std::f32::consts::TAU + live).sin() * amp
                + (t * 2.4 + live).cos() * amp * 0.28;
            pos2(x, y)
        }).collect();
        let shimmer = 0.72 + 0.28 * crate::motion::pulse(0.23 + 0.05 * ri as f32, phase);
        p.add(Shape::line(wave.clone(), Stroke::new(26.0, with_a(color, alpha * 0.26 * shimmer))));
        p.add(Shape::line(wave.clone(), Stroke::new(9.0, with_a(color, alpha * 0.55))));
        p.add(Shape::line(wave, Stroke::new(1.6, with_a(Color32::from_rgb(235, 245, 255), alpha * 0.95))));
    }

    // fine specular dust
    for i in 0..70 {
        let fi = i as f32;
        let x = (fi * 197.3 + 31.0) % 1000.0;
        let y = (fi * 83.7 + 17.0) % 660.0;
        let r = 0.6 + (i % 3) as f32 * 0.45;
        let twinkle = 0.65 + 0.35 * crate::motion::pulse(0.35 + (i % 5) as f32 * 0.08, i as f32 * 0.9);
        let a = (0.10 + ((i * 13) % 7) as f32 * 0.025) * twinkle;
        let x = x + crate::motion::wave(0.12, i as f32 * 0.4) * 5.0;
        let y = y + crate::motion::wave(0.10, i as f32 * 0.7) * 4.0;
        p.circle_filled(pos2(x, y), r, with_a(Color32::WHITE, a));
    }
}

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
    if is_glass() {
        // soft drop shadow under the floating glass slab
        p.rect_filled(rect.translate(vec2(0.0, 9.0)).expand(3.0), cr(radius + 3.0), Color32::from_black_alpha(30));
        p.rect_filled(rect.translate(vec2(0.0, 4.0)).expand(1.5), cr(radius + 1.5), Color32::from_black_alpha(34));
        // frosted translucent body: slightly denser for inputs/secondary cards
        let denser = fill == CARD2 || fill.r() > 30;
        let tint = if denser { Color32::from_rgb(225, 235, 255) } else { Color32::from_rgb(210, 224, 255) };
        let base_a = if denser { 0.115 } else { 0.085 };
        p.rect_filled(rect, cr(radius), with_a(tint, base_a));
        // upper light sheen
        let top_h = rect.height() * 0.46;
        let top = Rect::from_min_size(rect.min + vec2(1.0, 1.0), vec2(rect.width() - 2.0, top_h));
        p.rect_filled(top, cr(radius), with_a(Color32::WHITE, 0.055));
        // lower cool depth
        let bot = Rect::from_min_size(pos2(rect.left() + 1.0, rect.bottom() - top_h * 0.65), vec2(rect.width() - 2.0, top_h * 0.65 - 1.0));
        p.rect_filled(bot, cr(radius), with_a(Color32::from_rgb(8, 16, 40), 0.10));
        // double rounded rim: bright outer, dark inner refraction line
        p.rect_stroke(rect, cr(radius), Stroke::new(1.15, Color32::from_white_alpha(58)), StrokeKind::Inside);
        p.rect_stroke(rect.shrink(1.4), cr(radius - 1.0), Stroke::new(1.0, Color32::from_black_alpha(28)), StrokeKind::Inside);
        // specular highlight along the top rim
        let hl_w = (rect.width() - radius * 2.0).max(10.0);
        let hl = Rect::from_min_size(pos2(rect.left() + radius, rect.top() + 1.0), vec2(hl_w, 1.4));
        p.rect_filled(hl, cr(1.0), Color32::from_white_alpha(110));
        // tiny brighter corner glints
        let gl = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 1.0), vec2(22.0, 1.6));
        p.rect_filled(gl, cr(1.0), Color32::from_white_alpha(180));
        return;
    }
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
    if is_glass() {
        let track = if *on { with_a(Color32::from_rgb(96, 142, 255), 0.92) } else { with_a(Color32::WHITE, 0.14) };
        p.rect_filled(rect, cr(rect.height() * 0.5), track);
        p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, Color32::from_white_alpha(if *on { 95 } else { 42 })), StrokeKind::Inside);
        if *on { p.rect_filled(rect.expand(2.0), cr(rect.height() * 0.5 + 2.0), with_a(Color32::from_rgb(96, 142, 255), 0.16)); }
        let r = (rect.height() * 0.5 - 3.0).max(4.0);
        let x = if *on { rect.right() - r - 3.0 } else { rect.left() + r + 3.0 };
        p.circle_filled(pos2(x, rect.center().y + 0.8), r + 1.0, Color32::from_black_alpha(55));
        p.circle_filled(pos2(x, rect.center().y), r, Color32::WHITE);
        return;
    }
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
    if is_glass() {
        if active {
            p.rect_filled(rect.translate(vec2(0.0, 3.0)).expand(1.5), cr(rect.height() * 0.5 + 1.5), Color32::from_black_alpha(45));
            p.rect_filled(rect, cr(rect.height() * 0.5), with_a(Color32::from_rgb(240, 247, 255), 0.92));
            p.rect_filled(Rect::from_min_size(rect.min + vec2(8.0, 1.0), vec2(rect.width() - 16.0, 1.3)), cr(1.0), Color32::WHITE);
            p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, Color32::from_white_alpha(160)), StrokeKind::Inside);
        } else {
            p.rect_filled(rect, cr(rect.height() * 0.5), with_a(Color32::WHITE, 0.075));
            p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, Color32::from_white_alpha(42)), StrokeKind::Inside);
            let hl = Rect::from_min_size(pos2(rect.left() + rect.height() * 0.45, rect.top() + 1.0), vec2(rect.width() - rect.height() * 0.9, 1.0));
            p.rect_filled(hl, cr(1.0), Color32::from_white_alpha(80));
        }
        label(p, rect.center(), Align2::CENTER_CENTER, text, if active { semibold(size) } else { medium(size) },
              if active { Color32::from_rgb(14, 20, 36) } else { Color32::from_rgb(224, 230, 244) });
        return resp.clicked();
    }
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
        if is_glass() {
            p.rect_filled(rect.expand(1.5), cr(6.0), with_a(Color32::from_rgb(86, 140, 255), 0.18));
            p.rect_filled(rect, cr(5.5), with_a(Color32::from_rgb(84, 138, 255), 0.95));
            p.rect_stroke(rect, cr(5.5), Stroke::new(1.0, Color32::from_white_alpha(110)), StrokeKind::Inside);
        } else {
            p.rect_filled(rect, cr(5.0), Color32::from_rgb(232, 232, 240));
        }
        let c = rect.center();
        let pts = vec![
            pos2(c.x - 4.2, c.y + 0.2), pos2(c.x - 1.2, c.y + 3.2), pos2(c.x + 4.8, c.y - 3.2)
        ];
        p.add(Shape::line(pts, Stroke::new(1.9, Color32::WHITE)));
    } else {
        p.rect_filled(rect, cr(5.0), if is_glass() { with_a(Color32::WHITE, 0.08) } else { Color32::from_rgb(28, 28, 35) });
        p.rect_stroke(rect, cr(5.0), Stroke::new(1.0, Color32::from_white_alpha(if is_glass() { 70 } else { 36 })), StrokeKind::Inside);
    }
}

pub fn button(ui: &mut Ui, rect: Rect, text: &str, kind: BtnKind) -> bool {
    let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let (fill, stroke, tc) = match kind {
        BtnKind::Neutral => (CARD2, Color32::from_white_alpha(28), TEXT),
        BtnKind::Danger => (Color32::from_rgb(46, 24, 28), Color32::from_rgb(118, 54, 62), Color32::from_rgb(255, 174, 180)),
    };
    if is_glass() {
        let (gl_fill, gl_stroke, gl_text) = match kind {
            BtnKind::Neutral => (with_a(Color32::WHITE, 0.10), Color32::from_white_alpha(60), Color32::WHITE),
            BtnKind::Danger => (with_a(Color32::from_rgb(255, 86, 110), 0.20), with_a(Color32::from_rgb(255, 126, 145), 0.60), Color32::from_rgb(255, 205, 212)),
        };
        p.rect_filled(rect, cr(rect.height() * 0.5), gl_fill);
        p.rect_stroke(rect, cr(rect.height() * 0.5), Stroke::new(1.0, gl_stroke), StrokeKind::Inside);
        let hl = Rect::from_min_size(pos2(rect.left() + rect.height() * 0.45, rect.top() + 1.0), vec2(rect.width() - rect.height() * 0.9, 1.0));
        p.rect_filled(hl, cr(1.0), Color32::from_white_alpha(85));
        label(p, rect.center(), Align2::CENTER_CENTER, text, semibold(12.0), gl_text);
        return resp.clicked();
    }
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
    p.circle_filled(hc + vec2(0.0, 2.0), if is_glass() { 11.0 } else { 9.0 }, Color32::from_black_alpha(if is_glass() { 85 } else { 90 }));
    if is_glass() { p.circle_filled(hc, 10.0, with_a(accent, 0.22)); }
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
    if is_glass() {
        // smoked glass rail over the shared backdrop
        p.rect_filled(Rect::from_min_size(pos2(0.0, 0.0), vec2(230.0, 660.0)), 0.0, with_a(Color32::from_rgb(10, 14, 28), 0.38));
        p.rect_filled(Rect::from_min_size(pos2(0.0, 0.0), vec2(229.0, 660.0)), 0.0, with_a(Color32::from_rgb(165, 190, 255), 0.045));
        p.line_segment([pos2(r.right() - 0.7, 0.0), pos2(r.right() - 0.7, r.bottom())], Stroke::new(1.4, Color32::from_white_alpha(48)));
        p.line_segment([pos2(r.right() - 2.0, 0.0), pos2(r.right() - 2.0, r.bottom())], Stroke::new(1.0, Color32::from_black_alpha(70)));
    } else {
        // divider
        p.line_segment([pos2(r.right() - 0.5, 0.0), pos2(r.right() - 0.5, r.bottom())], Stroke::new(1.0, Color32::from_white_alpha(12)));
    }
    // logo
    let logo = Rect::from_min_size(pos2(20.0, 24.0), vec2(38.0, 38.0));
    p.rect_filled(logo, cr(11.0), Color32::WHITE);
    label(p, logo.center(), Align2::CENTER_CENTER, "A", bold(22.0), Color32::from_rgb(12, 12, 15));
    label(p, pos2(68.0, 34.0), Align2::LEFT_CENTER, "Axel Keys", semibold(16.0), TEXT);
    let live = crate::motion::pulse(0.55, 0.0);
    p.circle_filled(pos2(72.0, 51.0), 4.8 + live * 1.6, with_a(Color32::from_rgb(82, 214, 130), 0.14 + 0.10 * live));
    p.circle_filled(pos2(72.0, 51.0), 3.0, with_a(Color32::from_rgb(82, 214, 130), 0.78 + 0.22 * live));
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
    let has_update = app.upd.snapshot().has_update();
    for (i, (name, sec, icon)) in items.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(12.0, start_y + i as f32 * 40.0), vec2(206.0, 34.0));
        let active = app.section == *sec;
        let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
        if resp.clicked() { app.section = *sec; }
        let p = ui.painter();
        if active {
            if is_glass() {
                p.rect_filled(rect.translate(vec2(0.0, 3.0)).expand(1.0), cr(11.0), Color32::from_black_alpha(36));
                p.rect_filled(rect, cr(11.0), with_a(Color32::from_rgb(205, 222, 255), 0.17));
                p.rect_filled(Rect::from_min_size(rect.min + vec2(12.0, 1.0), vec2(rect.width() - 24.0, 1.2)), cr(1.0), Color32::from_white_alpha(120));
                p.rect_stroke(rect, cr(11.0), Stroke::new(1.1, Color32::from_white_alpha(62)), StrokeKind::Inside);
            } else {
                let live = crate::motion::pulse(0.4, i as f32 * 0.05);
                p.rect_filled(rect, cr(10.0), Color32::from_rgba_unmultiplied(255, 255, 255, 23 + (live * 5.0) as u8));
                p.rect_stroke(rect, cr(10.0), Stroke::new(1.0, Color32::from_white_alpha(17 + (live * 6.0) as u8)), StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(rect.min + vec2(0.0, 6.0), vec2(2.4, rect.height() - 12.0)), cr(1.0), with_a(ACCENT_BLUE, 0.55 + 0.35 * live));
            }
        } else if resp.hovered() {
            p.rect_filled(rect, cr(10.0), Color32::from_white_alpha(7));
        }
        let c = pos2(36.0, rect.center().y);
        draw_icon(p, *icon, c, if active { TEXT } else { MUTED });
        label(p, pos2(58.0, rect.center().y - 0.3), Align2::LEFT_CENTER, name, medium(12.5),
              if active { TEXT } else { Color32::from_rgb(170, 170, 184) });
        if *sec == crate::Section::System && has_update {
            p.circle_filled(pos2(rect.right() - 16.0, rect.center().y), 3.5, ACCENT_BLUE);
        }
    }
    let note = "Всё считается на этом\nкомпьютере, без сети";
    let mut y = r.bottom() - 62.0;
    for line in note.lines() {
        label(p, pos2(20.0, y), Align2::LEFT_CENTER, line, regular(10.0), DIM);
        y += 15.0;
    }
}

/// Height of the custom window title bar. The app content below is drawn
/// in the background layer, shifted down by this amount.
pub const TITLE_H: f32 = 40.0;

/// Custom frameless title bar: drag to move the window, minimize and close.
pub fn draw_titlebar(ctx: &Context) {
    let bar = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, TITLE_H));
    let glass = is_glass();
    egui::Area::new(Id::new("axel_titlebar"))
        .order(Order::Foreground)
        .fixed_pos(pos2(0.0, 0.0))
        .movable(false)
        .show(ctx, |ui| {
            let p = ui.painter().clone();
            let (line, _) = if glass {
                p.rect_filled(bar, 0.0, with_a(Color32::from_rgb(8, 11, 20), 0.62));
                p.rect_filled(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 1.0)), 0.0, Color32::from_white_alpha(26));
                p.rect_filled(Rect::from_min_size(pos2(0.0, 1.0), vec2(1000.0, 26.0)), 0.0, Color32::from_white_alpha(6));
                (Color32::from_white_alpha(22), 0)
            } else {
                p.rect_filled(bar, 0.0, BG);
                p.rect_filled(Rect::from_min_size(pos2(0.0, 1.0), vec2(1000.0, 18.0)), 0.0, Color32::from_white_alpha(4));
                (Color32::from_white_alpha(12), 0)
            };
            p.line_segment([pos2(0.0, TITLE_H - 0.5), pos2(1000.0, TITLE_H - 0.5)], Stroke::new(1.0, line));

            // window title, centered
            let title_col = if glass { Color32::from_rgb(196, 202, 222) } else { MUTED };
            label(&p, pos2(500.0, TITLE_H * 0.5 - 0.5), Align2::CENTER_CENTER, "Axel Keys", medium(11.5), title_col);

            // window buttons (right)
            let btn_w = 44.0;
            let btn_h = 28.0;
            let by = (TITLE_H - btn_h) * 0.5;
            let close = Rect::from_min_size(pos2(1000.0 - btn_w - 7.0, by), vec2(btn_w, btn_h));
            let min = Rect::from_min_size(pos2(1000.0 - btn_w * 2.0 - 9.0, by), vec2(btn_w, btn_h));

            // drag anywhere on the bar (buttons take priority below)
            let drag = ui.interact(bar, Id::new("axel_titlebar_drag"), Sense::click_and_drag());
            let mut start = drag.drag_started();
            if let Some(pos) = drag.interact_pointer_pos() {
                if close.contains(pos) || min.contains(pos) { start = false; }
            }
            if start {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }

            let rmin = ui.interact(min, Id::new("axel_titlebar_min"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if rmin.hovered() {
                p.rect_filled(min, cr(8.0), Color32::from_white_alpha(if glass { 30 } else { 16 }));
            }
            let mc = min.center();
            p.line_segment([pos2(mc.x - 6.0, mc.y), pos2(mc.x + 6.0, mc.y)],
                           Stroke::new(1.5, Color32::from_rgb(214, 218, 232)));
            if rmin.clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }

            let rclose = ui.interact(close, Id::new("axel_titlebar_close"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if rclose.hovered() {
                p.rect_filled(close, cr(8.0), Color32::from_rgb(196, 44, 54));
            }
            let cc = close.center();
            let xcol = if rclose.hovered() { Color32::WHITE } else { Color32::from_rgb(214, 218, 232) };
            p.line_segment([pos2(cc.x - 5.5, cc.y - 5.5), pos2(cc.x + 5.5, cc.y + 5.5)], Stroke::new(1.5, xcol));
            p.line_segment([pos2(cc.x - 5.5, cc.y + 5.5), pos2(cc.x + 5.5, cc.y - 5.5)], Stroke::new(1.5, xcol));
            if rclose.clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
}
