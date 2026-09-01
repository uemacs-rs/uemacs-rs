use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

use eframe::egui::Color32;

#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub family: String,
    pub size_pt: f32,
    pub file: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub yaru: bool,
    pub accent: Color32,
    pub ui_font: Font,
    pub mono_font: Font,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub window_bg: Color32,
    pub view_bg: Color32,
    pub headerbar_bg: Color32,
    pub card_bg: Color32,
    pub fg: Color32,
    pub dim_fg: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_fg: Color32,
    pub current_line: Color32,
    pub selection: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn gsetting(key: &str) -> Option<String> {
    let out = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", key]).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?;
    Some(s.trim().trim_matches('\'').to_string()).filter(|s| !s.is_empty())
}

fn accent(name: &str) -> Option<Color32> {
    Some(match name {
        "blue" => rgb(0x3584e4),
        "teal" => rgb(0x2190a4),
        "green" => rgb(0x3a944a),
        "yellow" => rgb(0xc88800),
        "orange" => rgb(0xed5b00),
        "red" => rgb(0xe62d42),
        "pink" => rgb(0xd56199),
        "purple" => rgb(0x9141ac),
        "slate" => rgb(0x6f8396),
        "bark" => rgb(0x787859),
        "sage" => rgb(0x657b69),
        "olive" => rgb(0x4b8501),
        "viridian" => rgb(0x03875b),
        "prussiangreen" => rgb(0x308280),
        "magenta" => rgb(0xb34cb3),
        "ubuntu" => rgb(0xe95420),
        _ => return None,
    })
}

fn parse_font(desc: &str, fallback: &str) -> (String, f32) {
    let desc = desc.trim();
    match desc.rsplit_once(' ') {
        Some((family, size)) if size.parse::<f32>().is_ok() => (family.trim().to_string(), size.parse().unwrap()),
        _ if !desc.is_empty() => (desc.to_string(), 11.0),
        _ => (fallback.to_string(), 11.0),
    }
}

fn font_file(family: &str, mono: bool) -> Option<PathBuf> {
    let pattern = if mono { format!("{family}:spacing=mono") } else { family.to_string() };
    let out = Command::new("fc-match").args(["-f", "%{file}", &pattern]).output().ok()?;
    let path = PathBuf::from(String::from_utf8(out.stdout).ok()?);
    let ok = matches!(path.extension().and_then(|e| e.to_str()), Some("ttf" | "otf" | "TTF" | "OTF"));
    (ok && path.exists()).then_some(path)
}

fn font(key: &str, fallback: &str, mono: bool) -> Font {
    let (family, size_pt) = parse_font(&gsetting(key).unwrap_or_default(), fallback);
    let file = font_file(&family, mono).or_else(|| font_file(fallback, mono));
    Font { family, size_pt, file }
}

impl Theme {
    pub fn detect() -> Theme {
        let gtk_theme = gsetting("gtk-theme").unwrap_or_default();
        let yaru = gtk_theme.starts_with("Yaru");
        let dark = gsetting("color-scheme").is_some_and(|s| s == "prefer-dark") || gtk_theme.ends_with("-dark");
        let yaru_accent = gtk_theme.strip_prefix("Yaru").map(|s| s.trim_start_matches('-').trim_end_matches("dark").trim_end_matches('-'));
        let accent = gsetting("accent-color")
            .filter(|_| !yaru)
            .and_then(|a| accent(&a))
            .or_else(|| yaru_accent.and_then(|a| accent(if a.is_empty() { "ubuntu" } else { a })))
            .unwrap_or(rgb(0x3584e4));
        Theme {
            dark,
            yaru,
            accent,
            ui_font: font("font-name", if yaru { "Ubuntu Sans" } else { "Adwaita Sans" }, false),
            mono_font: font("monospace-font-name", if yaru { "Ubuntu Sans Mono" } else { "Adwaita Mono" }, true),
        }
    }

    pub fn watch(tx: Sender<Theme>, wake: impl Fn() + Send + 'static) {
        std::thread::spawn(move || {
            let Ok(mut child) = Command::new("gsettings")
                .args(["monitor", "org.gnome.desktop.interface"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };
            let lines = BufReader::new(child.stdout.take().unwrap()).lines();
            for _ in lines.map_while(Result::ok) {
                if tx.send(Theme::detect()).is_err() {
                    break;
                }
                wake();
            }
            let _ = child.kill();
        });
    }

    pub fn palette(&self) -> Palette {
        let a = self.accent;
        let (window_bg, view_bg, headerbar_bg, card_bg, fg) = match (self.dark, self.yaru) {
            (false, false) => (rgb(0xfafafb), rgb(0xffffff), rgb(0xffffff), rgb(0xebebed), rgb(0x2e2e33)),
            (true, false) => (rgb(0x222226), rgb(0x1d1d20), rgb(0x2e2e32), rgb(0x2e2e32), rgb(0xffffff)),
            (false, true) => (rgb(0xfafafa), rgb(0xffffff), rgb(0xebebeb), rgb(0xf2f2f2), rgb(0x3d3d3d)),
            (true, true) => (rgb(0x242424), rgb(0x1e1e1e), rgb(0x303030), rgb(0x2c2c2c), rgb(0xffffff)),
        };
        let with_alpha = |c: Color32, al: u8| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), al);
        Palette {
            window_bg,
            view_bg,
            headerbar_bg,
            card_bg,
            fg,
            dim_fg: with_alpha(fg, 140),
            border: mix(fg, window_bg, 0.15),
            accent: if self.dark { lighten(a) } else { a },
            accent_fg: Color32::WHITE,
            current_line: with_alpha(fg, if self.dark { 10 } else { 8 }),
            selection: with_alpha(a, if self.dark { 90 } else { 64 }),
        }
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 * t + y as f32 * (1.0 - t)).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn lighten(c: Color32) -> Color32 {
    let l = |v: u8| (v as u16 + (255 - v as u16) * 3 / 10) as u8;
    Color32::from_rgb(l(c.r()), l(c.g()), l(c.b()))
}
