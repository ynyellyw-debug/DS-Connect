import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen, type EventCallback, type UnlistenFn } from "@tauri-apps/api/event";
import type { ProfileStoreSnapshot, StickConfig, TriggerConfig } from "../types";
import { createPreviewBootstrap, evalPreviewCurve } from "./previewFallback";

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
  const p = ensurePreview();
  switch (cmd) {
    case "get_profile_store":
      return p.store as unknown as T;
    case "list_presets":
      return p.presets as unknown as T;
    case "list_gyro_presets":
      return p.gyroPresets as unknown as T;
    case "list_analog_modules":
      return p.modulePresets as unknown as T;
    case "list_trigger_modules":
      return p.triggerPresets as unknown as T;
    case "list_switch_modules":
      return p.switchPresets as unknown as T;
    case "get_telemetry_snapshot":
      return p.telemetry as unknown as T;
    case "get_usb_polling_status":
      return {
        driver_file_exists: false,
        service_installed: false,
        service_start_type: null,
        service_running: false,
        process_elevated: false,
        patch_usb_port: null,
        patch_usb_xhci: null,
        supported_rates_hz: [0, 250, 500, 1000, 2000, 4000, 8000],
        devices: [],
        active_instance_id: null,
      } as unknown as T;
    case "sample_curve": {
      const cfg = (args?.config as StickConfig | undefined);
      const steps = Number(args?.steps ?? 101);
      return (cfg ? evalPreviewCurve(cfg.curve_mode, cfg.control_points, steps) : p.curveSamples) as unknown as T;
    }
    case "sample_trigger_curve": {
      const cfg = (args?.config as TriggerConfig | undefined);
      const steps = Number(args?.steps ?? 101);
      return (cfg ? evalPreviewCurve(cfg.curve_mode, cfg.control_points, steps) : p.curveSamples) as unknown as T;
    }
    case "switch_profile": {
      const idx = Number(args?.index ?? 0);
      p.store.active_index = Math.max(0, Math.min(p.store.profiles.length - 1, idx));
      return { ...p.store } as unknown as T;
    }
    case "create_profile": {
      const base = p.store.profiles[p.store.active_index] ?? p.store.profiles[0];
      const clone = JSON.parse(JSON.stringify(base));
      clone.name = String(args?.name ?? "Custom Profile");
      p.store.profiles.push(clone);
      p.store.active_index = p.store.profiles.length - 1;
      return { ...p.store } as unknown as T;
    }
    case "rename_profile": {
      const idx = Number(args?.index ?? p.store.active_index);
      if (p.store.profiles[idx]) p.store.profiles[idx].name = String(args?.name ?? p.store.profiles[idx].name);
      return { ...p.store } as unknown as T;
    }
    case "delete_profile": {
      const idx = Number(args?.index ?? p.store.active_index);
      if (p.store.profiles.length > 1) {
        p.store.profiles.splice(idx, 1);
        p.store.active_index = Math.max(0, Math.min(p.store.profiles.length - 1, p.store.active_index));
      }
      return { ...p.store } as unknown as T;
    }
    case "set_simulated_trigger": {
      const side = String(args?.side ?? "right");
      const raw = Math.max(0, Math.min(255, Number(args?.rawTrigger ?? 0)));
      const norm = raw / 255;
      if (side === "left") {
        p.telemetry.raw_l2 = raw;
        p.telemetry.left_trigger_out = { raw_norm: norm, out_norm: norm > 0.1 ? 1 : 0, out_u8: norm > 0.1 ? 255 : 0, actuated: norm > 0.1 };
      } else {
        p.telemetry.raw_r2 = raw;
        p.telemetry.right_trigger_out = { raw_norm: norm, out_norm: norm > 0.1 ? 1 : 0, out_u8: norm > 0.1 ? 255 : 0, actuated: norm > 0.1 };
      }
      return undefined as unknown as T;
    }
    default:
      return undefined as unknown as T;
  }
}

export async function listen<T>(event: string, handler: EventCallback<T>): Promise<UnlistenFn> {
  if (isTauriRuntime()) {
    return tauriListen<T>(event, handler);
  }
  return () => {};
}

export type { ProfileStoreSnapshot };
