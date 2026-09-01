use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};

use super::theme::Theme;

pub fn pt_to_px(pt: f32) -> f32 {
    pt * 96.0 / 72.0
}

pub fn apply_fonts(ctx: &egui::Context, theme: &Theme) {
    let mut defs = FontDefinitions::default();
    for (name, font, family) in [
        ("system-ui", &theme.ui_font, FontFamily::Proportional),
        ("system-mono", &theme.mono_font, FontFamily::Monospace),
    ] {
        let Some(bytes) = font.file.as_ref().and_then(|f| std::fs::read(f).ok()) else { continue };
        defs.font_data.insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        defs.families.entry(family).or_default().insert(0, name.into());
    }
    ctx.set_fonts(defs);
}

pub fn apply_visuals(ctx: &egui::Context, theme: &Theme) {
    let p = theme.palette();
    let mut v = if theme.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.window_bg;
    v.window_fill = p.card_bg;
    v.extreme_bg_color = p.view_bg;
    v.faint_bg_color = p.card_bg;
    v.hyperlink_color = p.accent;
    v.override_text_color = Some(p.fg);
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(12);
    v.selection.bg_fill = p.selection;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_shadow.color = Color32::from_black_alpha(if theme.dark { 120 } else { 40 });
    v.popup_shadow = v.window_shadow;

    let hover = p.border;
    for (w, fill) in [
        (&mut v.widgets.noninteractive, Color32::TRANSPARENT),
        (&mut v.widgets.inactive, Color32::TRANSPARENT),
        (&mut v.widgets.hovered, hover),
        (&mut v.widgets.active, p.dim_fg.gamma_multiply(0.35)),
        (&mut v.widgets.open, hover),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = CornerRadius::same(6);
        w.fg_stroke = Stroke::new(1.0, p.fg);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    ctx.set_visuals(v);

    let ui_px = pt_to_px(theme.ui_font.size_pt);
    ctx.global_style_mut(|s| {
        use egui::{FontId, TextStyle};
        s.text_styles.insert(TextStyle::Body, FontId::proportional(ui_px));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(ui_px));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(ui_px * 0.85));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(ui_px * 1.4));
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.menu_margin = egui::Margin::same(6);
    });
    let sys = if theme.dark { egui::SystemTheme::Dark } else { egui::SystemTheme::Light };
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(sys));
}

