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
