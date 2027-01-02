import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen, type EventCallback, type UnlistenFn } from "@tauri-apps/api/event";
import type { ProfileStoreSnapshot } from "../types";
import { createPreviewBootstrap, handlePreviewInvoke } from "./previewFallback";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

let previewState: ReturnType<typeof createPreviewBootstrap> | null = null;

function ensurePreview() {
  if (!previewState) previewState = createPreviewBootstrap();
  return previewState;
}

/**
 * Invokes Tauri IPC inside the desktop app, or returns consistent in-memory
 * preview data when inspecting the UI directly inside a plain browser.
 */
export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauriRuntime()) {
    return tauriInvoke<T>(cmd, args);
  }
  return handlePreviewInvoke(ensurePreview(), cmd, args) as T;
}

export async function listen<T>(event: string, handler: EventCallback<T>): Promise<UnlistenFn> {
  if (isTauriRuntime()) {
    return tauriListen<T>(event, handler);
  }
  return () => {};
}

export type { ProfileStoreSnapshot };
