//! Dark theme tokens, converted from the `.dark` block of `src/routes/layout.css`.
//!
//! Named after the CSS variables so they can become design tokens later. They
//! are functions rather than constants because gpui's color constructors are
//! not `const`.

use std::time::Duration;

use gpui::{Rgba, millis, rgb, rgba};

/// `--background`: the window, the sidebar and the list sit straight on it.
pub fn background() -> Rgba {
    rgb(0x050505)
}

/// `--card`: raised surfaces. None in the prototype yet; kept so the token set is complete.
#[allow(dead_code)]
pub fn card() -> Rgba {
    rgb(0x131313)
}

/// `--muted`: placeholders, the unfilled part of a bar, the selected row.
pub fn muted() -> Rgba {
    rgb(0x1f1f1f)
}

/// `--muted-foreground`: secondary text and inactive icons.
pub fn muted_foreground() -> Rgba {
    rgb(0x898989)
}

/// `--foreground`: primary text, and the one solid control (play).
pub fn foreground() -> Rgba {
    rgb(0xf5f5f5)
}

/// `--accent`: white at 7%, the hover wash on ghost and outline buttons.
pub fn accent() -> Rgba {
    rgba(0xffffff12)
}

/// `--primary`: the filled pill.
pub fn primary() -> Rgba {
    rgb(0xf8f8f8)
}

/// `--primary` at 90%, the filled pill's `hover:opacity-90` over the background.
pub fn primary_hover() -> Rgba {
    rgba(0xf8f8f8e6)
}

/// `--primary-foreground`.
pub fn primary_foreground() -> Rgba {
    rgb(0x090909)
}

/// `--input`: white at 14%, the border of inputs and outline buttons.
pub fn input() -> Rgba {
    rgba(0xffffff24)
}

/// `bg-input/30`, the fill of inputs and outline buttons.
pub fn input_fill() -> Rgba {
    rgba(0xffffff0b)
}

/// `hover:bg-input/50`.
pub fn input_fill_hover() -> Rgba {
    rgba(0xffffff12)
}

/// Track rows: `hover:bg-foreground/[0.04]`.
pub fn row_hover() -> Rgba {
    rgba(0xf5f5f50a)
}

/// Track rows: the current track, `bg-foreground/[0.055]`.
pub fn row_current() -> Rgba {
    rgba(0xf5f5f50e)
}

/// Track rows: `bg-primary/10`, the selection.
pub fn row_selected() -> Rgba {
    rgba(0xf8f8f81a)
}

/// The cover overlay on a hovered or current row, `bg-black/55`.
pub fn cover_overlay() -> Rgba {
    rgba(0x0000008c)
}

/// Sidebar rail: the active item, `bg-foreground/[0.09]`.
pub fn rail_active() -> Rgba {
    rgba(0xf5f5f517)
}

/// Sidebar rail: `hover:bg-foreground/[0.05]`.
pub fn rail_hover() -> Rgba {
    rgba(0xf5f5f50d)
}

/// `color` at zero alpha: the hidden end of a colour transition, so the
/// in-between frames fade the colour rather than pass through black.
///
/// Used instead of `opacity(0.)` for things revealed on hover, because any
/// opacity below 1 paints the element through an offscreen group, even at 0.
pub fn hidden(mut color: Rgba) -> Rgba {
    color.alpha = 0.;
    color
}

/// `--border`: white at 10%.
pub fn border() -> Rgba {
    rgba(0xffffff1a)
}

/// Prototype-only: the background at 60%, for frosted surfaces that let
/// the blurred rows show through.
pub fn frosted() -> Rgba {
    rgba(0x05050599)
}

/// Tailwind's `transition-colors` default duration.
pub const COLOR_TRANSITION: Duration = millis(150);

/// Blur radius behind frosted surfaces.
pub const FROST_BLUR: f32 = 24.;
