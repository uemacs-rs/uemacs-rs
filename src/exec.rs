use crate::bindings::Command;
use crate::case::Case;
use crate::editor::Editor;
use crate::prompt::PromptKind;

impl Editor {
    pub fn execute(&mut self, cmd: Command, f: bool, n: i64) -> bool {
        use Command::*;
        match cmd {
            AbortCommand => {
                self.msg("(Aborted)");
                false
            }
            BackwardCharacter => self.back_char(n),
            ForwardCharacter => self.forw_char(n),
            BeginningOfLine => {
                self.goto_bol();
                true
            }
            EndOfLine => {
                self.goto_eol();
                true
            }
            NextLine => self.forw_line(n),
            PreviousLine => self.forw_line(-n),
            BeginningOfFile => {
                self.goto_bob();
                true
            }
            EndOfFile => {
                self.goto_eob();
                true
            }
            NextWord => self.next_word(n),
            PreviousWord => self.prev_word(n),
            NextPage => self.next_page(f, n),
            PreviousPage => self.prev_page(f, n),
            NextParagraph => self.next_paragraph(n),
            PreviousParagraph => self.prev_paragraph(n),
            GotoMatchingFence => self.goto_fence(),
            GotoLine if f => self.goto_line(n),
            GotoLine => self.prompt_for("Line to GOTO: ", PromptKind::GotoLine, f, n),

            SetMark => {
                let d = self.dot();
                self.buf_mut().mark = Some(d);
                self.msg("(Mark set)");
                true
            }
            ExchangePointAndMark => match self.buf().mark {
                Some(m) => {
                    let d = self.dot();
                    self.set_dot(m);
                    self.buf_mut().mark = Some(d);
                    true
                }
                None => {
                    self.msg("No mark in this window");
                    false
                }
            },

            Newline => self.newline(n),
            NewlineAndIndent => self.newline_and_indent(n),
            OpenLine => {
                self.insert_behind(&"\n".repeat(n.max(0) as usize));
                n >= 0
            }
            InsertSpace => {
                self.insert_behind(&" ".repeat(n.max(0) as usize));
                n >= 0
            }
            HandleTab => self.self_insert('\t', n),
            DeleteNextCharacter => self.delete_chars(f, n),
            DeletePreviousCharacter => self.delete_chars(f, -n),
            KillToEndOfLine => self.kill_line(f, n),
            KillRegion => self.kill_region(),
            CopyRegion => self.copy_region(),
            Yank => self.yank(n),
            DeleteNextWord => self.delete_next_word(n),
            DeletePreviousWord => self.delete_prev_word(n),
            TransposeCharacters => self.transpose(),
            CaseWordUpper => self.case_word(n, Case::Upper),
            CaseWordLower => self.case_word(n, Case::Lower),
            CaseWordCapitalize => self.case_word(n, Case::Capitalize),
            CaseRegionUpper => self.case_region(true),
            CaseRegionLower => self.case_region(false),
            DeleteBlankLines => self.delete_blank_lines(),
            TrimLine => self.trim_lines(f, n),
            UnmarkBuffer => {
                self.buf_mut().changed = false;
                true
            }

            SearchForward => self.run(|e| e.search_cmd(false, n)),
            SearchReverse => self.run(|e| e.search_cmd(true, n)),
            ReplaceString => self.replace_cmd(false, f, n),
            QueryReplaceString => self.replace_cmd(true, f, n),

            FindFile => self.prompt_for("Find file: ", PromptKind::FindFile, f, n),
            ReadFile => self.prompt_for("Read file: ", PromptKind::ReadFile, f, n),
            InsertFile => self.prompt_for("Insert file: ", PromptKind::InsertFile, f, n),
            WriteFile => self.prompt_for("Write file: ", PromptKind::WriteFile, f, n),
            ChangeFileName => self.prompt_for("Name: ", PromptKind::ChangeFileName, f, n),
            SaveFile => self.save_file(),
            SelectBuffer => self.prompt_for("Use buffer: ", PromptKind::SelectBuffer, f, n),
            DeleteBuffer => self.prompt_for("Kill buffer: ", PromptKind::KillBuffer, f, n),
            NameBuffer => self.prompt_for("Change buffer name to: ", PromptKind::NameBuffer, f, n),
            NextBuffer => self.run(|e| e.next_buffer(n)),
            ExitEmacs => self.run(|e| e.exit()),
            QuickExit => self.run(|e| e.quick_exit()),
            BufferPosition => self.run(|e| e.buffer_position()),
            CountWords => self.count_words(),
            SetFillColumn => {
                self.fill_column = n;
                self.msg(format!("(Fill column is {})", self.fill_column));
                true
            }

            DescribeKey => self.run(|e| e.describe_key()),
            ExecuteNamedCommand => self.prompt_for(": ", PromptKind::NamedCommand, f, n),
            ClearAndRedraw | RedrawDisplay | UpdateScreen | Nop => true,
            ClearMessageLine => self.run(|e| e.message.clear()),
            HuntForward => self.run(|e| e.hunt(false, n)),
            HuntBackward => self.run(|e| e.hunt(true, n)),
            MetaPrefix | CtlxPrefix | UniversalArgument | QuoteCharacter => true,

            other => {
                self.msg(format!("[{}: not implemented yet]", other.name()));
                false
            }
        }
    }

    fn run(&mut self, f: impl FnOnce(&mut Editor)) -> bool {
        f(self);
        true
    }

    fn prompt_for(&mut self, text: &str, kind: PromptKind, f: bool, n: i64) -> bool {
        self.ask(text, kind, f, n);
        true
    }

    fn delete_blank_lines(&mut self) -> bool {
        let b = self.buf();
        let blank = |i: usize| b.lines.get(i).is_some_and(|l| l.iter().all(|c| c.is_whitespace()));
        let mut start = self.dot().line;
        while start > 0 && blank(start - 1) {
            start -= 1;
        }
        let mut end = start;
        if !blank(start) {
            start += 1;
            end = start;
        }
        while blank(end) {
            end += 1;
        }
        if end == start {
            return true;
        }
        let (s, e) = (crate::buffer::Pos::new(start, 0), crate::buffer::Pos::new(end, 0));
        self.buf_mut().delete(s, e);
        self.set_dot(s);
        true
    }

    fn trim_lines(&mut self, f: bool, n: i64) -> bool {
        let mut n = if f { n } else { 1 };
        let inc = if n > 0 { 1 } else { -1 };
        while n != 0 {
            let d = self.dot();
            if let Some(l) = self.buf_mut().lines.get_mut(d.line) {
                let mut len = l.len();
                while len > d.col && matches!(l[len - 1], ' ' | '\t') {
                    len -= 1;
                }
                l.truncate(len);
            }
            self.buf_mut().changed = true;
            self.forw_line(inc);
            n -= inc;
        }
        self.this.vertical = false;
        true
    }
}
