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

/// `--accent`: white at 7%, the hover wash on rows, nav items and ghost buttons.
pub fn accent() -> Rgba {
    rgba(0xffffff12)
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
