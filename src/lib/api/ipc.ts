import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { EventPayloads } from "$lib/bindings/events";

/**
 * The one place the frontend talks to the core.
 *
 * Everything else goes through the typed functions beside this file, which
 * name each command once and take the generated types for what it carries.
 * A test in the Rust workspace (`tests/frontend_boundary.rs`) keeps it that
 * way: no other file may import `invoke` or `listen`, and every command named
 * here must be one the app registers -- so a rename on the Rust side fails a
 * build, not a click.
 */
export function call<T = void>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}

/**
 * Subscribes to one of the core's events, with its payload typed from the
 * generated event contract. A wrong name or a wrong payload type is a type
 * error rather than a listener that never fires.
 */
export function on<K extends keyof EventPayloads>(
  event: K,
  handler: (payload: EventPayloads[K]) => void,
): Promise<UnlistenFn> {
  return listen<EventPayloads[K]>(event, (e) => handler(e.payload));
}

export type { UnlistenFn };
