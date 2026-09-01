use eframe::egui::{self, Align, Button, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui};

use super::theme::Palette;
use crate::editor::Editor;
use crate::prompt::PromptKind;

pub enum Action {
    Keys(&'static str),
    Buffer(usize),
    Open,
    SaveAs,
    Shortcuts,
    About,
}

pub fn top_bar(root: &mut Ui, ed: &Editor, pal: &Palette, out: &mut Vec<Action>) {
    let frame = Frame::new().fill(pal.headerbar_bg).inner_margin(Margin::symmetric(6, 5));
    egui::Panel::top("tabs").frame(frame).show(root, |ui| {
        ui.horizontal(|ui| {
            if ui.add(Button::new("Open").fill(pal.border)).on_hover_text("^X^F").clicked() {
                out.push(Action::Open);
            }
            ui.add_space(6.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let menu = hamburger(ui, pal);
                egui::Popup::menu(&menu).show(|ui| main_menu(ui, out));
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| tabs(ui, ed, pal, out));
                });
            });
        });
    });
    egui::Panel::top("tabs-border").exact_size(1.0).frame(Frame::new().fill(pal.border)).show(root, |_| {});
}

fn hamburger(ui: &mut Ui, pal: &Palette) -> egui::Response {
    let resp = ui.add(Button::new("").min_size(egui::vec2(34.0, 28.0)));
    let c = resp.rect.center();
    for dy in [-5.0, 0.0, 5.0] {
        let a = c + egui::vec2(-7.0, dy);
        ui.painter().line_segment([a, a + egui::vec2(14.0, 0.0)], Stroke::new(2.0, pal.fg));
    }
    resp.on_hover_text("Main Menu")
}

fn tabs(ui: &mut Ui, ed: &Editor, pal: &Palette, out: &mut Vec<Action>) {
    for (i, b) in ed.buffers.iter().enumerate() {
        let active = i == ed.cur;
        let text = RichText::new(if b.changed { format!("• {}", b.name) } else { b.name.clone() });
        let text = if active { text.strong() } else { text.color(pal.dim_fg) };
        let fill = if active { pal.border } else { Color32::TRANSPARENT };
        let tab = Button::new(text).fill(fill).corner_radius(CornerRadius::same(6)).min_size(egui::vec2(90.0, 0.0));
        let resp = ui.add(tab);
        let resp = match &b.filename {
            Some(f) => resp.on_hover_text(f.display().to_string()),
            None => resp,
        };
        if resp.clicked() {
            out.push(Action::Buffer(i));
        }
    }
}

fn main_menu(ui: &mut Ui, out: &mut Vec<Action>) {
    ui.set_min_width(240.0);
    let mut item = |ui: &mut Ui, label: &str, keys: &str, action: Action| {
        if ui.add(Button::new(label).shortcut_text(keys)).clicked() {
            out.push(action);
            ui.close();
        }
    };
    item(ui, "New Buffer…", "^X B", Action::Keys("C-x b"));
    item(ui, "Open…", "^X^F", Action::Open);
    item(ui, "Save", "^X^S", Action::Keys("C-x C-s"));
    item(ui, "Save As…", "^X^W", Action::SaveAs);
    ui.separator();
    item(ui, "Search…", "^S", Action::Keys("C-s"));
    item(ui, "Replace…", "M-R", Action::Keys("M-r"));
    item(ui, "Go to Line…", "M-G", Action::Keys("M-g"));
    ui.separator();
    item(ui, "Keyboard Shortcuts", "F1", Action::Shortcuts);
    item(ui, "About uEmacs/rs", "", Action::About);
    item(ui, "Quit", "^X^C", Action::Keys("C-x C-c"));
}

pub fn prompt_bar(root: &mut Ui, ed: &Editor, pal: &Palette, mono: &egui::FontId, out: &mut Vec<Action>) {
    let Some(p) = &ed.prompt else { return };
    let frame = Frame::new().fill(pal.window_bg).inner_margin(Margin::symmetric(10, 8));
    egui::Panel::bottom("prompt").frame(frame).show(root, |ui| {
        ui.horizontal(|ui| match &p.kind {
            PromptKind::YesNo(_) => {
                ui.label(RichText::new(p.text.trim_end()).strong());
                if ui.add(Button::new(RichText::new("Yes").color(pal.accent_fg)).fill(pal.accent)).clicked() {
                    out.push(Action::Keys("y"));
                }
                if ui.button("No").clicked() {
                    out.push(Action::Keys("n"));
                }
            }
            PromptKind::Query(_) => {
                ui.label(RichText::new(p.text.trim_end()).strong());
                for (label, keys) in [("Replace", "y"), ("Skip", "n"), ("Replace All", "!"), ("Replace & Stop", ".")] {
                    if ui.button(label).clicked() {
                        out.push(Action::Keys(keys));
                    }
                }
                if ui.button("Cancel").clicked() {
                    out.push(Action::Keys("C-g"));
                }
            }
            _ => entry(ui, p, pal, mono),
        });
    });
}

fn entry(ui: &mut Ui, p: &crate::prompt::Prompt, pal: &Palette, mono: &egui::FontId) {
    let meta = matches!(p.kind, PromptKind::Search { .. } | PromptKind::Replace { .. } | PromptKind::ReplaceWith { .. });
    let hint = if meta { "Esc to accept · ^G to cancel" } else { "Enter to accept · ^G to cancel" };
    let input = p.display()[p.text.len()..].to_string();
    let box_frame = Frame::new()
        .fill(pal.view_bg)
        .stroke(Stroke::new(2.0, pal.accent))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 5));
    box_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(p.text.trim_end()).color(pal.dim_fg));
            ui.label(RichText::new(input).font(mono.clone()));
            let (caret, _) = ui.allocate_exact_size(egui::vec2(2.0, mono.size * 1.2), egui::Sense::hover());
            ui.painter().rect_filled(caret, 1.0, pal.accent);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(hint).small().color(pal.dim_fg));
            });
        });
    });
}

pub fn status_bar(root: &mut Ui, ed: &Editor, pal: &Palette) {
    let b = ed.buf();
    let frame = Frame::new().fill(pal.headerbar_bg).inner_margin(Margin::symmetric(12, 4)).stroke(Stroke::new(1.0, pal.border));
    egui::Panel::bottom("status").frame(frame).show(root, |ui| {
        ui.horizontal(|ui| {
            let left = if !ed.message.is_empty() {
                RichText::new(&ed.message)
            } else {
                let path = b.filename.as_ref().map_or("No file".to_string(), |f| f.display().to_string());
                RichText::new(path).color(pal.dim_fg)
            };
            ui.label(left.small());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let d = b.dot;
                let small = |s: String| RichText::new(s).small().color(pal.dim_fg);
                ui.label(small(format!("{} lines", b.nlines())));
                ui.label(small("·".into()));
                ui.label(small(format!("Ln {}, Col {}", d.line + 1, ed.screen_col(d) + 1)));
                if b.changed {
                    ui.label(small("·".into()));
                    ui.label(RichText::new("Modified").small().color(pal.accent));
                }
            });
        });
    });
}
