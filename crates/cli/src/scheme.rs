//! The colours a terminal draws with, read from any of the supported formats.
use crate::colour::{Rgb, Rgba};
use serde::Serialize;
use std::fmt;

/// The scheme file formats we read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    WindowsTerminal,
    Iterm2,
    Alacritty,
    Kitty,
    Ghostty,
    Wezterm,
    Base16,
    Base24,
}

impl Format {
    pub const ALL: [Format; 8] = [
        Format::WindowsTerminal,
        Format::Iterm2,
        Format::Alacritty,
        Format::Kitty,
        Format::Ghostty,
        Format::Wezterm,
        Format::Base16,
        Format::Base24,
    ];

    /// The name used on the command line and in reports.
    pub fn id(self) -> &'static str {
        match self {
            Format::WindowsTerminal => "windows-terminal",
            Format::Iterm2 => "iterm2",
            Format::Alacritty => "alacritty",
            Format::Kitty => "kitty",
            Format::Ghostty => "ghostty",
            Format::Wezterm => "wezterm",
            Format::Base16 => "base16",
            Format::Base24 => "base24",
        }
    }

    /// The name people know the app or palette system by.
    pub fn label(self) -> &'static str {
        match self {
            Format::WindowsTerminal => "Windows Terminal",
            Format::Iterm2 => "iTerm2",
            Format::Alacritty => "Alacritty",
            Format::Kitty => "kitty",
            Format::Ghostty => "Ghostty",
            Format::Wezterm => "WezTerm",
            Format::Base16 => "Base16",
            Format::Base24 => "Base24",
        }
    }

    pub fn from_id(id: &str) -> Option<Format> {
        Format::ALL.into_iter().find(|f| f.id() == id)
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// What sits behind the terminal background colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Surface {
    /// the background colour is drawn as it is
    Opaque,
    /// the window lets the desktop show through, with this opacity from 0 to 1
    Translucent(f64),
    /// a picture is drawn behind the text. No single colour can stand for it
    Image,
}

/// Every colour a scheme gives, before it is composited onto what lies beneath it.
#[derive(Debug, Clone)]
pub struct Scheme {
    pub name: String,
    pub format: Format,
    pub foreground: Option<Rgba>,
    pub background: Option<Rgb>,
    pub surface: Surface,
    /// slots 0 to 7 are the normal colours and 8 to 15 the bright ones
    pub ansi: [Option<Rgba>; 16],
    pub selection: Option<Rgba>,
    /// the text colour inside a selection
    pub selected: Option<Rgba>,
    pub cursor: Option<Rgba>,
    /// the text colour inside a block cursor
    pub cursor_text: Option<Rgba>,
    pub cursor_border: Option<Rgba>,
    pub dim: Option<Rgba>,
    /// explicit faint versions of the eight normal colours, where the format has them
    pub dim_ansi: Option<[Option<Rgba>; 8]>,
    /// anything the reader could not measure, said in words
    pub notes: Vec<String>,
}

impl Scheme {
    pub fn empty(name: &str, format: Format) -> Scheme {
        Scheme {
            name: name.to_owned(),
            format,
            foreground: None,
            background: None,
            surface: Surface::Opaque,
            ansi: [None; 16],
            selection: None,
            selected: None,
            cursor: None,
            cursor_text: None,
            cursor_border: None,
            dim: None,
            dim_ansi: None,
            notes: Vec::new(),
        }
    }

    /// The background as an opaque colour, for formats that use it as a cell reference.
    pub fn background_paint(&self) -> Option<Rgba> {
        self.background.map(Rgba::opaque)
    }
}

/// The names of the 16 ANSI slots in reports.
pub const ANSI_NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright black",
    "bright red",
    "bright green",
    "bright yellow",
    "bright blue",
    "bright magenta",
    "bright cyan",
    "bright white",
];
