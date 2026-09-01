use uemacs::Editor;

fn main() {
    let mut ed = Editor::new();
    let mut goto = None;
    for arg in std::env::args().skip(1) {
        match arg.strip_prefix('+').and_then(|n| n.parse::<i64>().ok()) {
            Some(n) => goto = Some(n),
            None => ed.find_file(&arg),
        }
    }
    if ed.cur != 0 {
        ed.cur = 0;
        ed.message.clear();
    }
    if let Some(n) = goto {
        ed.execute(uemacs::command::Command::GotoLine, true, n);
    }
    run(ed);
}

#[cfg(feature = "gui")]
fn run(ed: Editor) {
    if let Err(e) = uemacs::gui::run(ed) {
        eprintln!("em: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(feature = "gui"))]
fn run(_ed: Editor) {
    eprintln!("em: built without a frontend; rebuild with the `gui` feature");
    std::process::exit(1);
}
