use eframe::egui::{self, *};
use crate::{App, Section};
use crate::update;
use crate::ui_kit::*;

const X0: f32 = 258.0;
const X1: f32 = 972.0;
const W: f32 = X1 - X0;

pub fn draw_section(ui: &mut Ui, app: &mut App, _r: Rect) {
    match app.section {
        Section::Main => draw_main(ui, app),
        Section::Appearance => draw_appearance(ui, app),
        Section::Correction => draw_correction(ui, app),
        Section::Hints => draw_hints(ui, app),
        Section::Apps => draw_apps(ui, app),
        Section::Learning => draw_learning(ui, app),
        Section::System => draw_system(ui, app),
    }
}

fn header(ui: &Ui, title: &str, subtitle: &str) {
    let p = ui.painter();
    label(p, pos2(X0, 35.0), Align2::LEFT_CENTER, title, bold(27.0), TEXT);
    label(p, pos2(X0, 64.0), Align2::LEFT_CENTER, subtitle, regular(11.0), MUTED);
}

fn draw_main(ui: &mut Ui, app: &mut App) {
    header(ui, "Главная", "Ваша статистика и живая клавиатура");
    // mode toggle
    let seg = Rect::from_min_size(pos2(X1 - 154.0, 21.0), vec2(154.0, 34.0));
    {
        let p = ui.painter();
        card(p, seg, 17.0, CARD, BORDER);
    }
    let left = Rect::from_min_size(seg.min + vec2(3.0, 3.0), vec2(74.0, 28.0));
    let right = Rect::from_min_size(pos2(seg.center().x + 0.5, seg.top() + 3.0), vec2(75.0, 28.0));
    if pill(ui, left, "Общий", !app.troll, 11.5) { app.troll = false; }
    if pill(ui, right, "Тролль", app.troll, 11.5) { app.troll = true; }

    // подсказка о доступном обновлении
    if let Some(v) = app.upd.snapshot().update_version() {
        let b = Rect::from_min_size(pos2(X1 - 224.0, 60.0), vec2(224.0, 24.0));
        let resp = interact_at(ui, b).on_hover_cursor(CursorIcon::PointingHand);
        let p = ui.painter();
        let fill = if resp.hovered() { with_a(ACCENT_BLUE, 0.22) } else { with_a(ACCENT_BLUE, 0.13) };
        p.rect_filled(b, cr(12.0), fill);
        p.rect_stroke(b, cr(12.0), Stroke::new(1.0, with_a(ACCENT_BLUE, 0.55)), StrokeKind::Inside);
        label(p, b.center(), Align2::CENTER_CENTER, &format!("Доступна версия {v}"), medium(11.0), Color32::from_rgb(196, 204, 255));
        if resp.clicked() { app.section = Section::System; }
    }

    // stat cards
    let stats = [
        ("437", "Исправлено\nслов"),
        ("1749", "Сэкономлено\nнажатий"),
        ("214", "Принято\nподсказок"),
        ("100%", "Исправлений\nоставлено"),
    ];
    let gap = 12.0;
    let w = (W - gap * 3.0) / 4.0;
    for (i, (num, cap)) in stats.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(X0 + i as f32 * (w + gap), 86.0), vec2(w, 96.0));
        {
            let p = ui.painter();
            card(p, rect, 15.0, CARD, BORDER);
            label(p, pos2(rect.left() + 16.0, rect.top() + 33.0), Align2::LEFT_CENTER, num, bold(28.0), TEXT);
            let mut y = rect.top() + 58.0;
            for line in cap.lines() {
                label(p, pos2(rect.left() + 16.0, y), Align2::LEFT_CENTER, line, regular(10.0), MUTED);
                y += 13.0;
            }
        }
    }

    // demo input field
    let field = Rect::from_min_size(pos2(X0, 198.0), vec2(W, 48.0));
    let resp = interact_at(ui, field).on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() { app.field_active = !app.field_active; }
    {
        let p = ui.painter();
        card(p, field, 14.0, CARD2, if app.field_active { Color32::from_white_alpha(36) } else { BORDER });
        if !app.field_active {
            label(p, pos2(field.left() + 18.0, field.center().y), Align2::LEFT_CENTER,
                  "Нажмите и попробуйте: привет как дела. Подсказку берёт Tab", regular(11.5), MUTED);
            let kb = Rect::from_min_size(pos2(field.right() - 66.0, field.top() + 12.0), vec2(48.0, 24.0));
            p.rect_filled(kb, cr(6.0), if is_glass() { with_a(Color32::WHITE, 0.10) } else { Color32::from_rgb(34, 34, 43) });
            p.rect_stroke(kb, cr(6.0), Stroke::new(1.0, Color32::from_white_alpha(if is_glass() { 62 } else { 28 })), StrokeKind::Inside);
            label(p, kb.center(), Align2::CENTER_CENTER, "Tab", medium(10.0), Color32::from_rgb(205, 205, 218));
        } else {
            label(p, pos2(field.left() + 18.0, field.center().y), Align2::LEFT_CENTER, "привет как", medium(13.0), TEXT);
            let typed_w = p.layout_no_wrap("привет как".to_owned(), medium(13.0), TEXT).size().x + 6.0;
            label(p, pos2(field.left() + 18.0 + typed_w, field.center().y), Align2::LEFT_CENTER, " дела?", medium(13.0), DIM);
            let blink = 0.25 + 0.75 * crate::motion::blink(1.15, 0.55);
            p.rect_filled(Rect::from_min_size(pos2(field.left() + 18.0 + typed_w - 1.0, field.top() + 14.0), vec2(1.5, 20.0)), 0.0, with_a(ACCENT_BLUE, blink));
            label(p, pos2(field.right() - 18.0, field.center().y), Align2::RIGHT_CENTER, "Tab  принять", medium(10.5), ACCENT_BLUE);
        }
    }

    // live keyboard card
    let kbcard = Rect::from_min_size(pos2(X0, 258.0), vec2(W, 258.0));
    {
        let p = ui.painter();
        card(p, kbcard, 16.0, CARD, BORDER);
        label(p, pos2(kbcard.left() + 18.0, kbcard.top() + 22.0), Align2::LEFT_CENTER, "Живая клавиатура", semibold(13.5), TEXT);
        label(p, pos2(kbcard.left() + 18.0, kbcard.top() + 42.0), Align2::LEFT_CENTER,
              "чем ярче клавиша, тем вероятнее следующая буква", regular(10.5), MUTED);
        label(p, pos2(kbcard.right() - 18.0, kbcard.top() + 22.0), Align2::RIGHT_CENTER, "после «прекрас…»", regular(10.5), DIM);
    }
    let rows: [&[char]; 3] = [
        &['Й','Ц','У','К','Е','Н','Г','Ш','Щ','З','Х','Ъ'],
        &['Ф','Ы','В','А','П','Р','О','Л','Д','Ж','Э'],
        &['Я','Ч','С','М','И','Т','Ь','Б','Ю'],
    ];
    let key_w = 40.0;
    let key_h = 35.0;
    let kgap = 4.2;
    let mut row_y = kbcard.top() + 70.0;
    for row in rows {
        let total = row.len() as f32 * key_w + (row.len() as f32 - 1.0) * kgap;
        let mut x = kbcard.center().x - total * 0.5;
        for &ch in row {
            let rect = Rect::from_min_size(pos2(x, row_y), vec2(key_w, key_h));
            let prob: f32 = match ch {
                'О' => 1.0, 'С' => 0.72, 'Н' => 0.56, 'Л' => 0.25, 'Т' => 0.18, 'А' => 0.12, _ => 0.03,
            };
            // живые микродвижения: вероятные клавиши мягко дышат
            let live = 0.80 + 0.20 * crate::motion::pulse(0.72, prob * 2.6 + rect.left() * 0.006);
            let p = ui.painter();
            if is_glass() {
                let glow = with_a(Color32::from_rgb(92, 150, 255), (0.08 + 0.62 * prob) * live);
                if prob > 0.5 {
                    p.rect_filled(rect.expand(3.0 + 1.2 * live), cr(10.0), with_a(Color32::from_rgb(100, 156, 255), 0.18 * prob * live));
                }
                p.rect_filled(rect, cr(8.5), with_a(Color32::WHITE, (0.085 + 0.06 * prob) * live));
                p.rect_filled(rect, cr(8.5), with_a(Color32::from_rgb(92, 150, 255), (0.10 + 0.68 * prob) * live));
                p.rect_stroke(rect, cr(8.5), Stroke::new(1.0, Color32::from_white_alpha(42 + (prob * 110.0) as u8)), StrokeKind::Inside);
                let hl = Rect::from_min_size(pos2(rect.left() + 8.0, rect.top() + 1.0), vec2(rect.width() - 16.0, 1.1));
                p.rect_filled(hl, cr(1.0), Color32::from_white_alpha(if prob > 0.5 { 155 } else { 75 }));
                label(p, rect.center(), Align2::CENTER_CENTER, &ch.to_string(), if prob > 0.5 { semibold(12.0) } else { medium(12.0) }, Color32::WHITE);
                x += key_w + kgap;
                continue;
            }
            let base = Color32::from_rgb(29, 29, 37);
            let mut mix = (0.18 + 0.72 * prob) * live;
            if prob > 0.5 { mix = mix.min(0.95); }
            let fill = Color32::from_rgb(
                (base.r() as f32 + (146.0 - base.r() as f32) * mix) as u8,
                (base.g() as f32 + (160.0 - base.g() as f32) * mix) as u8,
                (base.b() as f32 + (225.0 - base.b() as f32) * mix) as u8,
            );
            if prob > 0.5 {
                p.rect_filled(rect.expand(3.2 + 1.0 * live), cr(10.0), with_a(ACCENT_BLUE, 0.13 * prob * live));
            }
            p.rect_filled(rect, cr(8.0), fill);
            p.rect_stroke(rect, cr(8.0), Stroke::new(1.0, Color32::from_white_alpha(12 + (prob * 32.0) as u8)), StrokeKind::Inside);
            label(p, rect.center(), Align2::CENTER_CENTER, &ch.to_string(), medium(12.0),
                  if prob > 0.5 { Color32::WHITE } else { Color32::from_rgb(218, 218, 228) });
            x += key_w + kgap;
        }
        row_y += key_h + 5.0;
    }
    let space = Rect::from_min_size(pos2(kbcard.center().x - 145.0, row_y + 2.0), vec2(290.0, 30.0));
    {
        let p = ui.painter();
        p.rect_filled(space, cr(8.0), if is_glass() { with_a(Color32::WHITE, 0.075) } else { Color32::from_rgb(27, 27, 34) });
        p.rect_stroke(space, cr(8.0), Stroke::new(1.0, Color32::from_white_alpha(if is_glass() { 48 } else { 13 })), StrokeKind::Inside);
        if is_glass() {
            let hl = Rect::from_min_size(pos2(space.left() + 18.0, space.top() + 1.0), vec2(space.width() - 36.0, 1.0));
            p.rect_filled(hl, cr(1.0), Color32::from_white_alpha(80));
        }
    }

    // chart card
    let chart = Rect::from_min_size(pos2(X0, 528.0), vec2(W, 108.0));
    {
        let p = ui.painter();
        card(p, chart, 16.0, CARD, BORDER);
        label(p, pos2(chart.left() + 18.0, chart.top() + 20.0), Align2::LEFT_CENTER, "Исправлений в день", semibold(13.5), TEXT);
        label(p, pos2(chart.right() - 18.0, chart.top() + 20.0), Align2::RIGHT_CENTER, "214 за неделю", regular(10.5), MUTED);
    }
    let data = [8.0_f32, 12.0, 10.0, 18.0, 14.0, 24.0, 17.0];
    let days = ["Пн","Вт","Ср","Чт","Пт","Сб","Вс"];
    let max = 24.0_f32;
    let bar_w = 26.0;
    let chart_x0 = chart.left() + 52.0;
    let bx_gap = (W - 104.0 - 7.0 * bar_w) / 6.0;
    // столбцы плавно вырастают при запуске, сегодняшний чуть дышит
    let grow = crate::motion::ease_in(0.7);
    let today = 1.0 + 0.06 * crate::motion::wave(0.6, 0.0);
    for (i, v) in data.iter().enumerate() {
        let x = chart_x0 + i as f32 * (bar_w + bx_gap);
        let full = 10.0 + (v / max) * 34.0;
        let h = (full * grow * if i == 5 { today } else { 1.0 }).max(2.0);
        let top = chart.top() + 84.0 - h;
        let p = ui.painter();
        let bar = Rect::from_min_size(pos2(x, top), vec2(bar_w, h));
        let col = if is_glass() {
            if i == 5 { with_a(Color32::from_rgb(92, 160, 255), 0.96) } else { with_a(Color32::from_rgb(150, 185, 255), 0.48) }
        } else if i == 5 { Color32::from_rgb(140, 151, 255) } else { Color32::from_rgb(72, 77, 120) };
        p.rect_filled(bar, cr(6.0), col);
        if is_glass() {
            let hl = Rect::from_min_size(pos2(bar.left() + 4.0, bar.top() + 1.0), vec2(bar.width() - 8.0, 1.4));
            p.rect_filled(hl, cr(1.0), Color32::from_white_alpha(100));
        }
        label(p, pos2(x + bar_w * 0.5, chart.bottom() - 10.0), Align2::CENTER_CENTER, days[i], regular(9.5), MUTED);
    }
}

fn draw_appearance(ui: &mut Ui, app: &mut App) {
    header(ui, "Внешний вид", "Подсветка подсказки, цвет и анимация");
    // mode buttons
    let modes = ["Как в Windows", "Русский", "English"];
    let widths = [134.0, 96.0, 96.0];
    let mut x = X0;
    for i in 0..3 {
        let rect = Rect::from_min_size(pos2(x, 86.0), vec2(widths[i], 34.0));
        if pill(ui, rect, modes[i], app.theme_btn == i, 11.5) { app.theme_btn = i; }
        x += widths[i] + 8.0;
    }
    let gb = Rect::from_min_size(pos2(X1 - 142.0, 86.0), vec2(142.0, 34.0));
    if pill(ui, gb, "Liquid Glass", app.glass, 11.5) { app.glass = !app.glass; }

    // animation chips
    {
        let p = ui.painter();
        label(p, pos2(X0, 151.0), Align2::LEFT_CENTER, "Анимация", regular(11.0), MUTED);
    }
    let anims = ["Блик", "Дух", "Волна", "Сияние", "Искры", "Нет"];
    let ax = X0 + 86.0;
    let agap = 8.0;
    let aw = (X1 - ax - agap * 5.0) / 6.0;
    for (i, name) in anims.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(ax + i as f32 * (aw + agap), 134.0), vec2(aw, 34.0));
        if pill(ui, rect, name, app.anim == i, 11.0) { app.anim = i; }
    }

    let preview = Rect::from_min_size(pos2(X0, 184.0), vec2(W, 208.0));
    let accent = app.accent();
    let anim_names = ["Блик", "Дух", "Волна", "Сияние", "Искры", "Нет"];
    let color_names = ["Синий","Фиолетовый","Розовый","Красный","Оранжевый","Салатовый","Голубой","Белый"];
    {
        let p = ui.painter();
        card(p, preview, 18.0, Color32::from_rgb(19, 19, 24), BORDER);
        // soft ambient tint inside preview, clipped to the card
        if app.anim != 5 {
            let cp = p.with_clip_rect(preview);
            for i in (1..=10).rev() {
                let rad = 24.0 + i as f32 * 15.0;
                cp.circle_filled(preview.center() + vec2(0.0, 4.0), rad, with_a(accent, 0.012 + 0.016 * app.intensity));
            }
        }
        label(p, pos2(preview.left() + 18.0, preview.top() + 20.0), Align2::LEFT_CENTER, "Предпросмотр", regular(10.5), DIM);
        let status = format!("{} · {}", anim_names[app.anim], if app.color_idx < 8 { color_names[app.color_idx] } else { "Свой цвет" });
        label(p, pos2(preview.right() - 18.0, preview.top() + 20.0), Align2::RIGHT_CENTER, &status, regular(10.5), MUTED);
    }
    draw_preview(ui, preview, app, accent);

    // colors
    {
        let p = ui.painter();
        label(p, pos2(X0, 430.0), Align2::LEFT_CENTER, "Цвет", regular(11.0), MUTED);
    }
    let palette = [
        (0.60_f32, 0.80_f32), (0.75, 0.72), (0.90, 0.70), (0.00, 0.80),
        (0.07, 0.88), (0.23, 0.72), (0.52, 0.75), (0.0, 0.0),
    ];
    let cx0 = X0 + 74.0;
    for (i, &(h, s)) in palette.iter().enumerate() {
        let c = pos2(cx0 + i as f32 * 40.0, 430.0);
        let hit = Rect::from_center_size(c, vec2(34.0, 34.0));
        let resp = interact_at(ui, hit).on_hover_cursor(CursorIcon::PointingHand);
        if resp.clicked() {
            app.color_idx = i;
            app.hue = h; app.sat = s;
        }
        let p = ui.painter();
        let col = if i == 7 { Color32::WHITE } else { hsv(h, s, 1.0) };
        p.circle_filled(c, 12.5, col);
        if app.color_idx == i {
            p.circle_stroke(c, 16.5, Stroke::new(1.8, Color32::WHITE));
        } else {
            p.circle_stroke(c, 13.0, Stroke::new(1.0, Color32::from_black_alpha(120)));
        }
    }

    // hue slider
    {
        let p = ui.painter();
        label(p, pos2(X0, 488.0), Align2::LEFT_CENTER, "Оттенок", regular(11.0), MUTED);
        let tr = Rect::from_min_size(pos2(X0 + 104.0, 474.0), vec2(W - 104.0, 28.0));
        if slider(ui, tr, &mut app.hue, true, accent) { app.color_idx = 99; }
    }
    let accent2 = app.accent();
    {
        let p = ui.painter().clone();
        label(&p, pos2(X0, 548.0), Align2::LEFT_CENTER, "Интенсивность", regular(11.0), MUTED);
        let tr = Rect::from_min_size(pos2(X0 + 104.0, 534.0), vec2(W - 104.0, 28.0));
        slider(ui, tr, &mut app.intensity, false, accent2);
        let info = Rect::from_min_size(pos2(X0, 590.0), vec2(W, 44.0));
        card(&p, info, 14.0, CARD, BORDER);
        label(&p, pos2(info.left() + 18.0, info.center().y), Align2::LEFT_CENTER,
              "Эффект применяется к подсказкам и живой клавиатуре", regular(11.0), MUTED);
        label(&p, pos2(info.right() - 18.0, info.center().y), Align2::RIGHT_CENTER,
              &format!("{:.0}%", app.intensity * 100.0), medium(11.0), TEXT);
    }
}

fn draw_preview(ui: &Ui, rect: Rect, app: &App, accent: Color32) {
    let p = ui.painter();
    let word = "прекрасно";
    let font = semibold(54.0);
    let galley = p.layout_no_wrap(word.to_owned(), font.clone(), Color32::WHITE);
    let size = galley.size();
    let pos = pos2(rect.center().x - size.x * 0.5, rect.center().y - size.y * 0.5 + 5.0);
    let tr = Rect::from_min_size(pos, size);
    let k = app.intensity.clamp(0.0, 1.0);
    let tt = crate::motion::t();
    match app.anim {
        0 => { // Блик: блик пробегает по слову
            p.text(pos + vec2(0.0, 4.0), Align2::LEFT_TOP, word, semibold(54.0), with_a(accent, 0.22 * k));
            p.text(pos, Align2::LEFT_TOP, word, font, Color32::from_rgb(250, 250, 255));
            // diagonal shimmer band, скользящая слева направо и обратно
            let sweep = crate::motion::orbit(0.32, 0.12);
            let bx = tr.left() - 28.0 + sweep * (tr.width() + 56.0);
            let band = Rect::from_center_size(pos2(bx, tr.center().y), vec2(54.0, tr.height() + 20.0));
            let off = 15.0;
            let pts = vec![
                band.left_top() + vec2(off, 0.0), band.right_top() + vec2(off, 0.0),
                band.right_bottom() + vec2(-off, 0.0), band.left_bottom() + vec2(-off, 0.0),
            ];
            let clip = Rect::from_min_size(tr.min + vec2(-2.0, -4.0), tr.size() + vec2(4.0, 8.0));
            p.with_clip_rect(clip).add(Shape::convex_polygon(pts, with_a(accent, 0.34 * k), Stroke::NONE));
            let sp = 0.55 + 0.45 * crate::motion::pulse(0.8, 0.0);
            draw_sparkle(p, tr.left_top() + vec2(-10.0, 12.0), 4.2 + 1.4 * sp, with_a(accent, 0.85 * k * sp));
            draw_sparkle(p, tr.right_top() + vec2(2.0, 2.0), 3.0 + 1.0 * crate::motion::pulse(1.1, 1.4), with_a(accent, 0.65 * k));
        }
        1 => { // Дух: облако дышит
            let br = crate::motion::breathe(0.45, 0.0);
            let r1 = 106.0 + 14.0 * br;
            let r2 = 78.0 + 11.0 * br;
            p.circle_filled(tr.center(), r1, with_a(accent, (0.045 + 0.035 * br) * k));
            p.circle_filled(tr.center(), r2, with_a(accent, (0.065 + 0.045 * br) * k));
            p.text(pos + vec2(0.0, -2.0 - 1.5 * br), Align2::LEFT_TOP, word, semibold(58.0), with_a(accent, (0.12 + 0.10 * br) * k));
            p.text(pos + vec2(0.0, 2.0 + 1.0 * br), Align2::LEFT_TOP, word, semibold(55.0), with_a(accent, 0.34 * k));
            p.text(pos, Align2::LEFT_TOP, word, font, Color32::from_rgb(247, 247, 255));
        }
        2 => { // Волна: линии бегут
            p.text(pos, Align2::LEFT_TOP, word, font, Color32::from_rgb(250, 250, 255));
            for phase in [0.0_f32, 1.7] {
                let live = phase + tt * 2.1;
                let pts: Vec<Pos2> = (0..=60).map(|i| {
                    let t = i as f32 / 60.0;
                    let x = tr.left() - 24.0 + t * (tr.width() + 48.0);
                    let y = tr.bottom() + 2.0 + (t * 16.0 + live).sin() * (4.5 + 1.2 * crate::motion::wave(0.5, phase));
                    pos2(x, y)
                }).collect();
                p.add(Shape::line(pts, Stroke::new(if phase == 0.0 { 2.4 } else { 1.2 }, with_a(accent, if phase == 0.0 { 0.85 * k } else { 0.4 * k }))));
            }
            let top_w = 140.0 + 18.0 * crate::motion::pulse(0.5, 0.3);
            p.rect_filled(Rect::from_center_size(tr.center() + vec2(0.0, -50.0), vec2(top_w, 2.0)), 1.0, with_a(accent, 0.3 * k));
        }
        3 => { // Сияние: кольца пульсируют
            let c = tr.center();
            let br = crate::motion::breathe(0.42, 0.5);
            let sc = 0.93 + 0.11 * br;
            let ap = 0.62 + 0.38 * br;
            for (rad, a) in [(136.0_f32, 0.16_f32), (112.0, 0.28), (84.0, 0.50)] {
                let rr = rad * sc;
                p.circle_filled(c, rr, with_a(accent, 0.035 * k * a * 3.0 * ap));
                p.circle_stroke(c, rr, Stroke::new(1.0, with_a(accent, a * k * 0.65 * ap)));
            }
            p.text(pos + vec2(0.0, 1.0), Align2::LEFT_TOP, word, semibold(56.0), with_a(accent, 0.42 * k));
            p.text(pos, Align2::LEFT_TOP, word, font, Color32::WHITE);
            let sp = 0.6 + 0.4 * crate::motion::pulse(0.7, 0.2);
            draw_sparkle(p, c + vec2(-84.0, -52.0), 4.2 + 2.0 * sp, with_a(accent, 0.9 * k * sp));
            draw_sparkle(p, c + vec2(86.0, 42.0), 3.5 + 1.5 * crate::motion::pulse(0.9, 1.1), with_a(accent, 0.8 * k));
        }
        4 => { // Искры: мерцают и медленно кружат
            p.text(pos + vec2(0.0, 2.0), Align2::LEFT_TOP, word, font.clone(), with_a(accent, 0.30 * k));
            p.text(pos, Align2::LEFT_TOP, word, font, Color32::from_rgb(250, 250, 255));
            let c = tr.center();
            for i in 0..42 {
                let fi = i as f32;
                let ang = fi * 2.39996 + tt * 0.28;
                let drift = (tt * (0.5 + (i % 5) as f32 * 0.14) + fi).sin() * 9.0;
                let rad = 48.0 + ((i * 37) % 90) as f32 + drift;
                let pos = c + vec2(ang.cos() * (size.x * 0.56 + rad), ang.sin() * (30.0 + rad * 0.68));
                if pos.x < rect.left() + 20.0 || pos.x > rect.right() - 20.0 || pos.y < rect.top() + 36.0 || pos.y > rect.bottom() - 14.0 { continue; }
                let r = 1.0 + ((i * 7) % 5) as f32 * 0.55;
                let tw = 0.55 + 0.45 * crate::motion::pulse(0.85 + (i % 7) as f32 * 0.08, fi);
                let a = (0.25 + 0.7 * k) * (0.35 + 0.65 * ((i % 5) as f32 / 4.0)) * tw;
                if i % 4 == 0 {
                    draw_sparkle(p, pos, 3.0 + r, with_a(accent, a));
                } else {
                    p.circle_filled(pos, r, with_a(accent, a));
                }
            }
        }
        _ => { // Нет
            p.text(pos, Align2::LEFT_TOP, word, font, Color32::from_rgb(242, 242, 246));
        }
    }
}

fn draw_sparkle(p: &Painter, c: Pos2, r: f32, col: Color32) {
    p.line_segment([c + vec2(-r, 0.0), c + vec2(r, 0.0)], Stroke::new(1.4, col));
    p.line_segment([c + vec2(0.0, -r), c + vec2(0.0, r)], Stroke::new(1.4, col));
    p.circle_filled(c, r * 0.24, col);
}

fn toggle_row(ui: &mut Ui, rect: Rect, title: &str, sub: &str, on: &mut bool) {
    let p = ui.painter();
    label(p, pos2(rect.left() + 20.0, rect.top() + 21.0), Align2::LEFT_CENTER, title, medium(13.5), TEXT);
    label(p, pos2(rect.left() + 20.0, rect.top() + 40.0), Align2::LEFT_CENTER, sub, regular(10.5), MUTED);
    let sw = Rect::from_min_size(pos2(rect.right() - 58.0, rect.top() + 19.0), vec2(40.0, 22.0));
    switch(ui, sw, on);
}

fn draw_correction(ui: &mut Ui, app: &mut App) {
    header(ui, "Исправление", "Автоматические исправления при вводе");
    let list = Rect::from_min_size(pos2(X0, 88.0), vec2(W, 300.0));
    let items = [
        ("Исправлять опечатки", "Частые опечатки и пропущенные буквы"),
        ("Менять раскладку", "ghbdtn → привет, случайная раскладка"),
        ("Сдвоенные буквы", "Сслучайные повторы → случайные"),
        ("Регистр и заглавные", "Заглавные после точки и в начале строки"),
        ("Склеивать лишние пробелы", "Лишние пробелы между словами"),
    ];
    {
        let p = ui.painter();
        card(p, list, 16.0, CARD, BORDER);
    }
    for i in 0..5 {
        let row = Rect::from_min_size(pos2(X0, 88.0 + i as f32 * 58.0), vec2(W, 58.0));
        let mut on = app.corr[i];
        toggle_row(ui, row, items[i].0, items[i].1, &mut on);
        app.corr[i] = on;
        if i > 0 {
            let p = ui.painter();
            p.line_segment([pos2(row.left() + 20.0, row.top()), pos2(row.right() - 20.0, row.top())], Stroke::new(1.0, Color32::from_white_alpha(10)));
        }
    }
    let ex = Rect::from_min_size(pos2(X0, 404.0), vec2(W, 128.0));
    {
        let p = ui.painter();
        card(p, ex, 16.0, CARD, BORDER);
        label(p, pos2(ex.left() + 20.0, ex.top() + 23.0), Align2::LEFT_CENTER, "Как это работает", regular(10.5), DIM);
        let y = ex.center().y + 8.0;
        label(p, pos2(ex.left() + 22.0, y), Align2::LEFT_CENTER, "прекрсано", semibold(25.0), DIM);
        let w1 = 126.0;
        // arrow
        let ax = ex.left() + 22.0 + w1 + 26.0;
        p.line_segment([pos2(ax, y), pos2(ax + 34.0, y)], Stroke::new(1.6, MUTED));
        p.add(Shape::line(vec![pos2(ax + 27.0, y - 5.0), pos2(ax + 34.0, y), pos2(ax + 27.0, y + 5.0)], Stroke::new(1.6, MUTED)));
        label(p, pos2(ax + 56.0, y), Align2::LEFT_CENTER, "прекрасно", semibold(25.0), TEXT);
        // pill
        let p2 = Rect::from_min_size(pos2(ex.right() - 112.0, ex.top() + 68.0), vec2(92.0, 28.0));
        if is_glass() {
            p.rect_filled(p2, cr(14.0), with_a(Color32::from_rgb(46, 190, 110), 0.22));
            p.rect_stroke(p2, cr(14.0), Stroke::new(1.0, with_a(Color32::from_rgb(120, 235, 165), 0.62)), StrokeKind::Inside);
            label(p, p2.center(), Align2::CENTER_CENTER, "исправлено", medium(10.5), Color32::from_rgb(162, 242, 188));
        } else {
            p.rect_filled(p2, cr(14.0), Color32::from_rgb(23, 46, 34));
            p.rect_stroke(p2, cr(14.0), Stroke::new(1.0, Color32::from_rgb(48, 104, 72)), StrokeKind::Inside);
            label(p, p2.center(), Align2::CENTER_CENTER, "исправлено", medium(10.5), Color32::from_rgb(133, 226, 165));
        }
    }
    let tip = Rect::from_min_size(pos2(X0, 548.0), vec2(W, 58.0));
    {
        let p = ui.painter();
        card(p, tip, 14.0, CARD2, BORDER);
        label(p, pos2(tip.left() + 20.0, tip.top() + 20.0), Align2::LEFT_CENTER, "Исправления срабатывают сразу при вводе", medium(12.0), TEXT);
        label(p, pos2(tip.left() + 20.0, tip.top() + 39.0), Align2::LEFT_CENTER, "Отмена — Ctrl+Z, программа вернёт исходный текст", regular(10.5), MUTED);
    }
}

fn draw_hints(ui: &mut Ui, app: &mut App) {
    header(ui, "Подсказки", "Что подсказывать и насколько смело");
    let list = Rect::from_min_size(pos2(X0, 90.0), vec2(W, 174.0));
    let items = [
        ("Дописывать слово по Tab", "Продолжение слова или фразы по нажатию Tab"),
        ("Живая клавиатура", "Подсвечивать вероятные следующие буквы"),
        ("Запоминать фразы", "Учитывать ваши частые формулировки"),
    ];
    {
        let p = ui.painter();
        card(p, list, 16.0, CARD, BORDER);
    }
    for i in 0..3 {
        let row = Rect::from_min_size(pos2(X0, 90.0 + i as f32 * 58.0), vec2(W, 58.0));
        let mut on = app.hint_on[i];
        toggle_row(ui, row, items[i].0, items[i].1, &mut on);
        app.hint_on[i] = on;
        if i > 0 {
            let p = ui.painter();
            p.line_segment([pos2(row.left() + 20.0, row.top()), pos2(row.right() - 20.0, row.top())], Stroke::new(1.0, Color32::from_white_alpha(10)));
        }
    }
    let boldcard = Rect::from_min_size(pos2(X0, 278.0), vec2(W, 118.0));
    {
        let p = ui.painter().clone();
        card(&p, boldcard, 16.0, CARD, BORDER);
        label(&p, pos2(boldcard.left() + 20.0, boldcard.top() + 23.0), Align2::LEFT_CENTER, "Смелость подсказок", semibold(13.5), TEXT);
        label(&p, pos2(boldcard.right() - 20.0, boldcard.top() + 23.0), Align2::RIGHT_CENTER, &format!("{:.0}%", app.courage * 100.0), medium(12.0), TEXT);
        label(&p, pos2(boldcard.left() + 20.0, boldcard.top() + 44.0), Align2::LEFT_CENTER, "Выше — длиннее и увереннее подсказки", regular(10.5), MUTED);
        let tr = Rect::from_min_size(pos2(boldcard.left() + 20.0, boldcard.top() + 58.0), vec2(boldcard.width() - 40.0, 28.0));
        slider(ui, tr, &mut app.courage, false, ACCENT_BLUE);
        label(&p, pos2(boldcard.left() + 20.0, boldcard.top() + 100.0), Align2::LEFT_CENTER, "Осторожно", regular(9.5), DIM);
        label(&p, pos2(boldcard.right() - 20.0, boldcard.top() + 100.0), Align2::RIGHT_CENTER, "Смело", regular(9.5), DIM);
    }
    let demo = Rect::from_min_size(pos2(X0, 410.0), vec2(W, 194.0));
    {
        let p = ui.painter();
        card(p, demo, 18.0, CARD, BORDER);
        label(p, pos2(demo.left() + 20.0, demo.top() + 23.0), Align2::LEFT_CENTER, "Живая подсказка", regular(10.5), DIM);
        let y = demo.top() + 82.0;
        label(p, pos2(demo.left() + 26.0, y), Align2::LEFT_CENTER, "привет как", semibold(26.0), TEXT);
        let typed_w = p.layout_no_wrap("привет как".to_owned(), semibold(26.0), TEXT).size().x + 10.0;
        label(p, pos2(demo.left() + 26.0 + typed_w, y), Align2::LEFT_CENTER, "дела?", semibold(26.0), DIM);
        let blink = 0.25 + 0.75 * crate::motion::blink(1.15, 0.55);
        p.rect_filled(Rect::from_min_size(pos2(demo.left() + 26.0 + typed_w - 2.0, y - 18.0), vec2(1.8, 36.0)), 0.0, with_a(ACCENT_BLUE, blink));
        let key = Rect::from_min_size(pos2(demo.right() - 106.0, y - 20.0), vec2(80.0, 36.0));
        p.rect_filled(key, cr(10.0), if is_glass() { with_a(Color32::WHITE, 0.10) } else { Color32::from_rgb(34, 34, 43) });
        p.rect_stroke(key, cr(10.0), Stroke::new(1.0, Color32::from_white_alpha(if is_glass() { 62 } else { 30 })), StrokeKind::Inside);
        label(p, key.center(), Align2::CENTER_CENTER, "Tab", medium(13.0), TEXT);
        p.line_segment([pos2(demo.left() + 22.0, demo.top() + 126.0), pos2(demo.right() - 22.0, demo.top() + 126.0)], Stroke::new(1.0, Color32::from_white_alpha(10)));
        label(p, pos2(demo.left() + 22.0, demo.top() + 153.0), Align2::LEFT_CENTER, "Tab — принять", regular(11.0), MUTED);
        label(p, pos2(demo.left() + 160.0, demo.top() + 153.0), Align2::LEFT_CENTER, "Esc — отклонить", regular(11.0), MUTED);
    }
}

fn draw_apps(ui: &mut Ui, app: &mut App) {
    header(ui, "Приложения", "Где Axel Keys работает, а где молчит");
    let gap = 14.0;
    let col_w = (W - gap) * 0.5;
    let row_h = 46.0;
    let row_gap = 9.0;
    for i in 0..app.apps.len() {
        let col = if i < 5 { 0 } else { 1 };
        let row = if i < 5 { i } else { i - 5 };
        let rect = Rect::from_min_size(pos2(X0 + col as f32 * (col_w + gap), 90.0 + row as f32 * (row_h + row_gap)), vec2(col_w, row_h));
        {
            let p = ui.painter();
            card(p, rect, 13.0, CARD, BORDER);
        }
        let cb = Rect::from_min_size(pos2(rect.left() + 15.0, rect.center().y - 9.0), vec2(18.0, 18.0));
        let mut checked = app.apps[i].1;
        checkbox(ui, cb, &mut checked);
        app.apps[i].1 = checked;
        let p = ui.painter();
        label(p, pos2(rect.left() + 45.0, rect.center().y - 0.5), Align2::LEFT_CENTER, app.apps[i].0, medium(12.0),
              if checked { TEXT } else { MUTED });
    }
    let info = Rect::from_min_size(pos2(X0, 374.0), vec2(W, 230.0));
    {
        let p = ui.painter();
        card(p, info, 16.0, CARD, BORDER);
        label(p, pos2(info.left() + 20.0, info.top() + 24.0), Align2::LEFT_CENTER, "Где программа работает / где молчит", semibold(13.5), TEXT);
        // two columns
        let cy = info.top() + 58.0;
        p.circle_filled(pos2(info.left() + 26.0, cy - 3.0), 3.5, Color32::from_rgb(82, 214, 130));
        label(p, pos2(info.left() + 38.0, cy - 4.0), Align2::LEFT_CENTER, "Работает", medium(11.5), Color32::from_rgb(145, 232, 172));
        p.circle_filled(pos2(info.left() + 26.0, cy + 66.0), 3.5, Color32::from_rgb(240, 120, 120));
        label(p, pos2(info.left() + 38.0, cy + 65.0), Align2::LEFT_CENTER, "Молчит", medium(11.5), Color32::from_rgb(255, 170, 170));
        wrapped(p, Rect::from_min_size(pos2(info.left() + 38.0, cy + 10.0), vec2(col_w - 56.0, 48.0)),
                "Telegram, Discord, Chrome, Edge, Word, Excel, VS Code и другие обычные поля ввода.", regular(10.5), MUTED);
        wrapped(p, Rect::from_min_size(pos2(info.left() + 38.0, cy + 78.0), vec2(col_w - 56.0, 48.0)),
                "Поля паролей и защищённый ввод: Kaspersky Password Manager, Keeper, игры и системные окна.", regular(10.5), MUTED);
        // vertical divider
        let vx = info.left() + col_w + 8.0;
        p.line_segment([pos2(vx, info.top() + 48.0), pos2(vx, info.bottom() - 24.0)], Stroke::new(1.0, Color32::from_white_alpha(10)));
        // right explanation
        let rx = vx + 22.0;
        label(p, pos2(rx, info.top() + 58.0), Align2::LEFT_CENTER, "Что это значит", medium(11.5), TEXT);
        wrapped(p, Rect::from_min_size(pos2(rx, info.top() + 74.0), vec2(info.right() - rx - 20.0, 110.0)),
                "В обычных программах текст исправляется и получает подсказки. В защищённых полях Axel Keys не вмешивается в ввод и не сохраняет данные. Всё работает локально, без сети.", regular(10.5), MUTED);
    }
}

fn draw_learning(ui: &mut Ui, app: &mut App) {
    header(ui, "Обучение", "Программа привыкает к тому, как пишете именно вы");
    let full_w = W;

    // card 1
    let c1 = Rect::from_min_size(pos2(X0, 88.0), vec2(full_w, 86.0));
    {
        let p = ui.painter();
        card(p, c1, 16.0, CARD, BORDER);
        label(p, pos2(c1.left() + 20.0, c1.top() + 22.0), Align2::LEFT_CENTER, "Запоминать мои слова", semibold(13.5), TEXT);
        wrapped(p, Rect::from_min_size(pos2(c1.left() + 20.0, c1.top() + 38.0), vec2(full_w - 104.0, 38.0)),
                "Счётчики слов и сочетаний. Новое слово становится вашим после трёх раз, а после отмены исправления сразу.", regular(10.5), MUTED);
    }
    let sw1 = Rect::from_min_size(pos2(X1 - 58.0, c1.top() + 19.0), vec2(40.0, 22.0));
    switch(ui, sw1, &mut app.remember);

    // card 2
    let c2 = Rect::from_min_size(pos2(X0, 184.0), vec2(full_w, 86.0));
    {
        let p = ui.painter();
        card(p, c2, 16.0, CARD, BORDER);
        label(p, pos2(c2.left() + 20.0, c2.top() + 22.0), Align2::LEFT_CENTER, "Дообучать нейросеть", semibold(13.5), TEXT);
        wrapped(p, Rect::from_min_size(pos2(c2.left() + 20.0, c2.top() + 38.0), vec2(full_w - 104.0, 38.0)),
                "Когда компьютер простаивает, на свежих фразах. До обучения они лежат зашифрованными, после него удаляются.", regular(10.5), MUTED);
    }
    let sw2 = Rect::from_min_size(pos2(X1 - 58.0, c2.top() + 19.0), vec2(40.0, 22.0));
    switch(ui, sw2, &mut app.pretrain);

    // card 3
    let c3 = Rect::from_min_size(pos2(X0, 280.0), vec2(full_w, 80.0));
    {
        let p = ui.painter();
        card(p, c3, 16.0, CARD, BORDER);
        label(p, pos2(c3.left() + 20.0, c3.top() + 23.0), Align2::LEFT_CENTER, &format!("{} фраз ждут обучения", app.waiting), medium(13.5), TEXT);
        label(p, pos2(c3.left() + 20.0, c3.top() + 45.0), Align2::LEFT_CENTER,
              "Начинается само, когда фраз станет 50 и компьютер будет без дела 3 минуты.", regular(10.5), MUTED);
        let b = Rect::from_min_size(pos2(c3.right() - 104.0, c3.top() + 25.0), vec2(84.0, 30.0));
        if button(ui, b, if app.waiting == 0 { "Обучить" } else { "Обучение" }, BtnKind::Neutral) {
            app.waiting = if app.waiting == 0 { 50 } else { 0 };
        }
    }

    // card 4
    let c4 = Rect::from_min_size(pos2(X0, 370.0), vec2(full_w, 106.0));
    {
        let p = ui.painter();
        card(p, c4, 16.0, CARD, BORDER);
        label(p, pos2(c4.left() + 20.0, c4.top() + 23.0), Align2::LEFT_CENTER, &format!("Ваши слова: {}", app.words.len()), semibold(13.5), TEXT);
        label(p, pos2(c4.left() + 20.0, c4.top() + 44.0), Align2::LEFT_CENTER,
              "Их программа не исправляет. Нажмите на слово, чтобы забыть его", regular(10.5), MUTED);
    }
    let mut remove: Option<usize> = None;
    {
        let mut tx = X0 + 20.0;
        for (i, w) in app.words.iter().enumerate() {
            let ww = (w.chars().count() as f32 * 6.4 + 24.0).max(52.0);
            let rect = Rect::from_min_size(pos2(tx, c4.top() + 64.0), vec2(ww, 26.0));
            let resp = interact_at(ui, rect).on_hover_cursor(CursorIcon::PointingHand);
            if resp.clicked() { remove = Some(i); }
            let p = ui.painter();
            if is_glass() {
                p.rect_filled(rect, cr(13.0), with_a(Color32::WHITE, 0.10));
                p.rect_stroke(rect, cr(13.0), Stroke::new(1.0, Color32::from_white_alpha(58)), StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(pos2(rect.left() + 12.0, rect.top() + 1.0), vec2(rect.width() - 24.0, 1.0)), cr(1.0), Color32::from_white_alpha(100));
            } else {
                p.rect_filled(rect, cr(13.0), Color32::from_rgb(36, 36, 45));
                p.rect_stroke(rect, cr(13.0), Stroke::new(1.0, Color32::from_white_alpha(22)), StrokeKind::Inside);
            }
            label(p, rect.center(), Align2::CENTER_CENTER, w, medium(10.5), Color32::from_rgb(232, 236, 245));
            tx += ww + 8.0;
        }
    }
    if let Some(i) = remove { app.words.remove(i); }

    // card 5
    let c5 = Rect::from_min_size(pos2(X0, 484.0), vec2(full_w, 88.0));
    {
        let p = ui.painter();
        card(p, c5, 16.0, CARD, BORDER);
        label(p, pos2(c5.left() + 20.0, c5.top() + 23.0), Align2::LEFT_CENTER, "Забыть всё", semibold(13.5), TEXT);
        wrapped(p, Rect::from_min_size(pos2(c5.left() + 20.0, c5.top() + 39.0), vec2(full_w - 126.0, 38.0)),
                "Сейчас программа помнит слов 5. Удалятся счётчики, ваши слова, фразы и…", regular(10.5), MUTED);
        let b = Rect::from_min_size(pos2(c5.right() - 106.0, c5.top() + 29.0), vec2(86.0, 30.0));
        if button(ui, b, "Забыть", BtnKind::Danger) { app.words.clear(); app.waiting = 0; }
    }
}

fn sys_row(ui: &mut Ui, rect: Rect, title: &str, sub: &str, first: bool) {
    let p = ui.painter();
    if !first {
        p.line_segment([pos2(rect.left() + 20.0, rect.top()), pos2(rect.right() - 20.0, rect.top())], Stroke::new(1.0, Color32::from_white_alpha(10)));
    }
    label(p, pos2(rect.left() + 20.0, rect.top() + 21.0), Align2::LEFT_CENTER, title, medium(13.0), TEXT);
    label(p, pos2(rect.left() + 20.0, rect.top() + 40.0), Align2::LEFT_CENTER, sub, regular(10.5), MUTED);
}

fn draw_system(ui: &mut Ui, app: &mut App) {
    header(ui, "Система", "Запуск, язык и версия приложения");
    let cardr = Rect::from_min_size(pos2(X0, 90.0), vec2(W, 236.0));
    {
        let p = ui.painter();
        card(p, cardr, 16.0, CARD, BORDER);
    }
    let rows = [
        ("Запускать с Windows", "Открывать Axel Keys вместе с системой"),
        ("Иконка в трее", "Быстрый доступ из области уведомлений"),
        ("Язык: Русский", "Язык интерфейса"),
        ("Пауза", "Временно приостанавливать исправления"),
    ];
    for i in 0..4 {
        let row = Rect::from_min_size(pos2(X0, 90.0 + i as f32 * 58.0), vec2(W, 58.0));
        sys_row(ui, row, rows[i].0, rows[i].1, i == 0);
        match i {
            0 => switch(ui, Rect::from_min_size(pos2(row.right() - 58.0, row.top() + 18.0), vec2(40.0, 22.0)), &mut app.start_win),
            1 => switch(ui, Rect::from_min_size(pos2(row.right() - 58.0, row.top() + 18.0), vec2(40.0, 22.0)), &mut app.tray),
            2 => {
                let b = Rect::from_min_size(pos2(row.right() - 126.0, row.top() + 13.0), vec2(108.0, 32.0));
                if button(ui, b, if app.lang == 0 { "Русский" } else { "English" }, BtnKind::Neutral) {
                    app.lang = 1 - app.lang;
                }
                let p = ui.painter();
                let c = pos2(b.right() - 16.0, b.center().y + 1.0);
                p.add(Shape::line(vec![pos2(c.x - 3.5, c.y - 2.0), c, pos2(c.x + 3.5, c.y - 2.0)], Stroke::new(1.4, MUTED)));
            }
            _ => switch(ui, Rect::from_min_size(pos2(row.right() - 58.0, row.top() + 18.0), vec2(40.0, 22.0)), &mut app.paused),
        }
    }
    let ver = Rect::from_min_size(pos2(X0, 342.0), vec2(W, 112.0));
    {
        let p = ui.painter();
        card(p, ver, 16.0, CARD, BORDER);
        let logo = Rect::from_min_size(pos2(ver.left() + 20.0, ver.top() + 25.0), vec2(48.0, 48.0));
        p.rect_filled(logo, cr(13.0), Color32::WHITE);
        label(p, logo.center(), Align2::CENTER_CENTER, "A", bold(27.0), Color32::from_rgb(12, 12, 15));
        label(p, pos2(logo.right() + 16.0, ver.top() + 42.0), Align2::LEFT_CENTER, "Axel Keys", semibold(15.5), TEXT);
        label(p, pos2(logo.right() + 16.0, ver.top() + 63.0), Align2::LEFT_CENTER, &format!("Версия {}", env!("CARGO_PKG_VERSION")), regular(11.0), MUTED);
        let b = Rect::from_min_size(pos2(ver.right() - 112.0, ver.top() + 39.0), vec2(92.0, 34.0));
        if button(ui, b, "Выход", BtnKind::Danger) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    // Обновления
    let ust = app.upd.snapshot();
    let uc = Rect::from_min_size(pos2(X0, 468.0), vec2(W, 172.0));
    {
        let p = ui.painter();
        card(p, uc, 16.0, CARD, BORDER);
        label(p, pos2(uc.left() + 20.0, uc.top() + 24.0), Align2::LEFT_CENTER, "Обновления", semibold(13.5), TEXT);
        if let Some(ts) = ust.last_check {
            let when = relative_time(ts);
            label(p, pos2(uc.left() + 20.0, uc.top() + 44.0), Align2::LEFT_CENTER,
                  &format!("Последняя проверка: {when}"), regular(10.0), DIM);
        }
    }
    let busy = matches!(ust.status, update::Status::Checking | update::Status::Downloading(_));
    let chk = Rect::from_min_size(pos2(uc.right() - 140.0, uc.top() + 10.0), vec2(120.0, 30.0));
    if button(ui, chk, if busy { "Проверяю…" } else { "Проверить" }, BtnKind::Neutral) && !busy {
        app.upd.check_now(ui.ctx());
    }
    let (status_text, status_col) = match &ust.status {
        update::Status::Idle => ("Проверка ещё не выполнялась".to_string(), MUTED),
        update::Status::Checking => ("Проверяю обновления…".to_string(), MUTED),
        update::Status::UpToDate => (format!("У вас последняя версия — {}", update::CURRENT_VERSION), MUTED),
        update::Status::Available(i) => (format!("Доступна версия {}", i.version), ACCENT_BLUE),
        update::Status::Downloading(p) => (format!("Загрузка обновления… {}%", (p * 100.0).round() as i32), ACCENT_BLUE),
        update::Status::Ready { version, .. } => (format!("Версия {version} готова к установке"), ACCENT_BLUE),
        update::Status::Failed(e) => {
            let mut t: String = e.chars().take(76).collect();
            if e.chars().count() > 76 { t.push('…'); }
            (format!("Ошибка: {t}"), Color32::from_rgb(255, 152, 156))
        }
    };
    {
        let p = ui.painter();
        label(p, pos2(uc.left() + 20.0, uc.top() + 66.0), Align2::LEFT_CENTER, &status_text, medium(11.5), status_col);
        if let update::Status::Downloading(pr) = &ust.status {
            let bar = Rect::from_min_size(pos2(uc.left() + 20.0, uc.top() + 80.0), vec2(W - 40.0, 4.0));
            p.rect_filled(bar, cr(2.0), Color32::from_white_alpha(18));
            let mut fill = bar;
            fill.set_width((bar.width() * pr.clamp(0.0, 1.0)).max(4.0));
            p.rect_filled(fill, cr(2.0), ACCENT_BLUE);
        }
        let notes = match &ust.status {
            update::Status::Available(i) => i.notes.clone(),
            update::Status::Ready { version, .. } => {
                if version.is_empty() { String::new() } else { ust.notes.clone() }
            }
            _ => String::new(),
        };
        if !notes.trim().is_empty() && !busy {
            let clean: String = notes.lines().filter(|l| !l.trim().is_empty()).take(2).collect::<Vec<_>>().join(" · ");
            let mut t: String = clean.chars().take(120).collect();
            if clean.chars().count() > 120 { t.push('…'); }
            label(p, pos2(uc.left() + 20.0, uc.top() + 80.0), Align2::LEFT_CENTER, &t, regular(10.0), MUTED);
        }
    }
    if let update::Status::Ready { .. } = &ust.status {
        let go = Rect::from_min_size(pos2(uc.left() + 20.0, uc.top() + 104.0), vec2(196.0, 32.0));
        if button(ui, go, "Перезапустить и обновить", BtnKind::Neutral) {
            let s = app.upd.snapshot();
            if let update::Status::Ready { path, .. } = s.status {
                let _ = update::spawn_apply_helper(&path);
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
    {
        let auto_r = Rect::from_min_size(pos2(uc.right() - 58.0, uc.top() + 109.0), vec2(40.0, 22.0));
        let mut auto_on = ust.auto_update;
        let before = auto_on;
        switch(ui, auto_r, &mut auto_on);
        if auto_on != before {
            app.upd.set_auto_update(auto_on);
        }
        let p = ui.painter();
        label(p, pos2(auto_r.left() - 10.0, auto_r.center().y), Align2::RIGHT_CENTER,
              "Устанавливать автоматически", medium(11.5), MUTED);
    }
    let bottom_y = 650.0;
    {
        let p = ui.painter();
        label(p, pos2(X0 + 4.0, bottom_y), Align2::LEFT_CENTER,
              "Все данные хранятся только на этом компьютере.", regular(10.0), DIM);
        label(p, pos2(X1 - 4.0, bottom_y), Align2::RIGHT_CENTER,
              &format!("Сборка {} · Windows / Linux", env!("CARGO_PKG_VERSION")), regular(10.0), DIM);
    }
}

fn relative_time(ts: i64) -> String {
    let now = update::now_ts();
    let d = (now - ts).max(0);
    if d < 60 { "только что".to_string() }
    else if d < 3600 { format!("{} мин назад", d / 60) }
    else if d < 86400 { format!("{} ч назад", d / 3600) }
    else { format!("{} дн назад", d / 86400) }
}
