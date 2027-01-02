import type { MessageKey } from "./i18n/locales/en.ts";

export type ThemeId =
  | "obsidian-studio"
  | "braun-atelier"
  | "nordic-pane"
  | "instrument-mono"
  | "paper-swiss"
  | "persona5"
  | "persona3"
  | "nier-yorha"
  | "evangelion-magi"
  | "zzz-hdd";

export type LayoutMode = "console" | "floating" | "compact" | "topbar";
export type SurfaceMode = "matte" | "elevated" | "glass";
export type RadiusMode = "sharp" | "precision" | "soft";
export type MotionMode = "smooth" | "snappy" | "reduced";
export type TypoVoice = "sans" | "mono";
export type TypographyVoiceMode = "auto" | TypoVoice;

export interface DesignPreferences {
  themeId: ThemeId;
  layout: LayoutMode;
  surface: SurfaceMode;
  radius: RadiusMode;
  motion: MotionMode;
  typographyVoice: TypographyVoiceMode;
  customAccent: string | null;
}

export interface ThemeConcept {
  id: ThemeId;
  name: string;
  tagline: string;
  architectureNote: string;
  taglineKey?: MessageKey;
  archKey?: MessageKey;
  colorScheme: "dark" | "light";
  typoVoice: TypoVoice;
  recommended: {
    layout: LayoutMode;
    surface: SurfaceMode;
    radius: RadiusMode;
  };
  tokens: {
    chassis: string;
    chassisFx: string;
    chassisFxSize: string;
    chassisFxRepeat: string;
    benchFx: string;
    benchFxSize: string;
    benchFxRepeat: string;
    logoFilter: string;
    panel: string;
    panel2: string;
    well: string;
    line: string;
    lineHi: string;
    text: string;
    text2: string;
    muted: string;
    inkDark: string;
    solidLight: string;
    coral: string;
    ice: string;
    ok: string;
    warn: string;
    sliderTrack: string;
    sliderFill: string;
    scopeBg: string;
    scopeDish: string;
    scopeInk: string;
    scopeGrid: string;
    scopeDash: string;
    scopeRing: string;
    cardShadow: string;
  };
}

export const STORAGE_KEY = "ds5_connect_design_prefs_v2";
const LEGACY_STORAGE_KEY = "ds5_connect_design_prefs_v1";

export const DEFAULT_DESIGN_PREFS: DesignPreferences = {
  themeId: "obsidian-studio",
  layout: "topbar",
  surface: "matte",
  radius: "precision",
  motion: "smooth",
  typographyVoice: "auto",
  customAccent: null,
};

export const THEME_CONCEPTS: ThemeConcept[] = [
  {
    id: "obsidian-studio",
    name: "Obsidian Studio",
    tagline: "Graphite studio surface, crisp white primary ink, subtle crimson trace",
    architectureNote: "Topbar workstation, pure graphite",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "matte", radius: "precision" },
    tokens: {
      chassis: "#090a0c",
      chassisFx: "linear-gradient(180deg, #111318 0%, #090a0c 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "none",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "none",
      panel: "#121318",
      panel2: "#1c1e25",
      well: "#0d0e12",
      line: "rgba(244, 244, 246, 0.08)",
      lineHi: "rgba(244, 244, 246, 0.18)",
      text: "#f4f4f6",
      text2: "#a8aebc",
      muted: "#7e8596",
      inkDark: "#090a0c",
      solidLight: "#f4f4f6",
      coral: "#e5484d",
      ice: "#5b9bd5",
      ok: "#38b27a",
      warn: "#d99326",
      sliderTrack: "rgba(244, 244, 246, 0.12)",
      sliderFill: "#949aa8",
      scopeBg: "#0a0b0e",
      scopeDish: "#111317",
      scopeInk: "#f4f4f6",
      scopeGrid: "rgba(244, 244, 246, 0.06)",
      scopeDash: "rgba(244, 244, 246, 0.18)",
      scopeRing: "rgba(244, 244, 246, 0.24)",
      cardShadow: "none",
    },
  },
  {
    id: "braun-atelier",
    name: "Braun Atelier",
    tagline: "Warm stone aluminum chassis contrasted with dark recessed OLED scopes",
    architectureNote: "Floating topbar, warm tactile",
    colorScheme: "light",
    typoVoice: "sans",
    recommended: { layout: "floating", surface: "elevated", radius: "sharp" },
    tokens: {
      chassis: "#e2ded4",
      chassisFx: "linear-gradient(165deg, #ebe7de 0%, #dbd6ca 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "none",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "invert(0.91) sepia(0.22) saturate(1.55) hue-rotate(-8deg) contrast(1.18)",
      panel: "#f6f4ee",
      panel2: "#e3dfd5",
      well: "#edeae1",
      line: "rgba(24, 22, 20, 0.09)",
      lineHi: "rgba(24, 22, 20, 0.20)",
      text: "#191816",
      text2: "#434039",
      muted: "#656159",
      inkDark: "#f6f4ee",
      solidLight: "#191816",
      coral: "#d94826",
      ice: "#2563eb",
      ok: "#16a34a",
      warn: "#d97706",
      sliderTrack: "rgba(24, 22, 20, 0.14)",
      sliderFill: "#5a564e",
      scopeBg: "#111316",
      scopeDish: "#17191d",
      scopeInk: "#f1f0eb",
      scopeGrid: "rgba(255, 255, 255, 0.07)",
      scopeDash: "rgba(255, 255, 255, 0.20)",
      scopeRing: "rgba(255, 255, 255, 0.26)",
      cardShadow: "0 1px 3px rgba(24, 22, 20, 0.06), 0 10px 28px rgba(24, 22, 20, 0.05)",
    },
  },
  {
    id: "nordic-pane",
    name: "Arctic Topbar",
    tagline: "Horizontal top-bar navigation with translucent ink surfaces and sky trace",
    architectureNote: "Topbar glass, slate ink",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "glass", radius: "soft" },
    tokens: {
      chassis: "#080c14",
      chassisFx: "linear-gradient(155deg, #101b2d 0%, #0b121e 52%, #070b12 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "none",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "none",
      panel: "rgba(16, 24, 38, 0.78)",
      panel2: "rgba(26, 37, 56, 0.88)",
      well: "rgba(9, 14, 23, 0.68)",
      line: "rgba(226, 232, 240, 0.09)",
      lineHi: "rgba(148, 163, 184, 0.26)",
      text: "#eef2f8",
      text2: "#b8c2d4",
      muted: "#8490a6",
      inkDark: "#080c14",
      solidLight: "#e2e8f0",
      coral: "#3b9cd4",
      ice: "#4fa89e",
      ok: "#38b27a",
      warn: "#d99326",
      sliderTrack: "rgba(238, 242, 248, 0.14)",
      sliderFill: "#8ea4bf",
      scopeBg: "#06090f",
      scopeDish: "#0c121d",
      scopeInk: "#eef2f8",
      scopeGrid: "rgba(238, 242, 248, 0.07)",
      scopeDash: "rgba(125, 211, 252, 0.22)",
      scopeRing: "rgba(238, 242, 248, 0.25)",
      cardShadow: "0 12px 32px rgba(2, 6, 16, 0.38)",
    },
  },
  {
    id: "instrument-mono",
    name: "Instrument Mono",
    tagline: "High-density aerospace rack with pure obsidian ground & warm amber lead",
    architectureNote: "Compact topbar, monospace accent",
    colorScheme: "dark",
    typoVoice: "mono",
    recommended: { layout: "compact", surface: "matte", radius: "sharp" },
    tokens: {
      chassis: "#040507",
      chassisFx: "linear-gradient(180deg, #090b0f 0%, #030406 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "none",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "none",
      panel: "#0b0d11",
      panel2: "#151820",
      well: "#06070a",
      line: "rgba(226, 232, 240, 0.085)",
      lineHi: "rgba(217, 147, 38, 0.26)",
      text: "#e9eef5",
      text2: "#aeb8c7",
      muted: "#7e8796",
      inkDark: "#060709",
      solidLight: "#e9eef5",
      coral: "#d99326",
      ice: "#38b27a",
      ok: "#38b27a",
      warn: "#e5484d",
      sliderTrack: "rgba(226, 232, 240, 0.12)",
      sliderFill: "#8e98a8",
      scopeBg: "#040507",
      scopeDish: "#0a0c10",
      scopeInk: "#e9eef5",
      scopeGrid: "rgba(226, 232, 240, 0.06)",
      scopeDash: "rgba(217, 147, 38, 0.22)",
      scopeRing: "rgba(226, 232, 240, 0.24)",
      cardShadow: "none",
    },
  },
  {
    id: "paper-swiss",
    name: "Swiss Paper",
    tagline: "Crisp drafting sheets with ink curves on light calibrated grid canvas",
    architectureNote: "Floating topbar, light scope",
    colorScheme: "light",
    typoVoice: "sans",
    recommended: { layout: "floating", surface: "elevated", radius: "soft" },
    tokens: {
      chassis: "#e6ebf3",
      chassisFx: "linear-gradient(165deg, #eef2f8 0%, #dde4f0 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "none",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "invert(0.92) hue-rotate(196deg) saturate(1.55) brightness(0.96) contrast(1.16)",
      panel: "#ffffff",
      panel2: "#e8edf5",
      well: "#f4f7fb",
      line: "rgba(15, 23, 42, 0.085)",
      lineHi: "rgba(15, 23, 42, 0.18)",
      text: "#0f172a",
      text2: "#334155",
      muted: "#64748b",
      inkDark: "#ffffff",
      solidLight: "#0f172a",
      coral: "#2563eb",
      ice: "#e5484d",
      ok: "#16a34a",
      warn: "#d97706",
      sliderTrack: "rgba(15, 23, 42, 0.12)",
      sliderFill: "#64748b",
      scopeBg: "#fafbfd",
      scopeDish: "#ffffff",
      scopeInk: "#0f172a",
      scopeGrid: "rgba(15, 23, 42, 0.065)",
      scopeDash: "rgba(37, 99, 235, 0.24)",
      scopeRing: "rgba(15, 23, 42, 0.22)",
      cardShadow: "0 1px 3px rgba(15, 23, 42, 0.05), 0 10px 28px rgba(15, 23, 42, 0.05)",
    },
  },
  {
    id: "persona5",
    name: "Persona 5",
    tagline: "Stark ink obsidian, phantom crimson slashes, inverted CONFIG plates",
    architectureNote: "Extreme Zine topbar, paper-cut collage",
    taglineKey: "studio.concept.persona5.tagline",
    archKey: "studio.concept.persona5.arch",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "elevated", radius: "sharp" },
    tokens: {
      chassis: "#0a0a0c",
      chassisFx:
        "radial-gradient(rgba(230, 0, 18, 0.22) 1.3px, transparent 1.3px), linear-gradient(124deg, transparent 0%, transparent 64%, rgba(230, 0, 18, 0.14) 64%, rgba(230, 0, 18, 0.14) 68%, transparent 68%, #0a0a0c 100%)",
      chassisFxSize: "10px 10px, 100% 100%",
      chassisFxRepeat: "repeat, no-repeat",
      benchFx: "radial-gradient(rgba(255, 255, 255, 0.045) 1px, transparent 1px)",
      benchFxSize: "12px 12px",
      benchFxRepeat: "repeat",
      logoFilter: "contrast(1.18) drop-shadow(2px 2px 0 #e60012)",
      panel: "#111115",
      panel2: "#18181f",
      well: "#070709",
      line: "rgba(255, 255, 255, 0.22)",
      lineHi: "rgba(230, 0, 18, 0.85)",
      text: "#ffffff",
      text2: "#d8dce6",
      muted: "#a1a8b8",
      inkDark: "#0a0a0c",
      solidLight: "#ffffff",
      coral: "#e60012",
      ice: "#38bdf8",
      ok: "#ffe600",
      warn: "#ff5a1f",
      sliderTrack: "rgba(255, 255, 255, 0.22)",
      sliderFill: "#e60012",
      scopeBg: "#070709",
      scopeDish: "#0c0c10",
      scopeInk: "#ffffff",
      scopeGrid: "rgba(255, 255, 255, 0.10)",
      scopeDash: "rgba(230, 0, 18, 0.45)",
      scopeRing: "rgba(255, 255, 255, 0.34)",
      cardShadow: "4px 4px 0 #000000",
    },
  },
  {
    id: "persona3",
    name: "Persona 3",
    tagline: "Deep abyss navy, electric cyan refraction, P3 Reload CONFIG plates",
    architectureNote: "Hydro-kinetic shard topbar, midnight abyss",
    taglineKey: "studio.concept.persona3.tagline",
    archKey: "studio.concept.persona3.arch",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "elevated", radius: "sharp" },
    tokens: {
      chassis: "#061124",
      chassisFx:
        "linear-gradient(128deg, rgba(0, 229, 255, 0.14) 0%, rgba(0, 102, 204, 0.10) 26%, transparent 26.2%, transparent 66%, rgba(0, 229, 255, 0.08) 66%, rgba(0, 229, 255, 0.08) 72%, transparent 72%), radial-gradient(rgba(125, 211, 252, 0.09) 1px, transparent 1px), linear-gradient(170deg, #091d3e 0%, #061124 58%, #030914 100%)",
      chassisFxSize: "100% 100%, 14px 14px, 100% 100%",
      chassisFxRepeat: "no-repeat, repeat, no-repeat",
      benchFx: "radial-gradient(rgba(0, 229, 255, 0.045) 1px, transparent 1px)",
      benchFxSize: "16px 16px",
      benchFxRepeat: "repeat",
      logoFilter: "drop-shadow(1px 1px 0 #00e5ff)",
      panel: "#0b1b36",
      panel2: "#10284d",
      well: "#040c1b",
      line: "rgba(125, 211, 252, 0.24)",
      lineHi: "rgba(0, 229, 255, 0.85)",
      text: "#ffffff",
      text2: "#cbe6ff",
      muted: "#84add6",
      inkDark: "#050d1c",
      solidLight: "#ffffff",
      coral: "#00e5ff",
      ice: "#ff477e",
      ok: "#2ce6ff",
      warn: "#f0c420",
      sliderTrack: "rgba(148, 209, 255, 0.24)",
      sliderFill: "#00e5ff",
      scopeBg: "#040c1b",
      scopeDish: "#081730",
      scopeInk: "#ffffff",
      scopeGrid: "rgba(0, 229, 255, 0.12)",
      scopeDash: "rgba(255, 71, 126, 0.45)",
      scopeRing: "rgba(148, 209, 255, 0.36)",
      cardShadow: "4px 4px 0 #004e98",
    },
  },
  {
    id: "nier-yorha",
    name: "NieR YoRHa",
    tagline: "Warm parchment beige, double-rule Bunker hairlines, OS plug-in chip plates",
    architectureNote: "YoRHa Bunker topbar, warm tactical parchment",
    taglineKey: "studio.concept.nier-yorha.tagline",
    archKey: "studio.concept.nier-yorha.arch",
    colorScheme: "light",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "elevated", radius: "sharp" },
    tokens: {
      chassis: "#d6d0b8",
      chassisFx:
        "linear-gradient(rgba(69, 66, 57, 0.055) 1px, transparent 1px), linear-gradient(90deg, rgba(69, 66, 57, 0.055) 1px, transparent 1px), linear-gradient(165deg, #dfd9c3 0%, #cfc9b0 100%)",
      chassisFxSize: "24px 24px, 24px 24px, 100% 100%",
      chassisFxRepeat: "repeat, repeat, no-repeat",
      benchFx: "radial-gradient(rgba(69, 66, 57, 0.07) 1px, transparent 1px)",
      benchFxSize: "16px 16px",
      benchFxRepeat: "repeat",
      logoFilter: "invert(0.91) sepia(0.24) saturate(1.45) hue-rotate(-6deg) contrast(1.18)",
      panel: "#ebe6d3",
      panel2: "#c8c2aa",
      well: "#dfd9c3",
      line: "rgba(69, 66, 57, 0.24)",
      lineHi: "rgba(69, 66, 57, 0.72)",
      text: "#35332d",
      text2: "#4d493f",
      muted: "#5c574b",
      inkDark: "#f4f1ea",
      solidLight: "#454239",
      coral: "#9e3b25",
      ice: "#225c6e",
      ok: "#2f6f3e",
      warn: "#9e4a12",
      sliderTrack: "rgba(69, 66, 57, 0.24)",
      sliderFill: "#454239",
      scopeBg: "#e3dec8",
      scopeDish: "#dad4bc",
      scopeInk: "#35332d",
      scopeGrid: "rgba(53, 51, 45, 0.14)",
      scopeDash: "rgba(158, 59, 37, 0.48)",
      scopeRing: "rgba(53, 51, 45, 0.36)",
      cardShadow: "3px 3px 0 rgba(69, 66, 57, 0.28)",
    },
  },
  {
    id: "evangelion-magi",
    name: "NERV MAGI",
    tagline: "Emergency crimson hazard bars, tactical amber corner locks, phosphor green traces",
    architectureNote: "NERV MAGI Emergency topbar, CRT hex void",
    taglineKey: "studio.concept.evangelion-magi.tagline",
    archKey: "studio.concept.evangelion-magi.arch",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "elevated", radius: "sharp" },
    tokens: {
      chassis: "#090304",
      chassisFx:
        "radial-gradient(circle at 50% 18%, rgba(230, 0, 18, 0.14) 0%, transparent 56%), linear-gradient(172deg, #130406 0%, #090304 65%, #050202 100%)",
      chassisFxSize: "100% 100%, 100% 100%",
      chassisFxRepeat: "no-repeat, no-repeat",
      benchFx: "radial-gradient(rgba(255, 140, 0, 0.055) 1px, transparent 1px)",
      benchFxSize: "16px 16px",
      benchFxRepeat: "repeat",
      logoFilter: "sepia(1) saturate(4.2) hue-rotate(-14deg) brightness(1.06) drop-shadow(1px 1px 0 #e60012)",
      panel: "#120607",
      panel2: "#1c090b",
      well: "#070203",
      line: "rgba(255, 140, 0, 0.24)",
      lineHi: "rgba(230, 0, 18, 0.85)",
      text: "#ffe8d1",
      text2: "#ff9d3b",
      muted: "#d28f76",
      inkDark: "#090304",
      solidLight: "#ff9d3b",
      coral: "#ff424e",
      ice: "#39ff6a",
      ok: "#39ff6a",
      warn: "#ffcc00",
      sliderTrack: "rgba(255, 140, 0, 0.24)",
      sliderFill: "#e60012",
      scopeBg: "#060203",
      scopeDish: "#0a0304",
      scopeInk: "#ffe8d1",
      scopeGrid: "rgba(255, 140, 0, 0.12)",
      scopeDash: "rgba(255, 46, 61, 0.52)",
      scopeRing: "rgba(57, 255, 106, 0.34)",
      cardShadow: "0 0 0 1px rgba(255, 140, 0, 0.18), 4px 4px 0 #1a0204",
    },
  },
  {
    id: "zzz-hdd",
    name: "ZZZ Phaethon",
    tagline: "Molded matte bezels, acid volt lime pills, safety orange VHS cassette bays",
    architectureNote: "Phaethon HDD topbar, cassette CRT deck",
    taglineKey: "studio.concept.zzz-hdd.tagline",
    archKey: "studio.concept.zzz-hdd.arch",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "elevated", radius: "soft" },
    tokens: {
      chassis: "#121215",
      chassisFx:
        "repeating-linear-gradient(0deg, rgba(255, 255, 255, 0.022) 0 1px, transparent 1px 3px), radial-gradient(rgba(200, 255, 0, 0.04) 1px, transparent 1px), radial-gradient(circle at 50% 0%, rgba(255, 123, 28, 0.08) 0%, transparent 58%), linear-gradient(180deg, #17171c 0%, #101014 100%)",
      chassisFxSize: "100% 3px, 18px 18px, 100% 100%, 100% 100%",
      chassisFxRepeat: "repeat-y, repeat, no-repeat, no-repeat",
      benchFx: "radial-gradient(rgba(255, 255, 255, 0.038) 1px, transparent 1px)",
      benchFxSize: "14px 14px",
      benchFxRepeat: "repeat",
      logoFilter: "brightness(1.08) contrast(1.12) drop-shadow(1px 1px 0 #c8ff00)",
      panel: "#17171b",
      panel2: "#212127",
      well: "#0c0d10",
      line: "rgba(255, 255, 255, 0.14)",
      lineHi: "rgba(200, 255, 0, 0.72)",
      text: "#f3f4f6",
      text2: "#d4d6dc",
      muted: "#a6aab7",
      inkDark: "#101013",
      solidLight: "#c8ff00",
      coral: "#ff7b1c",
      ice: "#c8ff00",
      ok: "#c8ff00",
      warn: "#ffb800",
      sliderTrack: "rgba(255, 255, 255, 0.14)",
      sliderFill: "#c8ff00",
      scopeBg: "#0b0c0f",
      scopeDish: "#0e0f13",
      scopeInk: "#f3f4f6",
      scopeGrid: "rgba(255, 255, 255, 0.08)",
      scopeDash: "rgba(255, 123, 28, 0.56)",
      scopeRing: "rgba(200, 255, 0, 0.42)",
      cardShadow: "0 1px 0 rgba(255, 255, 255, 0.06), 3px 3px 0 #09090b",
    },
  },
];

const LEGACY_THEME_MAP: Record<string, ThemeId> = {
  "carbon-edge": "obsidian-studio",
  "braun-silver": "braun-atelier",
  "nordic-frost": "nordic-pane",
  "night-telemetry": "nordic-pane",
  "oled-studio": "instrument-mono",
  "phantom-crimson": "instrument-mono",
  "matcha-atelier": "obsidian-studio",
  "clean-daylight": "paper-swiss",
};

export const ACCENT_SWATCHES: Array<{ label: string; hex: string }> = [
  { label: "Concept default", hex: "" },
  { label: "Studio crimson", hex: "#e5484d" },
  { label: "Vermilion orange", hex: "#d94826" },
  { label: "Slate blue", hex: "#3b9cd4" },
  { label: "Studio amber", hex: "#d99326" },
  { label: "Signal emerald", hex: "#38b27a" },
  { label: "Drafting cobalt", hex: "#2563eb" },
];

export function findThemeConcept(id: ThemeId): ThemeConcept {
  return THEME_CONCEPTS.find((t) => t.id === id) ?? THEME_CONCEPTS[0];
}

export function hexToRgba(hex: string, alpha: number): string | null {
  const clean = hex.trim().replace(/^#/, "");
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return null;
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

export function loadDesignPrefs(): DesignPreferences {
  try {
    const raw =
      window.localStorage.getItem(STORAGE_KEY) ?? window.localStorage.getItem(LEGACY_STORAGE_KEY);
    if (!raw) return { ...DEFAULT_DESIGN_PREFS };
    const parsed = JSON.parse(raw) as Partial<DesignPreferences & { themeId: string }>;
    const mappedTheme = parsed.themeId ? LEGACY_THEME_MAP[parsed.themeId] ?? parsed.themeId : "";
    const validTheme = THEME_CONCEPTS.some((t) => t.id === mappedTheme)
      ? (mappedTheme as ThemeId)
      : DEFAULT_DESIGN_PREFS.themeId;
    const validLayout =
      parsed.layout === "console" ||
      parsed.layout === "floating" ||
      parsed.layout === "compact" ||
      parsed.layout === "topbar"
        ? parsed.layout
        : DEFAULT_DESIGN_PREFS.layout;
    const validSurface =
      parsed.surface === "matte" || parsed.surface === "elevated" || parsed.surface === "glass"
        ? parsed.surface
        : DEFAULT_DESIGN_PREFS.surface;
    const validRadius =
      parsed.radius === "sharp" || parsed.radius === "precision" || parsed.radius === "soft"
        ? parsed.radius
        : DEFAULT_DESIGN_PREFS.radius;
    const validMotion =
      parsed.motion === "smooth" || parsed.motion === "snappy" || parsed.motion === "reduced"
        ? parsed.motion
        : DEFAULT_DESIGN_PREFS.motion;
    const validTypo =
      parsed.typographyVoice === "auto" ||
      parsed.typographyVoice === "sans" ||
      parsed.typographyVoice === "mono"
        ? parsed.typographyVoice
        : DEFAULT_DESIGN_PREFS.typographyVoice;
    const customAccent =
      typeof parsed.customAccent === "string" && /^#[0-9a-fA-F]{6}$/.test(parsed.customAccent)
        ? parsed.customAccent
        : null;
    return {
      themeId: validTheme,
      layout: validLayout,
      surface: validSurface,
      radius: validRadius,
      motion: validMotion,
      typographyVoice: validTypo,
      customAccent,
    };
  } catch {
    return { ...DEFAULT_DESIGN_PREFS };
  }
}

export function saveDesignPrefs(prefs: DesignPreferences): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    // Ignore storage quota failures cleanly.
  }
}

export function applyDesignPrefsToRoot(prefs: DesignPreferences): void {
  const root = document.documentElement;
  const concept = findThemeConcept(prefs.themeId);
  const t = concept.tokens;
  const activeAccent = prefs.customAccent && hexToRgba(prefs.customAccent, 1) ? prefs.customAccent : t.coral;

  const effectiveTypo =
    prefs.typographyVoice === "auto" || !prefs.typographyVoice
      ? concept.typoVoice
      : prefs.typographyVoice;

  root.dataset.theme = concept.id;
  root.dataset.scheme = concept.colorScheme;
  root.dataset.layout = prefs.layout;
  root.dataset.surface = prefs.surface;
  root.dataset.radius = prefs.radius;
  root.dataset.motion = prefs.motion;
  root.dataset.typo = effectiveTypo;
  root.style.colorScheme = concept.colorScheme;

  root.style.setProperty("--chassis", t.chassis);
  root.style.setProperty("--chassis-fx", t.chassisFx);
  root.style.setProperty("--chassis-fx-size", t.chassisFxSize);
  root.style.setProperty("--chassis-fx-repeat", t.chassisFxRepeat);
  root.style.setProperty("--bench-fx", t.benchFx);
  root.style.setProperty("--bench-fx-size", t.benchFxSize);
  root.style.setProperty("--bench-fx-repeat", t.benchFxRepeat);
  root.style.setProperty("--logo-filter", t.logoFilter);
  root.style.setProperty("--panel", t.panel);
  root.style.setProperty("--panel-2", t.panel2);
  root.style.setProperty("--well", t.well);
  root.style.setProperty("--bg", t.chassis);
  root.style.setProperty("--line", t.line);
  root.style.setProperty("--line-hi", t.lineHi);
  root.style.setProperty("--border", t.line);
  root.style.setProperty("--text", t.text);
  root.style.setProperty("--text-2", t.text2);
  root.style.setProperty("--muted", t.muted);
  root.style.setProperty("--ink-dark", t.inkDark);
  root.style.setProperty("--solid-light", t.solidLight);
  root.style.setProperty("--coral", activeAccent);
  root.style.setProperty("--crimson", activeAccent);
  root.style.setProperty("--accent", activeAccent);
  root.style.setProperty("--accent-soft", hexToRgba(activeAccent, 0.12) ?? "rgba(252, 87, 94, 0.12)");
  root.style.setProperty("--coral-soft", hexToRgba(activeAccent, 0.11) ?? "rgba(252, 87, 94, 0.11)");
  root.style.setProperty("--coral-border", hexToRgba(activeAccent, 0.55) ?? "rgba(252, 87, 94, 0.55)");
  root.style.setProperty("--ice", t.ice);
  root.style.setProperty("--cyan", t.ice);
  root.style.setProperty("--ice-soft", hexToRgba(t.ice, 0.10) ?? "rgba(125, 211, 252, 0.10)");
  root.style.setProperty("--ice-border", hexToRgba(t.ice, 0.50) ?? "rgba(125, 211, 252, 0.50)");
  root.style.setProperty("--ok", t.ok);
  root.style.setProperty("--warn", t.warn);
  root.style.setProperty("--warn-soft", hexToRgba(t.warn, 0.10) ?? "rgba(229, 169, 60, 0.10)");
  root.style.setProperty("--warn-border", hexToRgba(t.warn, 0.42) ?? "rgba(229, 169, 60, 0.42)");
  root.style.setProperty("--slider-track", t.sliderTrack);
  root.style.setProperty("--slider-fill", t.sliderFill);
  root.style.setProperty("--scope-bg", t.scopeBg);
  root.style.setProperty("--scope-dish", t.scopeDish);
  root.style.setProperty("--scope-ink", t.scopeInk);
  root.style.setProperty("--scope-grid", t.scopeGrid);
  root.style.setProperty("--scope-dash", t.scopeDash);
  root.style.setProperty("--scope-ring", t.scopeRing);
  root.style.setProperty("--elev-shadow", prefs.surface === "matte" ? "none" : t.cardShadow);
  root.style.setProperty(
    "--bevel-hi",
    concept.colorScheme === "light" ? "rgba(255, 255, 255, 0.72)" : "rgba(255, 255, 255, 0.08)"
  );
  root.style.setProperty(
    "--toast-shadow",
    concept.colorScheme === "light" ? "0 8px 24px rgba(17, 24, 39, 0.12)" : "0 8px 24px rgba(0, 0, 0, 0.32)"
  );

  // Sync Hairline CSS variables so the isometric hardware drawing adapts cleanly to dark & light plates.
  root.style.setProperty("--hairline-plate", t.well.startsWith("rgba") ? t.chassis : t.well);
  root.style.setProperty("--hairline-hi", activeAccent);
  root.style.setProperty("--hairline-edge", t.text);
  root.style.setProperty("--hairline-mid", t.muted);
  root.style.setProperty("--hairline-lo", t.lineHi);

  const radiusMap: Record<RadiusMode, { frame: string; card: string; ctrl: string }> = {
    sharp: { frame: "6px", card: "4px", ctrl: "3px" },
    precision: { frame: "12px", card: "8px", ctrl: "6px" },
    soft: { frame: "16px", card: "12px", ctrl: "8px" },
  };
  const r = radiusMap[prefs.radius];
  root.style.setProperty("--radius-frame", r.frame);
  root.style.setProperty("--radius-card", r.card);
  root.style.setProperty("--radius-ctrl", r.ctrl);

  const motionMap: Record<MotionMode, { fast: string; panel: string }> = {
    smooth: { fast: "160ms", panel: "220ms" },
    snappy: { fast: "90ms", panel: "120ms" },
    reduced: { fast: "0ms", panel: "0ms" },
  };
  const m = motionMap[prefs.motion];
  root.style.setProperty("--dur-fast", m.fast);
  root.style.setProperty("--dur-panel", m.panel);
}
