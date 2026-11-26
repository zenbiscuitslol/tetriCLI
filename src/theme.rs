//! Color themes. Each [`Theme`] maps to a [`Palette`] that every screen draws
//! from, so switching themes recolors the menus, HUD and pieces together.
//!
//! The active theme is a process-wide value set once per frame by the renderer
//! (see [`set_current`]), so drawing helpers can call [`palette`] without the
//! settings being threaded through every function.

use std::sync::atomic::{AtomicU8, Ordering};

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

use crate::piece::Tetromino;

/// A selectable color theme. Serialized by name in `config/settings.json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Theme {
    /// The original look: Guideline piece colors with cyan/yellow accents.
    #[default]
    Classic,
    /// Black and white only; pieces are told apart by shades of grey.
    Monochrome,
    /// Hot pinks, purples and electric blues.
    Neon,
    /// Four shades of green, like an old handheld's LCD.
    Retro,
}

impl Theme {
    /// Every theme, in the order the settings menu cycles through them.
    pub const ALL: [Theme; 4] = [Theme::Classic, Theme::Monochrome, Theme::Neon, Theme::Retro];

    /// Display name shown in the settings menu.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Classic => "Classic",
            Theme::Monochrome => "Black & White",
            Theme::Neon => "Neon",
            Theme::Retro => "Retro",
        }
    }

    /// The next (`forward`) or previous theme, wrapping around.
    pub fn cycle(self, forward: bool) -> Theme {
        let n = Self::ALL.len();
        let i = self as usize;
        Self::ALL[if forward { (i + 1) % n } else { (i + n - 1) % n }]
    }

    pub fn palette(self) -> &'static Palette {
        match self {
            Theme::Classic => &CLASSIC,
            Theme::Monochrome => &MONOCHROME,
            Theme::Neon => &NEON,
            Theme::Retro => &RETRO,
        }
    }
}

/// Every color the UI uses, by role.
pub struct Palette {
    /// Piece colors in `Tetromino` order: I, O, T, S, Z, J, L.
    pub pieces: [Color; 7],
    /// Ghost piece.
    pub ghost: Color,
    /// Greyed-out hold piece.
    pub disabled: Color,
    /// Titles, panel headings and menu box borders.
    pub accent: Color,
    /// Playfield and HUD panel borders.
    pub border: Color,
    /// Selected menu item.
    pub highlight: Color,
    /// Text drawn on top of a `highlight` background (selected key chip).
    pub on_highlight: Color,
    /// Labels and unselected menu items.
    pub text: Color,
    /// Values and emphasized text.
    pub value: Color,
    /// Hints, footers and other low-priority text.
    pub dim: Color,
    /// Line-clear banner and the first Blitz time warnings.
    pub warn: Color,
    /// Final Blitz time warning.
    pub danger: Color,
    /// T-Spin banner.
    pub tspin: Color,
    /// Perfect Clear banner.
    pub perfect: Color,
}

impl Palette {
    pub fn piece(&self, kind: Tetromino) -> Color {
        let i = match kind {
            Tetromino::I => 0,
            Tetromino::O => 1,
            Tetromino::T => 2,
            Tetromino::S => 3,
            Tetromino::Z => 4,
            Tetromino::J => 5,
            Tetromino::L => 6,
        };
        self.pieces[i]
    }
}

const fn grey(v: u8) -> Color {
    Color::Rgb(v, v, v)
}

static CLASSIC: Palette = Palette {
    pieces: [
        Color::Cyan,
        Color::Yellow,
        Color::Magenta,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::LightYellow,
    ],
    ghost: Color::DarkGray,
    disabled: Color::DarkGray,
    accent: Color::Cyan,
    border: Color::Reset,
    highlight: Color::Yellow,
    on_highlight: Color::Black,
    text: Color::Gray,
    value: Color::White,
    dim: Color::DarkGray,
    warn: Color::Yellow,
    danger: Color::Red,
    tspin: Color::Magenta,
    perfect: Color::Cyan,
};

static MONOCHROME: Palette = Palette {
    pieces: [grey(255), grey(225), grey(195), grey(240), grey(180), grey(210), grey(165)],
    ghost: grey(90),
    disabled: grey(70),
    accent: grey(255),
    border: grey(200),
    highlight: grey(255),
    on_highlight: grey(0),
    text: grey(170),
    value: grey(255),
    dim: grey(100),
    warn: grey(255),
    danger: grey(255),
    tspin: grey(255),
    perfect: grey(255),
};

static NEON: Palette = Palette {
    pieces: [
        Color::Rgb(0, 240, 255),   // I: electric cyan
        Color::Rgb(255, 230, 0),   // O: laser yellow
        Color::Rgb(190, 70, 255),  // T: violet
        Color::Rgb(57, 255, 20),   // S: acid green
        Color::Rgb(255, 40, 120),  // Z: hot pink
        Color::Rgb(60, 110, 255),  // J: ultramarine
        Color::Rgb(255, 130, 30),  // L: neon orange
    ],
    ghost: Color::Rgb(95, 60, 130),
    disabled: Color::Rgb(75, 55, 95),
    accent: Color::Rgb(255, 60, 200),
    border: Color::Rgb(140, 70, 220),
    highlight: Color::Rgb(0, 240, 255),
    on_highlight: Color::Rgb(20, 0, 40),
    text: Color::Rgb(200, 170, 230),
    value: Color::Rgb(255, 255, 255),
    dim: Color::Rgb(120, 90, 160),
    warn: Color::Rgb(255, 230, 0),
    danger: Color::Rgb(255, 40, 120),
    tspin: Color::Rgb(190, 70, 255),
    perfect: Color::Rgb(0, 240, 255),
};

const LCD_LIGHTEST: Color = Color::Rgb(155, 188, 15);
const LCD_LIGHT: Color = Color::Rgb(139, 172, 15);
const LCD_DARK: Color = Color::Rgb(48, 98, 48);
const LCD_DARKEST: Color = Color::Rgb(15, 56, 15);

static RETRO: Palette = Palette {
    pieces: [
        LCD_LIGHTEST,
        LCD_LIGHT,
        Color::Rgb(110, 150, 30),
        LCD_LIGHTEST,
        Color::Rgb(90, 130, 40),
        LCD_LIGHT,
        Color::Rgb(110, 150, 30),
    ],
    ghost: LCD_DARK,
    disabled: LCD_DARKEST,
    accent: LCD_LIGHTEST,
    border: LCD_DARK,
    highlight: LCD_LIGHTEST,
    on_highlight: LCD_DARKEST,
    text: LCD_LIGHT,
    value: LCD_LIGHTEST,
    dim: LCD_DARK,
    warn: LCD_LIGHTEST,
    danger: LCD_LIGHTEST,
    tspin: LCD_LIGHTEST,
    perfect: LCD_LIGHTEST,
};

static CURRENT: AtomicU8 = AtomicU8::new(Theme::Classic as u8);

/// Make `theme` the one [`palette`] returns.
pub fn set_current(theme: Theme) {
    CURRENT.store(theme as u8, Ordering::Relaxed);
}

/// The palette of the active theme.
pub fn palette() -> &'static Palette {
    let i = CURRENT.load(Ordering::Relaxed) as usize;
    Theme::ALL.get(i).copied().unwrap_or_default().palette()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_visits_every_theme_and_wraps() {
        let mut t = Theme::Classic;
        for expected in Theme::ALL.iter().cycle().skip(1).take(Theme::ALL.len()) {
            t = t.cycle(true);
            assert_eq!(t, *expected);
        }
        assert_eq!(Theme::Classic.cycle(false), Theme::Retro);
    }

    #[test]
    fn all_matches_discriminants() {
        for (i, t) in Theme::ALL.iter().enumerate() {
            assert_eq!(*t as usize, i);
        }
    }
}
