use eframe::egui::{self, RichText};

use super::theme::Palette;
use crate::bindings::Command::{self, *};
use crate::editor::Editor;
use crate::keys;

const SECTIONS: &[(&str, &[Command])] = &[
    ("Moving", &[
        ForwardCharacter, BackwardCharacter, NextLine, PreviousLine, BeginningOfLine, EndOfLine,
        NextWord, PreviousWord, NextPage, PreviousPage, BeginningOfFile, EndOfFile, GotoLine,
        NextParagraph, PreviousParagraph, GotoMatchingFence,
    ]),
    ("Editing", &[
        DeleteNextCharacter, DeletePreviousCharacter, OpenLine, NewlineAndIndent, TransposeCharacters,
        QuoteCharacter, CaseWordUpper, CaseWordLower, CaseWordCapitalize, CaseRegionUpper, CaseRegionLower,
        DeleteBlankLines, TrimLine,
    ]),
    ("Mark, kill and yank", &[
        SetMark, ExchangePointAndMark, KillToEndOfLine, KillRegion, CopyRegion, Yank, DeleteNextWord, DeletePreviousWord,
    ]),
    ("Search", &[SearchForward, SearchReverse, ReplaceString, QueryReplaceString]),
    ("Files and buffers", &[
        FindFile, SaveFile, WriteFile, ReadFile, InsertFile, ChangeFileName, SelectBuffer, NextBuffer, DeleteBuffer,
        NameBuffer, UnmarkBuffer,
    ]),
    ("Other", &[
        UniversalArgument, AbortCommand, ExecuteNamedCommand, DescribeKey, BufferPosition, CountWords,
        SetFillColumn, ExitEmacs, QuickExit,
    ]),
];

pub fn shortcuts(ctx: &egui::Context, ed: &Editor, pal: &Palette, mono: &egui::FontId, open: &mut bool) {
    egui::Window::new("Keyboard Shortcuts")
        .open(open)
        .collapsible(false)
        .default_size([620.0, 520.0])
        .show(ctx, |ui| {
            ui.label(RichText::new("^ is Ctrl, M- is Meta (Esc, or Alt). The keys of uEmacs/PK, plus Home and End.").color(pal.dim_fg));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (title, cmds) in SECTIONS {
                    ui.add_space(8.0);
                    ui.label(RichText::new(*title).strong());
                    egui::Grid::new(*title).num_columns(2).spacing([24.0, 4.0]).striped(true).show(ui, |ui| {
                        for &cmd in *cmds {
                            let names: Vec<String> = ed.keymap.keys_for(cmd).into_iter().map(keys::label).collect();
                            ui.label(cmd.name());
                            ui.label(RichText::new(names.join("  ")).font(mono.clone()).color(pal.accent));
                            ui.end_row();
                        }
                    });
                }
            });
        });
}

pub fn about(ctx: &egui::Context, pal: &Palette, open: &mut bool) {
    egui::Window::new("About")
        .open(open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("uEmacs/rs");
                ui.label(RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(pal.dim_fg));
                ui.add_space(8.0);
                ui.label("A modern reimplementation of uEmacs/PK 4.0,\nwith the same keys.");
                ui.add_space(8.0);
                ui.label(RichText::new(
                    "MicroEMACS by Dave G. Conroy and Daniel M. Lawrence.\n\
                     uEmacs/PK by Petri H. Kutvonen, maintained by Linus Torvalds.",
                ).small().color(pal.dim_fg));
            });
        });
}
