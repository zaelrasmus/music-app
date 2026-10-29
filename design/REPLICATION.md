# Replication log

The lab is for freedom: design what looks right, even when it is hard to
rebuild natively. This log keeps that cost visible. **One row per non-trivial
effect** you design (blur, a transform, an unusual gradient, a custom
transition...), written when you design it, not later:

- **gpui-ce**: how the desktop app builds it: existing API, or a patch needed.
- **Compose**: how the Android app builds it: existing API, a library, or
  custom drawing. "to check" when nobody has verified it yet.
- **Fallback**: what ships if the real thing is too costly, if anything.
- **Status**: `proven` (built and seen in a prototype), `known` (documented
  API, not built yet), `to check`, or `open` (no plan yet).

gpui-ce facts below come from the gpui-ce 0.3.0 prototype
(`odd/tasks/gpui-ce-prototype.md`, Log L4-L9 and Results).

| Effect | gpui-ce | Compose | Fallback | Status |
| --- | --- | --- | --- | --- |
| Backdrop blur (frosted panel over content) | Exists: `backdrop_blur`. Opacity < 1 on the element disables the blur for the whole fade (`style.rs:1002`, `:1055`), so never fade a frosted surface: animate blur radius and tint instead, fade the content separately. | `Modifier.blur` blurs the element itself, not what is behind it, and only on API 31+. Real backdrop blur needs the Haze library (to check: version, cost, behaviour below API 31). | Opaque or tinted surface (the prototype's default player bar is opaque). | gpui-ce: proven. Compose: to check |
| Frosted surfaces on Android | n/a | System blur only on Android 12+ (API 31); the app's minSdk is 26. Haze or a blurred snapshot of the content behind (to check). | Translucent tint on API 26-30; blur from API 31. | to check |
| Hover colour transitions | `.transitions()` on the element; proven on list rows. Unset opacity transitions from 0.0 (`style_transitions.rs:369`), so a newly mounted element cannot fade in with `.transitions()` alone. | `animateColorAsState` driven by the interaction source. No hover on a phone: use pressed state instead. | Instant colour change. | gpui-ce: proven (motion not captured in stills). Compose: known |
| Scale on hover / press (e.g. `hover:scale-105`) | No paint-only transform. Prototype: size transition inside a fixed slot; circle and glyph resize separately, not as one image (needs a live look). Alternative: port Sonora's `layer_scale` (patch). | `graphicsLayer { scaleX; scaleY }` with `animateFloatAsState`; press, not hover, on a phone. | Colour or opacity change instead of scale. | gpui-ce: proven (size transition), patch open. Compose: known |
| Blur radius animation | Manual `with_animation` on the radius; `backdrop_filter` is not transitionable (`gpui_ce_macros styles.rs:320-450`). | `Modifier.blur(animatedDp)` on API 31+ (to check: cost per frame). | Cross-fade between a sharp and a blurred state. | gpui-ce: proven. Compose: to check |
| oklch gradients | Gradient stops are sRGB `Hsla`: in-gamut colours match within a few units per channel, out-of-gamut oklch colours shift (up to ~50 per channel in the prototype covers). | `Brush.linearGradient` with sRGB `Color`; interpolation in other colour spaces to check. | Keep gradient colours inside sRGB; interpolate extra stops in oklch by hand. | gpui-ce: proven. Compose: to check |
| Icons | SVG assets needed: Windows renders several media glyphs as colour emoji or missing boxes. | Vector drawables (lucide SVGs converted), or a lucide Compose port (to check). | Export lucide SVGs at build time for both. | gpui-ce: proven (glyphs unreliable). Compose: to check |
| Mica window material (wallpaper blurred and tinted behind the window) | Exists: `WindowBackgroundAppearance::MicaBackdrop` / `MicaAltBackdrop` (`platform.rs:4067`), the DWM system backdrop on Windows 11 (`gpui_ce_windows window.rs:980-986`). The system sets tint and blur, so the lab's sliders are an approximation. Screens must paint a transparent root. | n/a: no desktop window material on Android (see "Frosted surfaces on Android"). | Opaque with the theme background (Windows 10, macOS). | gpui-ce: known. Compose: n/a |
| Acrylic window material (blurs whatever is behind, other windows included) | Exists: `WindowBackgroundAppearance::Blurred`: Windows accent state 4 (`gpui_ce_windows window.rs:977`), macOS vibrancy, Linux compositor-dependent. In-app tint drawn by the app. | n/a | Mica, a strong tint over `Transparent`, or Opaque. | gpui-ce: known |
| Custom title bar (controls over the content, 36px reserved) | `TitlebarOptions { appears_transparent: true }` (`platform.rs:3985`) and `.window_control_area(WindowControlArea::{Drag, Min, Max, Close})` (`window.rs:1023`, `div.rs:1664`) so the OS keeps snap layouts and hit testing; `start_window_move` (`platform.rs:1673`). Linux: `WindowDecorations::Client`. | n/a: reserve the status-bar inset instead. | System title bar. | gpui-ce: known |
| Windows 11 / macOS title bar looks | The system draws them when `appears_transparent` is false. Look-alike buttons need SVG glyphs (see Icons). | n/a | System title bar. | gpui-ce: known |
| Floating extra window pinned on top (mini player) | `WindowKind::Floating` (above its parent) or `WindowKind::PopUp` (`WS_EX_TOPMOST`, `gpui_ce_windows window.rs:491`). | Picture-in-picture or the media notification instead of a window (to check). | Normal window. | gpui-ce: known. Compose: to check |
| Edge-to-edge (content under the system bars) | n/a | `enableEdgeToEdge()` in `onCreate`; enforced on API 35+. | none | Compose: known |
| Safe-area padding (`--safe-*`) | n/a | `Modifier.windowInsetsPadding(WindowInsets.safeDrawing)`, or `systemBars` / `displayCutout` per side with `.only(WindowInsetsSides.Top)`. | Fixed dp padding. | Compose: known |
| Status-bar icon colour | n/a | `enableEdgeToEdge(SystemBarStyle.auto/light/dark)` or `isAppearanceLightStatusBars`. | none | Compose: known |
| 3-button navigation scrim | n/a | Default of `SystemBarStyle.auto`; `window.isNavigationBarContrastEnforced`. | Transparent. | Compose: known |
| Landscape cutout inset | n/a | `WindowInsets.displayCutout` (part of `safeDrawing`); manifest `layoutInDisplayCutoutMode`. | Letterbox. | Compose: known |
| Now-playing sheet slides up (`duration-slow` `ease-emphasized`; closes `duration-base` `ease-accelerate`) | n/a (phone only) | `AnimatedVisibility(slideInVertically { it })` or a NavHost transition with `tween(320, CubicBezierEasing(0.05, 0.7, 0.1, 1))`. | Instant switch (today's navigation). | Compose: known |
| Hover play overlay on the row cover; duration and menu dots sharing one slot | Reveal with colour alpha, not opacity (prototype `theme::hidden`, `duration_slot`): opacity < 1 costs an offscreen group per row (`window.rs:5353-5383`). | No hover on a phone; pressed state if wanted. | Instant, or the menu always visible. | gpui-ce: proven. Compose: n/a |
| Playing bars (three bouncing bars, frozen when paused) | `with_animation` on bar heights (to check); the prototype draws a still version. | `rememberInfiniteTransition` on heights. | Static bars. | to check |
| Seek bar thickens and shows its handle on hover (`duration-control`) | Height and alpha transitions (to check). | Custom `Slider` track and thumb; press, not hover. | Fixed bar with handle. | to check |
