use crate::keys::*;

pub use crate::command::Command;
use Command::*;

const fn c(ch: char) -> Key {
    ch as Key
}

pub const DEFAULT_BINDINGS: &[(Key, Command)] = &[
    (CONTROL | c('A'), BeginningOfLine),
    (CONTROL | c('B'), BackwardCharacter),
    (CONTROL | c('C'), InsertSpace),
    (CONTROL | c('D'), DeleteNextCharacter),
    (CONTROL | c('E'), EndOfLine),
    (CONTROL | c('F'), ForwardCharacter),
    (CONTROL | c('G'), AbortCommand),
    (CONTROL | c('H'), DeletePreviousCharacter),
    (CONTROL | c('I'), HandleTab),
    (CONTROL | c('J'), NewlineAndIndent),
    (CONTROL | c('K'), KillToEndOfLine),
    (CONTROL | c('L'), ClearAndRedraw),
    (CONTROL | c('M'), Newline),
    (CONTROL | c('N'), NextLine),
    (CONTROL | c('O'), OpenLine),
    (CONTROL | c('P'), PreviousLine),
    (CONTROL | c('Q'), QuoteCharacter),
    (CONTROL | c('R'), SearchReverse),
    (CONTROL | c('S'), SearchForward),
    (CONTROL | c('T'), TransposeCharacters),
    (CONTROL | c('U'), UniversalArgument),
    (CONTROL | c('V'), NextPage),
    (CONTROL | c('W'), KillRegion),
    (CONTROL | c('X'), CtlxPrefix),
    (CONTROL | c('Y'), Yank),
    (CONTROL | c('Z'), PreviousPage),
    (CONTROL | c(']'), MetaPrefix),
    (CTLX | CONTROL | c('B'), ListBuffers),
    (CTLX | CONTROL | c('C'), ExitEmacs),
    (CTLX | CONTROL | c('A'), DetabLine),
    (CTLX | CONTROL | c('D'), SaveFile),
    (CTLX | CONTROL | c('E'), EntabLine),
    (CTLX | CONTROL | c('F'), FindFile),
    (CTLX | CONTROL | c('I'), InsertFile),
    (CTLX | CONTROL | c('L'), CaseRegionLower),
    (CTLX | CONTROL | c('M'), DeleteMode),
    (CTLX | CONTROL | c('N'), MoveWindowDown),
    (CTLX | CONTROL | c('O'), DeleteBlankLines),
    (CTLX | CONTROL | c('P'), MoveWindowUp),
    (CTLX | CONTROL | c('R'), ReadFile),
    (CTLX | CONTROL | c('S'), SaveFile),
    (CTLX | CONTROL | c('T'), TrimLine),
    (CTLX | CONTROL | c('U'), CaseRegionUpper),
    (CTLX | CONTROL | c('V'), ViewFile),
    (CTLX | CONTROL | c('W'), WriteFile),
    (CTLX | CONTROL | c('X'), ExchangePointAndMark),
    (CTLX | CONTROL | c('Z'), ShrinkWindow),
    (CTLX | c('0'), DeleteWindow),
    (CTLX | c('1'), DeleteOtherWindows),
    (CTLX | c('2'), SplitCurrentWindow),
    (CTLX | c('?'), DescribeKey),
    (CTLX | c('!'), ShellCommand),
    (CTLX | c('#'), FilterBuffer),
    (CTLX | c('$'), ExecuteProgram),
    (CTLX | c('='), BufferPosition),
    (CTLX | c('@'), PipeCommand),
    (CTLX | c('('), BeginMacro),
    (CTLX | c(')'), EndMacro),
    (CTLX | c('A'), Set),
    (CTLX | c('B'), SelectBuffer),
    (CTLX | c('C'), InteractiveShell),
    (CTLX | c('D'), SuspendEmacs),
    (CTLX | c('E'), ExecuteMacro),
    (CTLX | c('F'), SetFillColumn),
    (CTLX | c('K'), DeleteBuffer),
    (CTLX | c('M'), AddMode),
    (CTLX | c('N'), ChangeFileName),
    (CTLX | c('O'), NextWindow),
    (CTLX | c('P'), PreviousWindow),
    (CTLX | c('Q'), QuoteCharacter),
    (CTLX | c('R'), ReverseIncrementalSearch),
    (CTLX | c('S'), IncrementalSearch),
    (CTLX | c('W'), ResizeWindow),
    (CTLX | c('X'), NextBuffer),
    (CTLX | c('Z'), GrowWindow),
    (CTLX | c('^'), GrowWindow),
    (META | CONTROL | c('C'), CountWords),
    (META | CONTROL | c('D'), ChangeScreenSize),
    (META | CONTROL | c('E'), ExecuteProcedure),
    (META | CONTROL | c('F'), GotoMatchingFence),
    (META | CONTROL | c('H'), DeletePreviousWord),
    (META | CONTROL | c('K'), UnbindKey),
    (META | CONTROL | c('L'), RedrawDisplay),
    (META | CONTROL | c('M'), DeleteGlobalMode),
    (META | CONTROL | c('N'), NameBuffer),
    (META | CONTROL | c('R'), QueryReplaceString),
    (META | CONTROL | c('S'), ChangeScreenSize),
    (META | CONTROL | c('T'), ChangeScreenWidth),
    (META | CONTROL | c('V'), ScrollNextDown),
    (META | CONTROL | c('W'), KillParagraph),
    (META | CONTROL | c('Z'), ScrollNextUp),
    (META | c(' '), SetMark),
    (META | c('!'), RedrawDisplay),
    (META | c('.'), SetMark),
    (META | c('>'), EndOfFile),
    (META | c('<'), BeginningOfFile),
    (META | c('?'), Help),
    (META | c('~'), UnmarkBuffer),
    (META | c('A'), Apropos),
    (META | c('B'), PreviousWord),
    (META | c('C'), CaseWordCapitalize),
    (META | c('D'), DeleteNextWord),
    (META | c('F'), NextWord),
    (META | c('G'), GotoLine),
    (META | c('J'), JustifyParagraph),
    (META | c('K'), BindToKey),
    (META | c('L'), CaseWordLower),
    (META | c('M'), AddGlobalMode),
    (META | c('N'), NextParagraph),
    (META | c('P'), PreviousParagraph),
    (META | c('Q'), FillParagraph),
    (META | c('R'), ReplaceString),
    (META | c('S'), SearchForward),
    (META | c('U'), CaseWordUpper),
    (META | c('V'), PreviousPage),
    (META | c('W'), CopyRegion),
    (META | c('X'), ExecuteNamedCommand),
    (META | c('Z'), QuickExit),
    (META | 0x7f, DeletePreviousWord),
    (SPEC | c('1'), IncrementalSearch),
    (SPEC | c('2'), Yank),
    (SPEC | c('3'), KillRegion),
    (SPEC | c('4'), SetMark),
    (SPEC | c('5'), PreviousPage),
    (SPEC | c('6'), NextPage),
    (SPEC | c('A'), PreviousLine),
    (SPEC | c('B'), NextLine),
    (SPEC | c('C'), ForwardCharacter),
    (SPEC | c('D'), BackwardCharacter),
    (SPEC | c('c'), MetaPrefix),
    (SPEC | c('d'), BackwardCharacter),
    (SPEC | c('e'), NextLine),
    (SPEC | c('f'), BeginningOfFile),
    (SPEC | c('h'), Help),
    (SPEC | c('i'), CtlxPrefix),
    (0x7f, DeletePreviousCharacter),
    (KEY_HOME, BeginningOfLine),
    (KEY_END, EndOfLine),
];

#[derive(Clone)]
pub struct KeyMap {
    map: std::collections::HashMap<Key, Command>,
}

impl Default for KeyMap {
    fn default() -> Self {
        KeyMap { map: DEFAULT_BINDINGS.iter().copied().collect() }
    }
}

impl KeyMap {
    pub fn lookup(&self, k: Key) -> Option<Command> {
        self.map.get(&k).copied()
    }

    pub fn bind(&mut self, k: Key, cmd: Command) {
        self.map.insert(k, cmd);
    }

    pub fn unbind(&mut self, k: Key) -> bool {
        self.map.remove(&k).is_some()
    }

    pub fn keys_for(&self, cmd: Command) -> Vec<Key> {
        let mut v: Vec<Key> = self.map.iter().filter(|(_, c)| **c == cmd).map(|(k, _)| *k).collect();
        v.sort();
        v
    }
}
