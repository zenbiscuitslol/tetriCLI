//! Color mapping and block painting shared by the playfield and HUD previews.

use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Modifier, Style};

use crate::piece::Tetromino;
use crate::theme::palette;

const BLOCK: char = '█';
const GHOST: char = '▒';

/// How a block should be drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockStyle {
    Solid,
    Ghost,
    /// Greyed out (e.g. hold already used this turn).
    Disabled,
}

/// Bounds-checked cell access, so oversized layouts clip instead of panicking.
fn cell_at(buf: &mut Buffer, x: u16, y: u16) -> Option<&mut Cell> {
    let a = buf.area;
    (x >= a.left() && x < a.right() && y >= a.top() && y < a.bottom()).then(|| buf.get_mut(x, y))
}

/// Paint one solid `w`x`h` block at `(x, y)`. Terminal cells are about twice
/// as tall as wide, so callers use `w = 2 * h` for classic square blocks.
pub fn paint_block(buf: &mut Buffer, x: u16, y: u16, w: u16, h: u16, kind: Tetromino, style: BlockStyle) {
    let p = palette();
    let (ch, st) = match style {
        BlockStyle::Solid => (BLOCK, Style::default().fg(p.piece(kind)).add_modifier(Modifier::BOLD)),
        BlockStyle::Ghost => (GHOST, Style::default().fg(p.ghost)),
        BlockStyle::Disabled => (BLOCK, Style::default().fg(p.disabled)),
    };
    for row in 0..h {
        for col in 0..w {
            if let Some(cell) = cell_at(buf, x + col, y + row) {
                cell.set_char(ch).set_style(st);
            }
        }
    }
}
