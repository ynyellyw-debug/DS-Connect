export type ThemeId =
  | "obsidian-studio"
  | "braun-atelier"
  | "nordic-pane"
  | "instrument-mono"
  | "paper-swiss";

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
  layout: "console",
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
    tagline: "Graphite studio surface, off-white primary ink, quiet coral trace",
    architectureNote: "Docked rail, open dividers",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "console", surface: "matte", radius: "precision" },
    tokens: {
      chassis: "#090a0c",
      chassisFx: "linear-gradient(180deg, #13151a 0%, #090a0d 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "linear-gradient(180deg, rgba(255, 255, 255, 0.025) 0%, transparent 200px)",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "none",
      panel: "#121417",
      panel2: "#1b1e23",
      well: "#0b0c0f",
      line: "rgba(237, 237, 237, 0.08)",
      lineHi: "rgba(237, 237, 237, 0.16)",
      text: "#ededed",
      text2: "#b4b9c4",
      muted: "#878d98",
      inkDark: "#0b0c0e",
      solidLight: "#ededed",
      coral: "#fc575e",
      ice: "#7dd3fc",
      ok: "#4cc38a",
      warn: "#e5a93c",
      sliderTrack: "rgba(237, 237, 237, 0.12)",
      scopeBg: "#07080a",
      scopeDish: "#0f1115",
      scopeInk: "#ededed",
      scopeGrid: "rgba(237, 237, 237, 0.06)",
      scopeDash: "rgba(237, 237, 237, 0.18)",
      scopeRing: "rgba(237, 237, 237, 0.25)",
      cardShadow: "none",
    },
  },
  {
    id: "braun-atelier",
    name: "Braun Atelier",
    tagline: "Warm stone aluminum chassis contrasted with dark recessed OLED scopes",
    architectureNote: "Floating bench, warm hardware",
    colorScheme: "light",
    typoVoice: "sans",
    recommended: { layout: "floating", surface: "elevated", radius: "sharp" },
    tokens: {
      chassis: "#e2ded4",
      chassisFx: "linear-gradient(165deg, #ebe7de 0%, #dbd6ca 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "linear-gradient(180deg, rgba(255, 255, 255, 0.72) 0%, rgba(255, 255, 255, 0) 160px)",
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
    architectureNote: "Topbar nav, frosted panels",
    colorScheme: "dark",
    typoVoice: "sans",
    recommended: { layout: "topbar", surface: "glass", radius: "soft" },
    tokens: {
      chassis: "#080c14",
      chassisFx: "linear-gradient(155deg, #101b2d 0%, #0b121e 52%, #070b12 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "linear-gradient(180deg, rgba(186, 230, 253, 0.055) 0%, transparent 140px)",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "none",
      panel: "rgba(16, 24, 38, 0.72)",
      panel2: "rgba(26, 37, 56, 0.84)",
      well: "rgba(9, 14, 23, 0.62)",
      line: "rgba(226, 232, 240, 0.09)",
      lineHi: "rgba(125, 211, 252, 0.28)",
      text: "#eef2f8",
      text2: "#b8c2d4",
      muted: "#8490a6",
      inkDark: "#080c14",
      solidLight: "#e2e8f0",
      coral: "#38bdf8",
      ice: "#5eead4",
      ok: "#4cc38a",
      warn: "#f59e0b",
      sliderTrack: "rgba(238, 242, 248, 0.14)",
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
    tagline: "High-density monospace aerospace rack with pure obsidian ground & amber lead",
    architectureNote: "Compact rail, monospace UI",
    colorScheme: "dark",
    typoVoice: "mono",
    recommended: { layout: "compact", surface: "matte", radius: "sharp" },
    tokens: {
      chassis: "#040507",
      chassisFx: "linear-gradient(180deg, #090b0f 0%, #030406 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "linear-gradient(180deg, rgba(245, 158, 11, 0.032) 0%, transparent 110px)",
      benchFxSize: "100% 100%",
      benchFxRepeat: "no-repeat",
      logoFilter: "none",
      panel: "#0b0d11",
      panel2: "#151820",
      well: "#06070a",
      line: "rgba(226, 232, 240, 0.085)",
      lineHi: "rgba(245, 158, 11, 0.28)",
      text: "#e9eef5",
      text2: "#aeb8c7",
      muted: "#7e8796",
      inkDark: "#060709",
      solidLight: "#f59e0b",
      coral: "#f59e0b",
      ice: "#34d399",
      ok: "#34d399",
      warn: "#e5484d",
      sliderTrack: "rgba(226, 232, 240, 0.12)",
      scopeBg: "#040507",
      scopeDish: "#0a0c10",
      scopeInk: "#e9eef5",
      scopeGrid: "rgba(226, 232, 240, 0.06)",
      scopeDash: "rgba(245, 158, 11, 0.22)",
      scopeRing: "rgba(226, 232, 240, 0.24)",
      cardShadow: "none",
    },
  },
  {
    id: "paper-swiss",
    name: "Swiss Paper",
    tagline: "Crisp drafting sheets with ink curves on light calibrated grid canvas",
    architectureNote: "Floating sheets, light scope",
    colorScheme: "light",
    typoVoice: "sans",
    recommended: { layout: "floating", surface: "elevated", radius: "soft" },
    tokens: {
      chassis: "#e6ebf3",
      chassisFx: "linear-gradient(165deg, #eef2f8 0%, #dde4f0 100%)",
      chassisFxSize: "100% 100%",
      chassisFxRepeat: "no-repeat",
      benchFx: "linear-gradient(180deg, rgba(255, 255, 255, 0.85) 0%, rgba(255, 255, 255, 0) 140px)",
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
      ice: "#e11d48",
      ok: "#16a34a",
      warn: "#d97706",
      sliderTrack: "rgba(15, 23, 42, 0.12)",
      scopeBg: "#fafbfd",
      scopeDish: "#ffffff",
      scopeInk: "#0f172a",
      scopeGrid: "rgba(15, 23, 42, 0.065)",
      scopeDash: "rgba(37, 99, 235, 0.24)",
      scopeRing: "rgba(15, 23, 42, 0.22)",
      cardShadow: "0 1px 3px rgba(15, 23, 42, 0.05), 0 10px 28px rgba(15, 23, 42, 0.05)",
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
  { label: "DualSense coral", hex: "#fc575e" },
  { label: "Vermilion orange", hex: "#dc4a22" },
  { label: "Sky ice", hex: "#38bdf8" },
  { label: "Studio amber", hex: "#f59e0b" },
  { label: "Signal emerald", hex: "#34d399" },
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
