//! Strongly-typed, serde-compatible settings model and defaults.

use serde::{Deserialize, Serialize};

use crate::theme::Theme;

/// Persistent high-level game configuration. Loaded from / saved to
/// `config/settings.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub controls: Controls,
    /// Optional second key for each action. An empty string means unbound.
    #[serde(default = "default_controls_secondary")]
    pub controls_secondary: Controls,
    pub gameplay: Gameplay,
    pub stats: Stats,
}

/// Rebindable controls. Each binding is a key label produced by
/// [`crate::input::event_label`], or empty when unbound.
///
/// The `rotate_cw` / `rotate_ccw` keys keep their original names so existing
/// settings files still load; the UI calls them Rotate Right / Rotate Left.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Controls {
    pub move_left: String,
    pub move_right: String,
    pub soft_drop: String,
    pub hard_drop: String,
    pub rotate_cw: String,
    pub rotate_ccw: String,
    pub hold: String,
    pub pause: String,
    pub restart: String,
}

/// Tunable gameplay parameters.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gameplay {
    pub starting_level: u32,
    pub das: u64,
    pub arr: u64,
    pub soft_drop_factor: u32,
    pub lock_delay_ms: u64,
    pub max_lock_resets: u32,
    pub show_ghost: bool,
    pub show_fps: bool,
    /// Horizontal scale of the playfield, measured in terminal cells per block.
    /// Range 1..=4. Default 2 (each block is 2 chars wide).
    #[serde(default = "default_grid_scale")]
    pub grid_scale: u32,
    /// Draw blocks ~2.5 chars wide per scale step instead of 2, for fonts whose
    /// cells are more than twice as tall as they are wide.
    #[serde(default)]
    pub wide_blocks: bool,
    /// Held left/right moves repeat at one steady speed instead of pausing
    /// first and then speeding up.
    #[serde(default = "default_fast_movement")]
    pub fast_movement: bool,
    /// Color theme for the whole UI.
    #[serde(default)]
    pub theme: Theme,
}

fn default_controls_secondary() -> Controls {
    Controls { rotate_cw: "Up".into(), ..Controls::default() }
}

fn default_grid_scale() -> u32 {
    1
}

fn default_fast_movement() -> bool {
    true
}

/// Persisted lifetime statistics.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stats {
    pub games_played: u64,
    pub total_lines: u64,
    pub best_score: u64,
    pub best_level: u32,
    pub total_playtime_secs: f64,
    /// Fastest completed 40 Lines run, in seconds.
    #[serde(default)]
    pub best_sprint_secs: Option<f64>,
    /// Highest score from a Blitz run that lasted the full clock.
    #[serde(default)]
    pub best_blitz_score: Option<u64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            controls: Controls {
                move_left: "Left".into(),
                move_right: "Right".into(),
                soft_drop: "Down".into(),
                hard_drop: "Space".into(),
                rotate_cw: "D".into(),
                rotate_ccw: "Z".into(),
                hold: "C".into(),
                pause: "Esc".into(),
                restart: "R".into(),
            },
            controls_secondary: default_controls_secondary(),
            gameplay: Gameplay {
                starting_level: 1,
                das: 133,
                arr: 20,
                soft_drop_factor: 20,
                lock_delay_ms: 500,
                max_lock_resets: 15,
                show_ghost: true,
                show_fps: false,
                grid_scale: 1,
                wide_blocks: false,
                fast_movement: true,
                theme: Theme::default(),
            },
            stats: Stats {
                games_played: 0,
                total_lines: 0,
                best_score: 0,
                best_level: 0,
                total_playtime_secs: 0.0,
                best_sprint_secs: None,
                best_blitz_score: None,
            },
        }
    }
}

impl Settings {
    /// Returns the list of `(label, field-name)` tuples used to iterate controls
    /// in the settings UI in display order. The "field" is the serialized key.
    pub const CONTROL_FIELDS: [(&'static str, &'static str); 9] = [
        ("Move Left", "move_left"),
        ("Move Right", "move_right"),
        ("Soft Drop", "soft_drop"),
        ("Hard Drop", "hard_drop"),
        ("Rotate Right", "rotate_cw"),
        ("Rotate Left", "rotate_ccw"),
        ("Hold Piece", "hold"),
        ("Pause", "pause"),
        ("Restart", "restart"),
    ];
}