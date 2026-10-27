//! Placeholder cover art: the per-track gradient the real app paints.
//!
//! Ported from `src-tauri/core/src/placeholder_art.rs`, which reimplements
//! `coverGradient` from `src/lib/cover.ts` and pins the hash, the oklch
//! conversion and the angles against the frontend in its tests.

use gpui::{Background, Rgba, linear_color_stop, linear_gradient};

/// The text a track's art is derived from, as `coverSeed` builds it.
pub fn seed(title: &str, artist: &str) -> String {
    format!("{artist}::{title}")
}

/// FNV-1a over UTF-16 code units.
///
/// Code units rather than the Rust port's bytes, because the tiles on screen
/// come from `charCodeAt` in the frontend. The two agree on ASCII and differ
/// above it, for example on "Lina Kovač".
fn hash(text: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for unit in text.encode_utf16() {
        h ^= u32::from(unit);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// `coverGradient(seed)` as a gpui background.
pub fn gradient(seed: &str) -> Background {
    let h = hash(if seed.is_empty() { "untitled" } else { seed });

    let hue = (h % 360) as f32;
    let shift = (24 + ((h >> 9) % 44)) as f32;
    let angle = (110 + ((h >> 17) % 60)) as f32;

    let from = oklch_to_srgb(0.66, 0.16, hue);
    let to = oklch_to_srgb(0.48, 0.19, (hue + shift) % 360.);

    // CSS stretches the gradient line to `w|sin| + h|cos|` so the two corners
    // it passes get exactly the end colours. gpui-ce's line is the box's edge
    // length instead (`linear_gradient_ratio` in gpui_ce_render's
    // shaders/common.rs), so on a square the stops are moved out by the same
    // factor, centred, which gives the CSS ramp.
    let radians = angle.to_radians();
    let stretch = radians.sin().abs() + radians.cos().abs();
    // Both the CSS (for oklch stops) and gpui-ce's default interpolate in Oklab.
    linear_gradient(
        angle,
        linear_color_stop(from, 0.5 - stretch / 2.),
        linear_color_stop(to, 0.5 + stretch / 2.),
    )
}

/// Oklch to sRGB, kept as floats rather than the port's 8-bit output.
///
/// Out-of-gamut channels are clipped, as Chromium does for a solid oklch colour.
fn oklch_to_srgb(lightness: f32, chroma: f32, hue_deg: f32) -> Rgba {
    let hue = hue_deg.to_radians();
    let a = chroma * hue.cos();
    let b = chroma * hue.sin();

    let l_ = lightness + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = lightness - 0.105_561_35 * a - 0.063_854_17 * b;
    let s_ = lightness - 0.089_484_18 * a - 1.291_485_5 * b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let [r, g, b] = [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
    .map(|channel| {
        let clamped = channel.clamp(0.0, 1.0);
        if clamped <= 0.003_130_8 {
            clamped * 12.92
        } else {
            1.055 * clamped.powf(1.0 / 2.4) - 0.055
        }
    });
    Rgba::new(r, g, b, 1.)
}
