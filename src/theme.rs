//! Colour themes: built in, or read from theme files (`c` cycles,
//! `--theme NAME|PATH`).
//!
//! A theme file, `NAME.theme`, sets colours by key, btop-style:
//!
//! ```text
//! # comments start with #
//! theme[base]="nord"        # built-in theme for the keys left out (default tokyo-night)
//! theme[accent]="#88c0d0"   # #rrggbb, palette index 0-255, colour name, or "default"
//! accent = 4                # plain key = value works too
//! ```
//!
//! `NAME.theme` is looked up in `$XDG_CONFIG_HOME/iptop/themes`, then
//! `<prefix>/share/iptop/themes` and `$XDG_DATA_DIRS/iptop/themes`; a file
//! named like a built-in theme replaces it. The active file is re-read when
//! it changes. Theme files are trusted local configuration, read with
//! iptop's privileges (root under sudo); messages never quote their contents.

use ratatui::style::Color;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, LazyLock, RwLock};
use std::time::{Duration, Instant};

type Rgb = (u8, u8, u8);

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub name: Cow<'static, str>,
    /// Main background; None leaves the terminal's own.
    pub bg: Option<Color>,
    pub fg: Color,
    pub dim: Color,
    pub border: Color,
    pub accent: Color,
    /// Text on accent-coloured badges.
    pub on_accent: Color,
    pub sel_bg: Color,
    /// Text of the selected row and of input.
    pub bright: Color,
    pub rx: Color,
    pub tx: Color,
    pub rx_bar: Color,
    pub tx_bar: Color,
    pub warn: Color,
    pub err: Color,
    /// low → mid → high gradients for graphs, sparklines and the map;
    /// blended if all three are RGB, otherwise used as three steps
    pub rx_grad: [Color; 3],
    pub tx_grad: [Color; 3],
    pub heat_grad: [Color; 3],
    /// World map land (block style); the sea is the background.
    pub land: Color,
}

const fn rgb(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

const fn grad(g: [Rgb; 3]) -> [Color; 3] {
    [rgb(g[0]), rgb(g[1]), rgb(g[2])]
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: Cow::Borrowed("tokyo-night"),
        bg: None,
        fg: rgb((205, 210, 230)),
        dim: rgb((110, 115, 140)),
        border: rgb((65, 72, 104)),
        accent: rgb((122, 162, 247)),
        on_accent: Color::Black,
        sel_bg: rgb((40, 44, 66)),
        bright: rgb((255, 255, 255)),
        rx: rgb((115, 218, 140)),
        tx: rgb((187, 154, 247)),
        rx_bar: rgb((26, 72, 52)),
        tx_bar: rgb((68, 46, 102)),
        warn: rgb((224, 175, 104)),
        err: rgb((247, 118, 142)),
        rx_grad: grad([(80, 200, 120), (230, 200, 70), (240, 90, 90)]),
        tx_grad: grad([(90, 180, 235), (130, 120, 245), (225, 100, 220)]),
        heat_grad: grad([(60, 110, 200), (230, 200, 70), (245, 80, 80)]),
        land: rgb((44, 50, 74)),
    },
    Theme {
        name: Cow::Borrowed("dracula"),
        bg: Some(rgb((40, 42, 54))),
        fg: rgb((248, 248, 242)),
        dim: rgb((130, 140, 180)),
        border: rgb((68, 71, 90)),
        accent: rgb((189, 147, 249)),
        on_accent: rgb((40, 42, 54)),
        sel_bg: rgb((58, 60, 78)),
        bright: rgb((255, 255, 255)),
        rx: rgb((80, 250, 123)),
        tx: rgb((255, 121, 198)),
        rx_bar: rgb((36, 84, 56)),
        tx_bar: rgb((92, 46, 80)),
        warn: rgb((241, 250, 140)),
        err: rgb((255, 85, 85)),
        rx_grad: grad([(80, 250, 123), (241, 250, 140), (255, 85, 85)]),
        tx_grad: grad([(139, 233, 253), (189, 147, 249), (255, 121, 198)]),
        heat_grad: grad([(98, 114, 164), (241, 250, 140), (255, 85, 85)]),
        land: rgb((68, 71, 90)),
    },
    Theme {
        name: Cow::Borrowed("nord"),
        bg: Some(rgb((46, 52, 64))),
        fg: rgb((216, 222, 233)),
        dim: rgb((130, 142, 165)),
        border: rgb((76, 86, 106)),
        accent: rgb((136, 192, 208)),
        on_accent: rgb((46, 52, 64)),
        sel_bg: rgb((59, 66, 82)),
        bright: rgb((255, 255, 255)),
        rx: rgb((163, 190, 140)),
        tx: rgb((180, 142, 173)),
        rx_bar: rgb((62, 78, 66)),
        tx_bar: rgb((78, 66, 86)),
        warn: rgb((235, 203, 139)),
        err: rgb((191, 97, 106)),
        rx_grad: grad([(163, 190, 140), (235, 203, 139), (191, 97, 106)]),
        tx_grad: grad([(129, 161, 193), (180, 142, 173), (208, 135, 112)]),
        heat_grad: grad([(94, 129, 172), (235, 203, 139), (191, 97, 106)]),
        land: rgb((67, 76, 94)),
    },
    Theme {
        name: Cow::Borrowed("gruvbox"),
        bg: Some(rgb((40, 40, 40))),
        fg: rgb((235, 219, 178)),
        dim: rgb((146, 131, 116)),
        border: rgb((80, 73, 69)),
        accent: rgb((250, 189, 47)),
        on_accent: rgb((40, 40, 40)),
        sel_bg: rgb((60, 56, 54)),
        bright: rgb((255, 255, 255)),
        rx: rgb((184, 187, 38)),
        tx: rgb((131, 165, 152)),
        rx_bar: rgb((66, 70, 30)),
        tx_bar: rgb((50, 66, 62)),
        warn: rgb((254, 128, 25)),
        err: rgb((251, 73, 52)),
        rx_grad: grad([(184, 187, 38), (250, 189, 47), (251, 73, 52)]),
        tx_grad: grad([(131, 165, 152), (211, 134, 155), (254, 128, 25)]),
        heat_grad: grad([(69, 133, 136), (250, 189, 47), (251, 73, 52)]),
        land: rgb((80, 73, 69)),
    },
    Theme {
        name: Cow::Borrowed("catppuccin"),
        bg: Some(rgb((30, 30, 46))),
        fg: rgb((205, 214, 244)),
        dim: rgb((127, 132, 156)),
        border: rgb((69, 71, 90)),
        accent: rgb((137, 180, 250)),
        on_accent: rgb((30, 30, 46)),
        sel_bg: rgb((49, 50, 68)),
        bright: rgb((255, 255, 255)),
        rx: rgb((166, 227, 161)),
        tx: rgb((203, 166, 247)),
        rx_bar: rgb((44, 70, 54)),
        tx_bar: rgb((66, 52, 90)),
        warn: rgb((249, 226, 175)),
        err: rgb((243, 139, 168)),
        rx_grad: grad([(166, 227, 161), (249, 226, 175), (243, 139, 168)]),
        tx_grad: grad([(137, 220, 235), (203, 166, 247), (245, 194, 231)]),
        heat_grad: grad([(116, 199, 236), (249, 226, 175), (243, 139, 168)]),
        land: rgb((69, 71, 90)),
    },
    Theme {
        name: Cow::Borrowed("solarized-light"),
        bg: Some(rgb((253, 246, 227))),
        fg: rgb((60, 76, 82)),
        dim: rgb((130, 145, 148)),
        border: rgb((200, 196, 180)),
        accent: rgb((38, 139, 210)),
        on_accent: rgb((253, 246, 227)),
        sel_bg: rgb((235, 228, 205)),
        bright: rgb((7, 54, 66)),
        rx: rgb((95, 135, 0)),
        tx: rgb((108, 113, 196)),
        rx_bar: rgb((222, 232, 196)),
        tx_bar: rgb((226, 224, 242)),
        warn: rgb((203, 75, 22)),
        err: rgb((220, 50, 47)),
        rx_grad: grad([(133, 153, 0), (181, 137, 0), (220, 50, 47)]),
        tx_grad: grad([(42, 161, 152), (108, 113, 196), (211, 54, 130)]),
        heat_grad: grad([(38, 139, 210), (181, 137, 0), (220, 50, 47)]),
        land: rgb((222, 214, 190)),
    },
    Theme {
        name: Cow::Borrowed("mono"),
        bg: None,
        fg: rgb((220, 220, 220)),
        dim: rgb((130, 130, 130)),
        border: rgb((80, 80, 80)),
        accent: rgb((240, 240, 240)),
        on_accent: Color::Black,
        sel_bg: rgb((50, 50, 50)),
        bright: rgb((255, 255, 255)),
        rx: rgb((230, 230, 230)),
        tx: rgb((160, 160, 160)),
        rx_bar: rgb((62, 62, 62)),
        tx_bar: rgb((44, 44, 44)),
        warn: rgb((255, 255, 255)),
        err: rgb((255, 255, 255)),
        rx_grad: grad([(110, 110, 110), (190, 190, 190), (255, 255, 255)]),
        tx_grad: grad([(90, 90, 90), (160, 160, 160), (230, 230, 230)]),
        heat_grad: grad([(90, 90, 90), (180, 180, 180), (255, 255, 255)]),
        land: rgb((58, 58, 58)),
    },
    // The 16 ANSI colours only, for terminals without true colour (the
    // terminal's own palette decides what they look like).
    Theme {
        name: Cow::Borrowed("tty"),
        bg: None,
        fg: Color::Reset,
        dim: Color::DarkGray,
        border: Color::DarkGray,
        accent: Color::Cyan,
        on_accent: Color::Black,
        sel_bg: Color::Blue,
        bright: Color::White,
        rx: Color::Green,
        tx: Color::Magenta,
        rx_bar: Color::DarkGray,
        tx_bar: Color::DarkGray,
        warn: Color::Yellow,
        err: Color::Red,
        rx_grad: [Color::Green, Color::Yellow, Color::Red],
        tx_grad: [Color::Blue, Color::Magenta, Color::Red],
        heat_grad: [Color::Green, Color::Yellow, Color::Red],
        land: Color::DarkGray,
    },
];

impl Theme {
    /// The colour behind a theme file key (except `bg`, which is optional).
    fn color_mut(&mut self, key: &str) -> Option<&mut Color> {
        Some(match key {
            "fg" => &mut self.fg,
            "dim" => &mut self.dim,
            "border" => &mut self.border,
            "accent" => &mut self.accent,
            "on_accent" => &mut self.on_accent,
            "sel_bg" => &mut self.sel_bg,
            "bright" => &mut self.bright,
            "rx" => &mut self.rx,
            "tx" => &mut self.tx,
            "rx_bar" => &mut self.rx_bar,
            "tx_bar" => &mut self.tx_bar,
            "warn" => &mut self.warn,
            "err" => &mut self.err,
            "rx_start" => &mut self.rx_grad[0],
            "rx_mid" => &mut self.rx_grad[1],
            "rx_end" => &mut self.rx_grad[2],
            "tx_start" => &mut self.tx_grad[0],
            "tx_mid" => &mut self.tx_grad[1],
            "tx_end" => &mut self.tx_grad[2],
            "heat_start" => &mut self.heat_grad[0],
            "heat_mid" => &mut self.heat_grad[1],
            "heat_end" => &mut self.heat_grad[2],
            "land" => &mut self.land,
            _ => return None,
        })
    }
}

/// `#rrggbb`, a palette index, a colour name, or `default` (the terminal's).
fn parse_color(v: &str) -> Option<Color> {
    if v.is_empty() || v.eq_ignore_ascii_case("default") || v.eq_ignore_ascii_case("none") {
        return Some(Color::Reset);
    }
    Color::from_str(v).ok()
}

/// The value of a `key = value` line: quotes and a trailing comment removed.
fn value(v: &str) -> &str {
    let v = v.trim();
    for q in ['"', '\''] {
        if let Some(rest) = v.strip_prefix(q) {
            return rest.split_once(q).map_or(rest, |(x, _)| x);
        }
    }
    let b = v.as_bytes();
    let cut = (1..b.len()).find(|&i| b[i] == b'#' && b[i - 1].is_ascii_whitespace()).unwrap_or(b.len());
    v[..cut].trim_end()
}

/// Theme files larger than this are refused.
const MAX_SIZE: u64 = 64 * 1024;

/// Parse a theme file. Keys left out come from the base theme; bad lines
/// keep the base colour and give the first problem (by line number only,
/// never quoting the file) as a warning.
pub fn parse(name: &str, text: &str) -> (Theme, Option<String>) {
    let mut problems = Vec::new();
    let mut pairs = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            problems.push(format!("line {}: expected key = value", n + 1));
            continue;
        };
        let k = k.trim();
        let k = k.strip_prefix("theme[").and_then(|k| k.strip_suffix(']')).unwrap_or(k).trim();
        pairs.push((n + 1, k, value(v)));
    }
    let base = match pairs.iter().rev().find(|p| p.1 == "base") {
        Some(&(n, _, b)) => THEMES.iter().find(|t| t.name == b).unwrap_or_else(|| {
            problems.push(format!("line {n}: unknown base theme"));
            &THEMES[0]
        }),
        None => &THEMES[0],
    };
    let mut t = base.clone();
    t.name = Cow::Owned(clean(name));
    for (n, k, v) in pairs {
        if k == "base" {
            continue;
        }
        let known = k == "bg" || t.color_mut(k).is_some();
        match (known, parse_color(v)) {
            (false, _) => problems.push(format!("line {n}: unknown key")),
            (true, None) => problems.push(format!("line {n}: bad colour")),
            (true, Some(c)) if k == "bg" => t.bg = (c != Color::Reset).then_some(c),
            (true, Some(c)) => {
                if let Some(slot) = t.color_mut(k) {
                    *slot = c;
                }
            }
        }
    }
    let warn = problems.first().map(|w| match problems.len() {
        1 => w.clone(),
        n => format!("{w} (+{} more)", n - 1),
    });
    (t, warn)
}

/// `s` safe to show: control characters replaced.
pub fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { '?' } else { c }).collect()
}

/// Read a regular file (symlinks are followed) of at most MAX_SIZE.
fn read_file(path: &Path) -> std::io::Result<String> {
    use std::io::{Error, ErrorKind, Read};
    use std::os::unix::fs::OpenOptionsExt;
    let not_regular = || Error::new(ErrorKind::InvalidInput, "not a regular file");
    if !std::fs::metadata(path)?.is_file() {
        return Err(not_regular());
    }
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path)?;
    if !file.metadata()?.is_file() {
        return Err(not_regular());
    }
    let mut buf = Vec::new();
    file.take(MAX_SIZE + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_SIZE {
        return Err(Error::new(ErrorKind::InvalidData, "larger than 64 KiB"));
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Read and parse a theme file; the warning is prefixed with its name.
fn load_file(path: &Path) -> Result<(Theme, Option<String>), String> {
    let text = read_file(path).map_err(|e| format!("cannot read {}: {e}", clean(&path.to_string_lossy())))?;
    let file = clean(&path.file_name().unwrap_or_default().to_string_lossy());
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let (t, warn) = parse(&name, &text);
    Ok((t, warn.map(|w| format!("{file}: {w}"))))
}

/// Theme directories, first match wins.
pub fn dirs() -> &'static [PathBuf] {
    static DIRS: LazyLock<Vec<PathBuf>> = LazyLock::new(|| {
        let mut v: Vec<PathBuf> = crate::config::dirs().into_iter().map(|d| d.join("themes")).collect();
        if let Some(prefix) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.parent()?.to_path_buf())) {
            v.push(prefix.join("share/iptop/themes"));
        }
        let data = std::env::var("XDG_DATA_DIRS").ok().filter(|d| !d.is_empty());
        let data = data.as_deref().unwrap_or("/usr/local/share:/usr/share");
        v.extend(data.split(':').filter(|d| !d.is_empty()).map(|d| Path::new(d).join("iptop/themes")));
        let mut seen = std::collections::HashSet::new();
        v.retain(|d| seen.insert(d.clone()));
        v
    });
    &DIRS
}

fn locate(name: &str) -> Option<PathBuf> {
    dirs().iter().map(|d| d.join(format!("{name}.theme"))).find(|p| p.is_file())
}

/// All theme names: the built-ins, then the theme files.
pub fn names() -> Vec<String> {
    let mut v: Vec<String> = THEMES.iter().map(|t| t.name.to_string()).collect();
    let mut files: Vec<String> = dirs()
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .filter_map(|e| {
            let p = e.ok()?.path();
            if p.extension()? != "theme" {
                return None;
            }
            let name = p.file_stem()?.to_str()?;
            (!name.chars().any(char::is_control)).then(|| name.to_string())
        })
        .collect();
    files.sort();
    for f in files {
        if !v.contains(&f) {
            v.push(f);
        }
    }
    v
}

/// A theme as asked for: by name, or a file path (contains `/` or ends in `.theme`).
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Name(String),
    File(PathBuf),
}

impl Pick {
    pub fn parse(s: &str) -> Pick {
        if s.contains('/') || s.ends_with(".theme") {
            Pick::File(s.into())
        } else {
            Pick::Name(s.into())
        }
    }

    fn path(&self) -> Option<PathBuf> {
        match self {
            Pick::Name(n) => locate(n),
            Pick::File(p) => Some(p.clone()),
        }
    }
}

static CUR: LazyLock<RwLock<Arc<Theme>>> = LazyLock::new(|| RwLock::new(Arc::new(THEMES[0].clone())));

/// The active theme.
pub fn th() -> Arc<Theme> {
    CUR.read().unwrap_or_else(|e| e.into_inner()).clone()
}

fn set(t: Theme) {
    *CUR.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(t);
}

/// What tells versions of a file apart: identity, size and times of what
/// the path leads to; None if it is missing.
type Stamp = Option<(u64, u64, u64, i64, i64, i64, i64)>;

fn stamp(path: &Path) -> Stamp {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path).ok()?;
    Some((m.dev(), m.ino(), m.size(), m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec()))
}

/// The selected theme and the file it came from, watched for changes.
pub struct Active {
    pick: Pick,
    /// The file and stamp of the last successful load.
    file: Option<(PathBuf, Stamp)>,
    /// The last load failed with this: retried every check, reported once.
    failed: Option<String>,
    checked: Instant,
}

impl Active {
    /// Select and apply a theme, and return its warning. Without such a
    /// theme (yet) the default stays, until the file appears.
    pub fn new(pick: Pick) -> (Active, Option<String>) {
        let mut a = Active { pick, file: None, failed: None, checked: Instant::now() };
        let warn = a.load().unwrap_or_else(|e| Some(format!("{e}; using {}", th().name)));
        (a, warn)
    }

    fn current(&self) -> Option<(PathBuf, Stamp)> {
        self.pick.path().map(|p| {
            let s = stamp(&p);
            (p, s)
        })
    }

    fn load(&mut self) -> Result<Option<String>, String> {
        // Stamped before reading: a change while reading is seen next time.
        let file = self.current();
        let r = match (&file, &self.pick) {
            (Some((p, _)), _) => load_file(p),
            // A theme file that went away keeps its palette (until it is back);
            // the built-in one is for a start or a switch.
            (None, Pick::Name(n)) if self.file.is_some() => Err(format!("{}.theme is gone", clean(n))),
            (None, Pick::Name(n)) => match THEMES.iter().find(|t| t.name == n.as_str()) {
                Some(t) => Ok((t.clone(), None)),
                None => Err(format!("no theme '{}' (available: {})", clean(n), names().join(", "))),
            },
            (None, Pick::File(_)) => unreachable!(),
        };
        match r {
            Ok((t, warn)) => {
                set(t);
                self.file = file;
                self.failed = None;
                Ok(warn)
            }
            Err(e) => {
                self.failed = Some(e.clone());
                Err(e)
            }
        }
    }

    /// Switch to the next theme (`c`).
    pub fn next(&mut self) -> Result<Option<String>, String> {
        let names = names();
        let cur = th().name.to_string();
        let start = names.iter().position(|n| *n == cur).map_or(0, |i| i + 1);
        let old = self.pick.clone();
        let mut err = String::new();
        for k in 0..names.len() {
            self.pick = Pick::Name(names[(start + k) % names.len()].clone());
            self.file = None;
            match self.load() {
                Ok(warn) => return Ok(warn),
                Err(e) => err = e,
            }
        }
        self.pick = old;
        Err(err)
    }

    /// Once a second: reload the theme if its file has appeared, changed or
    /// gone, or the last load failed. None if nothing new happened.
    pub fn poll(&mut self) -> Option<Result<Option<String>, String>> {
        if self.checked.elapsed() < Duration::from_secs(1) {
            return None;
        }
        self.checked = Instant::now();
        let failed = self.failed.clone();
        if failed.is_none() && self.current() == self.file {
            return None;
        }
        let r = self.load();
        // A retry that fails the same way again is not news.
        match (&r, failed) {
            (Err(e), Some(f)) if *e == f => None,
            _ => Some(r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Theme file keys, in the order the shipped files use.
    const KEYS: &[&str] = &[
        "bg",
        "fg",
        "dim",
        "border",
        "accent",
        "on_accent",
        "sel_bg",
        "bright",
        "rx",
        "tx",
        "rx_bar",
        "tx_bar",
        "warn",
        "err",
        "rx_start",
        "rx_mid",
        "rx_end",
        "tx_start",
        "tx_mid",
        "tx_end",
        "heat_start",
        "heat_mid",
        "heat_end",
        "land",
    ];

    fn get(t: &Theme, key: &str) -> Color {
        match key {
            "bg" => t.bg.unwrap_or(Color::Reset),
            k => *t.clone().color_mut(k).unwrap(),
        }
    }

    /// A theme as a theme file.
    fn write(t: &Theme) -> String {
        let mut s = format!("# iptop theme: {}\n", t.name);
        for k in KEYS {
            let v = match get(t, k) {
                Color::Reset => "default".to_string(),
                Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
                c => c.to_string().to_lowercase(),
            };
            s += &format!("theme[{k}]=\"{v}\"\n");
        }
        s
    }

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("iptop-test-{}-{name}", std::process::id()))
    }

    #[test]
    fn round_trip() {
        for t in THEMES {
            let (u, warn) = parse(&t.name, &write(t));
            assert_eq!(warn, None);
            assert_eq!(&u, t);
        }
    }

    #[test]
    fn shipped_files_match_builtins() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes");
        for t in THEMES {
            let (u, warn) = load_file(&dir.join(format!("{}.theme", t.name))).unwrap();
            assert_eq!(warn, None);
            assert_eq!(&u, t, "themes/{}.theme differs from the built-in theme", t.name);
        }
    }

    #[test]
    fn fallback_and_syntax() {
        let text = "# comment\n\ntheme[base]=\"nord\"\ntheme[accent]=\"#102030\"\nrx = 2  # green\ntx='bright-red'\nbg = \"\"\n";
        let (t, warn) = parse("mine", text);
        assert_eq!(warn, None);
        let nord = &THEMES[2];
        assert_eq!(t.name, "mine");
        assert_eq!(t.accent, Color::Rgb(0x10, 0x20, 0x30));
        assert_eq!(t.rx, Color::Indexed(2));
        assert_eq!(t.tx, Color::LightRed);
        assert_eq!(t.bg, None);
        assert_eq!(t.fg, nord.fg);
        assert_eq!(t.heat_grad, nord.heat_grad);
        let (t, _) = parse("x", "theme[fg]=\"#ffffff\"");
        assert_eq!((t.fg, t.dim), (Color::Rgb(255, 255, 255), THEMES[0].dim));
    }

    #[test]
    fn warnings_quote_nothing() {
        let text = "TOKEN=hunter2\ntheme[fg]=\"hunter2\"\nnonsense\nbase = foo\ntheme[dim]=\"red\"\n";
        let (t, warn) = parse("a\x1b]0;x\x07", text);
        assert_eq!(warn.as_deref(), Some("line 3: expected key = value (+3 more)"));
        let (_, warn) = parse("x", "TOKEN=hunter2\n");
        assert_eq!(warn.as_deref(), Some("line 1: unknown key"));
        let (_, warn) = parse("x", "theme[fg]=\"hunter2\"\n");
        assert_eq!(warn.as_deref(), Some("line 1: bad colour"));
        assert_eq!((t.fg, t.dim), (THEMES[0].fg, Color::Red));
        assert_eq!(t.name, "a?]0;x?");
    }

    #[test]
    fn regular_files_within_64k() {
        let fifo = tmp("fifo.theme");
        let c = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        assert!(load_file(&fifo).unwrap_err().contains("not a regular file"));
        std::fs::remove_file(&fifo).unwrap();
        assert!(load_file(Path::new("/dev/null")).unwrap_err().contains("not a regular file"));
        let big = tmp("big.theme");
        std::fs::write(&big, "#\n".repeat(40 * 1024)).unwrap();
        assert!(load_file(&big).unwrap_err().contains("larger than 64 KiB"));
        std::fs::remove_file(&big).unwrap();
    }

    #[test]
    fn reload() {
        let p = tmp("reload.theme");
        let wait = |a: &mut Active| a.checked -= Duration::from_secs(2);
        std::fs::write(&p, "theme[fg]=\"#010203\"\n").unwrap();
        let (mut a, warn) = Active::new(Pick::File(p.clone()));
        assert_eq!(warn, None);
        assert_eq!(th().fg, Color::Rgb(1, 2, 3));
        wait(&mut a);
        assert!(a.poll().is_none(), "unchanged");

        // Replaced by a file of the same size and mtime: still noticed.
        let mtime = std::fs::metadata(&p).unwrap().modified().unwrap();
        let new = tmp("reload.new");
        std::fs::write(&new, "theme[fg]=\"#040506\"\n").unwrap();
        std::fs::File::options().write(true).open(&new).unwrap().set_modified(mtime).unwrap();
        std::fs::rename(&new, &p).unwrap();
        wait(&mut a);
        assert_eq!(a.poll(), Some(Ok(None)));
        assert_eq!(th().fg, Color::Rgb(4, 5, 6));

        // Gone: the last theme stays, the error is reported once, and the
        // file is loaded again once it is back.
        std::fs::write(&p, "theme[fg]=\"#070809\"\n").unwrap();
        std::fs::rename(&p, p.with_extension("gone")).unwrap();
        wait(&mut a);
        assert!(a.poll().unwrap().is_err());
        assert_eq!(th().fg, Color::Rgb(4, 5, 6));
        wait(&mut a);
        assert_eq!(a.poll(), None, "the same failure again");
        std::fs::rename(p.with_extension("gone"), &p).unwrap();
        wait(&mut a);
        assert_eq!(a.poll(), Some(Ok(None)));
        assert_eq!(th().fg, Color::Rgb(7, 8, 9));
        std::fs::remove_file(&p).unwrap();

        let (_, warn) = Active::new(Pick::Name("no-such-theme".into()));
        assert!(warn.unwrap().starts_with("no theme 'no-such-theme'"));

        // A theme file named like a built-in that goes away keeps its palette
        // (no switch to the built-in one) until it is back. The test binary's
        // <prefix>/share/iptop/themes is one of the theme directories.
        let exe = std::env::current_exe().unwrap();
        let dir = exe.parent().unwrap().parent().unwrap().join("share/iptop/themes");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("nord.theme");
        std::fs::write(&f, "theme[fg]=\"#010203\"\n").unwrap();
        if locate("nord").as_ref() == Some(&f) {
            let (mut a, _) = Active::new(Pick::Name("nord".into()));
            assert_eq!(th().fg, Color::Rgb(1, 2, 3));
            std::fs::remove_file(&f).unwrap();
            wait(&mut a);
            assert_eq!(a.poll(), Some(Err("nord.theme is gone".into())));
            assert_eq!(th().fg, Color::Rgb(1, 2, 3));
            std::fs::write(&f, "theme[fg]=\"#040506\"\n").unwrap();
            wait(&mut a);
            assert_eq!(a.poll(), Some(Ok(None)));
            assert_eq!(th().fg, Color::Rgb(4, 5, 6));
            // A switch with c still reaches the built-in themes.
            a.next().unwrap();
            assert_eq!(th().name, "gruvbox");
        }
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn pick() {
        assert_eq!(Pick::parse("nord"), Pick::Name("nord".into()));
        assert_eq!(Pick::parse("my.theme"), Pick::File("my.theme".into()));
        assert_eq!(Pick::parse("/tmp/x"), Pick::File("/tmp/x".into()));
    }
}
