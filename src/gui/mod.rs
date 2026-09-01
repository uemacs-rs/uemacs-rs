mod chrome;
mod help;
mod input;
mod style;
mod theme;
mod view;

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

use eframe::egui::{self, FontId};

use crate::bindings::Command;
use crate::editor::Editor;
use chrome::Action;
use theme::Theme;

enum Picked {
    Open(PathBuf),
    SaveAs(PathBuf),
}

struct App {
    ed: Editor,
    theme: Theme,
    themes: Receiver<Theme>,
    view: view::ViewState,
    title: String,
    picked_tx: Sender<Picked>,
    picked_rx: Receiver<Picked>,
    show_shortcuts: bool,
    show_about: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext, ed: Editor) -> App {
        let ctx = cc.egui_ctx.clone();
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let theme = Theme::detect();
        style::apply_fonts(&ctx, &theme);
        style::apply_visuals(&ctx, &theme);
        let (tx, themes) = channel();
        let wake = ctx.clone();
        Theme::watch(tx, move || wake.request_repaint());
        let (picked_tx, picked_rx) = channel();
        App {
            ed, theme, themes, view: Default::default(), title: String::new(),
            picked_tx, picked_rx, show_shortcuts: false, show_about: false,
        }
    }

    fn title(&self) -> String {
        let b = self.ed.buf();
        let dot = if b.changed { "• " } else { "" };
        format!("{dot}{} — uEmacs/rs", b.name)
    }

    fn mono(&self) -> FontId {
        FontId::monospace(style::pt_to_px(self.theme.mono_font.size_pt))
    }

    fn update_theme(&mut self, ctx: &egui::Context) {
        let Some(new) = self.themes.try_iter().last() else { return };
        if new.ui_font != self.theme.ui_font || new.mono_font != self.theme.mono_font {
            style::apply_fonts(ctx, &new);
        }
        style::apply_visuals(ctx, &new);
        self.theme = new;
    }

    fn keyboard(&mut self, ctx: &egui::Context) {
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.show_shortcuts = !self.show_shortcuts;
        }
        for k in input::frame_keys(ctx) {
            self.ed.handle_key(k);
        }
    }

    fn act(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::Keys(k) => self.ed.keys(k),
            Action::Buffer(i) => self.ed.cur = i,
            Action::Shortcuts => self.show_shortcuts = true,
            Action::About => self.show_about = true,
            Action::Open | Action::SaveAs => {
                let open = matches!(action, Action::Open);
                let (tx, wake) = (self.picked_tx.clone(), ctx.clone());
                let dir = self.ed.buf().filename.as_ref().and_then(|f| f.parent().map(PathBuf::from));
                std::thread::spawn(move || {
                    let mut d = rfd::FileDialog::new();
                    if let Some(dir) = dir {
                        d = d.set_directory(dir);
                    }
                    let picked = if open { d.pick_file().map(Picked::Open) } else { d.save_file().map(Picked::SaveAs) };
                    if let Some(p) = picked {
                        let _ = tx.send(p);
                        wake.request_repaint();
                    }
                });
            }
        }
    }

    fn file_dialogs(&mut self) {
        for p in self.picked_rx.try_iter().collect::<Vec<_>>() {
            match p {
                Picked::Open(path) => self.ed.find_file(&path.to_string_lossy()),
                Picked::SaveAs(path) => {
                    self.ed.keys("C-x C-w");
                    self.ed.type_text(&path.to_string_lossy());
                    self.ed.keys("RET");
                }
            }
        }
    }

    fn window_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.ed.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ed.execute(Command::ExitEmacs, false, 1);
        }
        if self.ed.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let title = self.title();
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.update_theme(&ctx);
        self.file_dialogs();
        self.keyboard(&ctx);

        let pal = self.theme.palette();
        let mono = self.mono();
        let mut actions = Vec::new();
        chrome::top_bar(ui, &self.ed, &pal, &mut actions);
        chrome::status_bar(ui, &self.ed, &pal);
        chrome::prompt_bar(ui, &self.ed, &pal, &mono, &mut actions);
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            view::show(ui, &mut self.ed, &pal, &mono, &mut self.view);
        });
        help::shortcuts(&ctx, &self.ed, &pal, &mono, &mut self.show_shortcuts);
        help::about(&ctx, &pal, &mut self.show_about);

        for a in actions {
            self.act(a, &ctx);
        }
        self.window_close(&ctx);
    }
}

pub fn run(ed: Editor) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("uEmacs/rs")
            .with_app_id("io.github.uemacs_rs")
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([420.0, 260.0]),
        clipboard_shortcuts: false,
        ..Default::default()
    };
    eframe::run_native("uEmacs/rs", options, Box::new(|cc| Ok(Box::new(App::new(cc, ed)))))
}
