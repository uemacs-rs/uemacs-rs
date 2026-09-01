use eframe::egui::{self, Align2, CursorIcon, FontId, Pos2, Rect, Sense, Ui, Vec2};

use super::theme::Palette;
use crate::buffer::Pos;
use crate::editor::Editor;

const LINE_SPACING: f32 = 1.3;
const MARGIN: f32 = 8.0;

#[derive(Default)]
pub struct ViewState {
    hscroll: usize,
    wheel: f32,
}

struct Geometry {
    origin: Pos2,
    cw: f32,
    ch: f32,
    rows: usize,
}

impl Geometry {
    fn cell(&self, row: usize, col: usize) -> Pos2 {
        self.origin + Vec2::new(col as f32 * self.cw, row as f32 * self.ch)
    }
}

pub fn show(ui: &mut Ui, ed: &mut Editor, pal: &Palette, font: &FontId, st: &mut ViewState) {
    let rect = ui.available_rect_before_wrap();
    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
    let (cw, glyph_h) = ui.fonts_mut(|f| (f.glyph_width(font, 'M'), f.row_height(font)));
    let ch = (glyph_h * LINE_SPACING).round();

    let digits = ed.buf().nlines().max(1).to_string().len().max(3);
    let gutter = (digits as f32 + 2.0) * cw;
    let origin = rect.min + Vec2::new(gutter + MARGIN, MARGIN);
    let rows = (((rect.height() - 2.0 * MARGIN) / ch).floor() as usize).max(1);
    let cols = (((rect.right() - origin.x - MARGIN) / cw).floor() as usize).max(4);
    let g = Geometry { origin, cw, ch, rows };
    ed.rows = rows + 2;
    ed.cols = cols;

    mouse(ui, &resp, ed, &g, st);
    let top = ed.reframe();
    let dot = ed.dot();
    let ccol = ed.screen_col(dot);
    if ccol < st.hscroll {
        st.hscroll = ccol.saturating_sub(cols / 4);
    } else if ccol >= st.hscroll + cols {
        st.hscroll = ccol + cols / 4 + 1 - cols;
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, pal.view_bg);
    let region = ed.buf().mark.map(|m| {
        let m = ed.buf().clamp(m);
        (m.min(dot), m.max(dot))
    });
    let text_y = (ch - glyph_h) / 2.0;
    let nlines = ed.buf().nlines();
    for r in 0..rows {
        let line = top + r;
        if line > nlines {
            break;
        }
        let y = g.cell(r, 0).y;
        if line == dot.line {
            let band = Rect::from_min_size(Pos2::new(rect.min.x, y), Vec2::new(rect.width(), ch));
            painter.rect_filled(band, 0.0, pal.current_line);
        }
        if line < nlines {
            let color = if line == dot.line { pal.fg } else { pal.dim_fg };
            let at = Pos2::new(origin.x - MARGIN - cw, y + text_y);
            painter.text(at, Align2::RIGHT_TOP, (line + 1).to_string(), font.clone(), color);
        }
        if let Some((s, e)) = region.filter(|(s, e)| s != e && (s.line..=e.line).contains(&line)) {
            let width = ed.display_line(line).chars().count();
            let from = if line == s.line { ed.screen_col(s) } else { 0 };
            let to = if line == e.line { ed.screen_col(e) } else { width + 1 };
            let (from, to) = (from.max(st.hscroll) - st.hscroll, to.max(st.hscroll) - st.hscroll);
            if to > from {
                let sel = Rect::from_min_max(g.cell(r, from), g.cell(r, to) + Vec2::new(0.0, ch));
                painter.rect_filled(sel, 3.0, pal.selection);
            }
        }
        let text: String = ed.display_line(line).chars().skip(st.hscroll).take(cols + 1).collect();
        painter.text(Pos2::new(origin.x, y + text_y), Align2::LEFT_TOP, text, font.clone(), pal.fg);
    }

    if let Some(r) = dot.line.checked_sub(top).filter(|r| *r < rows) {
        let at = g.cell(r, ccol - st.hscroll);
        let beam = Rect::from_min_size(at + Vec2::new(-1.0, 2.0), Vec2::new(2.0, ch - 4.0));
        let color = if ed.prompt.is_some() { pal.dim_fg } else { pal.accent };
        painter.rect_filled(beam, 1.0, color);
    }

    if nlines > rows {
        let track = rect.height() - 8.0;
        let h = (track * rows as f32 / nlines as f32).max(24.0);
        let y = rect.min.y + 4.0 + (track - h) * top as f32 / (nlines - 1).max(1) as f32;
        let thumb = Rect::from_min_size(Pos2::new(rect.right() - 7.0, y), Vec2::new(4.0, h));
        painter.rect_filled(thumb, 2.0, pal.dim_fg.gamma_multiply(0.6));
    }
}

fn mouse(ui: &Ui, resp: &egui::Response, ed: &mut Editor, g: &Geometry, st: &mut ViewState) {
    if resp.hovered() {
        st.wheel += ui.input(|i| i.smooth_scroll_delta.y) / g.ch;
        let lines = st.wheel.trunc();
        if lines != 0.0 {
            st.wheel -= lines;
            ed.scroll(-lines as i64);
        }
    }
    let Some(p) = resp.interact_pointer_pos() else { return };
    let row = ((p.y - g.origin.y) / g.ch).floor().clamp(0.0, g.rows as f32 - 1.0) as usize;
    let col = ((p.x - g.origin.x) / g.cw).round().max(0.0) as usize + st.hscroll;
    let pos: Pos = ed.pos_at(ed.buf().top + row, col);
    if resp.drag_started() {
        ed.buf_mut().mark = Some(pos);
    }
    if resp.clicked() || resp.dragged() || resp.drag_started() {
        ed.set_dot(pos);
    }
}
