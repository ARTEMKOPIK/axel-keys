#![windows_subsystem = "windows"]
use eframe::egui::{self, *};
use eframe::egui::emath::TSTransform;
use std::sync::Arc;

mod ui_kit;
mod sections;
mod update;
mod motion;
use ui_kit::*;
use sections::draw_section;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section { Main, Correction, Hints, Apps, Learning, Appearance, System }

pub struct App {
    pub section: Section,
    pub troll: bool,
    pub field_active: bool,
    pub corr: [bool; 5],
    pub hint_on: [bool; 3],
    pub courage: f32,
    pub apps: Vec<(&'static str, bool)>,
    pub remember: bool,
    pub pretrain: bool,
    pub waiting: u32,
    pub words: Vec<&'static str>,
    pub theme_btn: usize,
    pub anim: usize,
    pub color_idx: usize,
    pub hue: f32,
    pub sat: f32,
    pub intensity: f32,
    pub start_win: bool,
    pub tray: bool,
    pub lang: usize,
    pub paused: bool,
    pub glass: bool,
    pub upd: update::Updater,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, section: Section, glass: bool) -> Self {
        install_fonts(&cc.egui_ctx);
        Self {
            section, troll: false, field_active: false,
            corr: [true, true, true, true, true],
            hint_on: [true, true, true], courage: 0.62,
            apps: vec![
                ("Telegram", true), ("Discord", true), ("Chrome", true), ("Edge", true),
                ("Word", true), ("Excel", true), ("VS Code", true),
                ("Kaspersky Password Manager", true), ("Keeper", true),
            ],
            remember: true, pretrain: true, waiting: 0,
            words: vec!["рофлянка", "тиммейтик", "читбук"],
            theme_btn: 0, anim: 0, color_idx: 0, hue: 0.60, sat: 0.80, intensity: 0.72,
            start_win: true, tray: true, lang: 0, paused: false, glass,
            upd: update::Updater::new(),
        }
    }
    pub fn accent(&self) -> Color32 {
        if self.color_idx == 7 { Color32::WHITE } else { hsv(self.hue, self.sat, 1.0) }
    }
}

fn install_fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    f.font_data.insert("regular".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf"))));
    f.font_data.insert("medium".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-Medium.ttf"))));
    f.font_data.insert("semibold".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))));
    f.font_data.insert("bold".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-Bold.ttf"))));
    f.families.entry(FontFamily::Proportional).or_default().insert(0, "regular".into());
    for name in ["medium", "semibold", "bold"] {
        f.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
    ctx.set_fonts(f);
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(Visuals::dark());
        set_glass(self.glass);
        self.upd.start(ctx);
        // Живые микродвижения: просим следующий кадр, пока окно открыто.
        ctx.request_repaint_after(std::time::Duration::from_millis(motion::FRAME_MS));
        ctx.set_transform_layer(LayerId::background(), TSTransform::from_translation(vec2(0.0, TITLE_H)));
        let side_fill = if self.glass { Color32::TRANSPARENT } else { SIDE_BG };
        let main_fill = if self.glass { Color32::TRANSPARENT } else { BG };
        SidePanel::left("sidebar").exact_width(230.0).resizable(false)
            .frame(Frame::NONE.fill(side_fill))
            .show(ctx, |ui| {
                if self.glass { draw_glass_background(ui); }
                draw_sidebar(ui, self);
            });
        CentralPanel::default().frame(Frame::NONE.fill(main_fill)).show(ctx, |ui| {
            let r = ui.max_rect();
            if self.glass { draw_glass_background(ui); }
            draw_section(ui, self, r);
        });
        draw_titlebar(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let s = self.upd.snapshot();
        if s.auto_update {
            if let update::Status::Ready { path, .. } = s.status {
                let _ = update::spawn_apply_helper(&path);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    if all.iter().any(|a| a == "--check-update") {
        update::cli_check();
        std::process::exit(0);
    }
    if let Some(i) = all.iter().position(|a| a == "--apply-update") {
        let pid: u32 = all.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(0);
        let path = all.get(i + 2).cloned().unwrap_or_default();
        std::process::exit(update::run_apply_helper(pid, std::path::Path::new(&path)));
    }
    update::cleanup_old_exe();
    let mut section = Section::Main;
    let mut glass = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--glass" { glass = true; }
        if a == "--section" {
            section = match args.next().as_deref() {
                Some("correction") => Section::Correction,
                Some("hints") => Section::Hints,
                Some("apps") => Section::Apps,
                Some("learning") => Section::Learning,
                Some("appearance") => Section::Appearance,
                Some("system") => Section::System,
                _ => Section::Main,
            };
        }
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1000.0, 660.0 + TITLE_H])
            .with_min_inner_size([1000.0, 660.0 + TITLE_H])
            .with_max_inner_size([1000.0, 660.0 + TITLE_H])
            .with_decorations(false)
            .with_resizable(false)
            .with_title("Axel Keys"),
        ..Default::default()
    };
    eframe::run_native("Axel Keys", options, Box::new(move |cc| {
        cc.egui_ctx.set_pixels_per_point(1.0);
        Ok(Box::new(App::new(cc, section, glass)))
    }))
}
