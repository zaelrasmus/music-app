import { onDestroy } from "svelte";
import { MediaQuery } from "svelte/reactivity";

/**
 * Motion helpers for the fullscreen player: an animation-frame loop, the
 * reduced-motion preference, an idle watcher for chrome that hides, the
 * motion values, and the FLIP glide between the split layout (lyrics, queue)
 * and the centred one (visualizer).
 *
 * Ported from the design lab's direction 04 "Mix"
 * (`design/src/screens/fullscreen/shared/motion.svelte.ts`, `mix/mix.svelte.ts`).
 * The app has no motion tokens of its own, so the lab's values live here and
 * on the player's root as CSS variables (`--fs-quick`, `--fs-ease` ...).
 */

/** True when the OS asks for less motion. Reactive. */
export const reducedMotion = new MediaQuery("(prefers-reduced-motion: reduce)");

/** The lab's motion tokens, in milliseconds. */
export const DURATION = {
  control: 110,
  quick: 150,
  base: 200,
  slow: 320,
} as const;

export const EASE = {
  standard: "cubic-bezier(0.2, 0, 0, 1)",
  emphasized: "cubic-bezier(0.05, 0.7, 0.1, 1)",
} as const;

/**
 * Call `draw(now, dt)` on every animation frame while the component lives.
 * Call during component initialisation. `dt` is in seconds, capped at 0.1.
 */
export function onFrame(draw: (now: number, dt: number) => void) {
  let handle = 0;
  let last = 0;
  const loop = (now: number) => {
    const dt = last === 0 ? 1 / 60 : Math.min((now - last) / 1000, 0.1);
    last = now;
    draw(now, dt);
    handle = requestAnimationFrame(loop);
  };
  handle = requestAnimationFrame(loop);
  onDestroy(() => cancelAnimationFrame(handle));
}

/**
 * Sizes a canvas to its CSS box at the device pixel ratio and returns its 2D
 * context scaled so drawing uses CSS pixels. Call at the start of each frame;
 * it only reallocates when the box changes.
 */
export function fitCanvas(
  canvas: HTMLCanvasElement,
): { ctx: CanvasRenderingContext2D; width: number; height: number } | null {
  const ctx = canvas.getContext("2d");
  if (!ctx) return null;
  const ratio = Math.min(window.devicePixelRatio || 1, 2);
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const w = Math.max(1, Math.round(width * ratio));
  const h = Math.max(1, Math.round(height * ratio));
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
  ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
  return { ctx, width, height };
}

/**
 * `idle` turns true after `ms` without pointer movement, a key or a wheel
 * inside the player, and false on the next one. Never idle while the pointer
 * rests on an element marked `data-keep-awake`; the view itself also refuses
 * to fade while a control has keyboard focus.
 */
export class Idle {
  idle = $state(false);
  #timer: ReturnType<typeof setTimeout> | null = null;
  #ms: number;

  constructor(ms = 2600) {
    this.#ms = ms;
  }

  /** Bind to the root: `onpointermove={idle.poke}` and the like. */
  poke = (event?: Event) => {
    const target = event?.target as HTMLElement | null;
    const hold = Boolean(target?.closest?.("[data-keep-awake]"));
    this.idle = false;
    if (this.#timer !== null) clearTimeout(this.#timer);
    this.#timer = null;
    if (hold) return;
    this.#timer = setTimeout(() => (this.idle = true), this.#ms);
  };

  stop() {
    if (this.#timer !== null) clearTimeout(this.#timer);
    this.#timer = null;
    this.idle = false;
  }
}

/**
 * Classes for chrome that fades when the viewer goes idle: a slow fade out
 * (2 × slow) so it leaves quietly, a quicker one back in. Asleep, it lets the
 * pointer through; awake, it takes it back even inside a
 * `pointer-events-none` positioning wrapper.
 */
export function asleep(hidden: boolean): string {
  return hidden
    ? "pointer-events-none opacity-0 transition-opacity duration-[640ms] ease-(--fs-ease)"
    : "pointer-events-auto opacity-100 transition-opacity duration-(--fs-slow) ease-(--fs-ease)";
}

/** A CSS `cubic-bezier(...)` as a function of time, 0..1 to 0..1. */
export function cubicBezier(x1: number, y1: number, x2: number, y2: number): (x: number) => number {
  const cx = 3 * x1;
  const bx = 3 * (x2 - x1) - cx;
  const ax = 1 - cx - bx;
  const cy = 3 * y1;
  const by = 3 * (y2 - y1) - cy;
  const ay = 1 - cy - by;
  const sampleX = (t: number) => ((ax * t + bx) * t + cx) * t;
  const sampleY = (t: number) => ((ay * t + by) * t + cy) * t;
  return (x: number) => {
    if (x <= 0) return 0;
    if (x >= 1) return 1;
    // x(t) is monotonic for valid curves: bisection is exact enough and never diverges.
    let lo = 0;
    let hi = 1;
    for (let i = 0; i < 22; i++) {
      const mid = (lo + hi) / 2;
      if (sampleX(mid) < x) lo = mid;
      else hi = mid;
    }
    return sampleY((lo + hi) / 2);
  };
}

export const easeStandard = cubicBezier(0.2, 0, 0, 1);
export const easeEmphasized = cubicBezier(0.05, 0.7, 0.1, 1);

/**
 * FLIP for the layout switch. `flipSnapshot` records where every
 * `[data-flip]` element is drawn now (mid-animation included); `flipPlay`,
 * after the DOM changed, animates each one from there to its new place.
 * `data-flip="scale"` also scales (the cover, the title); `data-flip="size"`
 * animates its width too (the seek bar, whose track must not stretch);
 * anything else only moves, measured by its centre so a width change does
 * not skew it.
 */
export type FlipSnapshot = Map<HTMLElement, DOMRect>;

export function flipSnapshot(root: HTMLElement): FlipSnapshot {
  const map: FlipSnapshot = new Map();
  for (const el of root.querySelectorAll<HTMLElement>("[data-flip]")) {
    map.set(el, el.getBoundingClientRect());
  }
  return map;
}

export function flipPlay(before: FlipSnapshot, options: { duration: number; easing: string; reduced: boolean }) {
  for (const [el, from] of before) {
    if (!el.isConnected) continue;
    for (const animation of el.getAnimations()) {
      if (animation.id === "fs-flip") animation.cancel();
    }
    if (options.reduced) {
      el.animate([{ opacity: 0 }, { opacity: 1 }], {
        duration: DURATION.base,
        easing: EASE.standard,
        id: "fs-flip",
      });
      continue;
    }
    const to = el.getBoundingClientRect();
    if (to.width === 0 || to.height === 0) continue;
    const dx = from.left + from.width / 2 - (to.left + to.width / 2);
    const dy = from.top + from.height / 2 - (to.top + to.height / 2);
    const scale = el.dataset.flip === "scale" ? from.width / to.width : 1;
    const sized = el.dataset.flip === "size" && Math.abs(from.width - to.width) >= 0.5;
    if (Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5 && Math.abs(scale - 1) < 0.005 && !sized) continue;
    const first: Keyframe = { transform: `translate(${dx}px, ${dy}px) scale(${scale})` };
    const last: Keyframe = { transform: "none" };
    if (sized) {
      first.width = `${from.width}px`;
      last.width = `${to.width}px`;
    }
    el.animate([first, last], { duration: options.duration, easing: options.easing, id: "fs-flip" });
  }
}
