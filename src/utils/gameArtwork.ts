import { deriveGameMonogram } from "./profileSlotMeta.ts";

export interface GameArtworkMeta {
  id: string;
  src: string;
  accentColor: string;
  monogram: string;
}

function escapeXml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

function hashHue(seed: string): { accent: string; secondary: string } {
  let h = 2166136261;
  for (let i = 0; i < seed.length; i++) {
    h ^= seed.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  const palette = [
    { accent: "#ef4444", secondary: "#7f1d1d" },
    { accent: "#38bdf8", secondary: "#0c4a6e" },
    { accent: "#2dd4bf", secondary: "#115e59" },
    { accent: "#f59e0b", secondary: "#78350f" },
    { accent: "#a855f7", secondary: "#4c1d95" },
    { accent: "#34d399", secondary: "#064e3b" },
  ];
  return palette[(h >>> 0) % palette.length];
}

function buildFallbackSvgArtwork(title: string, monogram: string, accent: string, secondary: string): string {
  const safeMono = escapeXml(monogram.slice(0, 5));
  const safeTitle = escapeXml(title.slice(0, 22));
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 180">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0d1117"/>
      <stop offset="55%" stop-color="${secondary}" stop-opacity="0.72"/>
      <stop offset="100%" stop-color="#090c10"/>
    </linearGradient>
    <linearGradient id="slash" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="${accent}" stop-opacity="0.55"/>
      <stop offset="100%" stop-color="${accent}" stop-opacity="0.06"/>
    </linearGradient>
  </defs>
  <rect width="320" height="180" fill="url(#bg)"/>
  <polygon points="180,0 285,0 165,180 60,180" fill="url(#slash)"/>
  <g stroke="${accent}" stroke-opacity="0.28" stroke-width="1" fill="none">
    <circle cx="240" cy="90" r="56" stroke-dasharray="4 5"/>
    <circle cx="240" cy="90" r="32"/>
    <line x1="168" y1="90" x2="312" y2="90"/>
    <line x1="240" y1="18" x2="240" y2="162"/>
  </g>
  <g stroke="#ffffff" stroke-opacity="0.16" stroke-width="1.5" fill="none">
    <polyline points="16,28 16,16 28,16"/>
    <polyline points="292,16 304,16 304,28"/>
    <polyline points="16,152 16,164 28,164"/>
    <polyline points="292,164 304,164 304,152"/>
  </g>
  <text x="26" y="106" fill="#f8fafc" font-family="ui-monospace,SFMono-Regular,Consolas,monospace" font-size="42" font-weight="700" letter-spacing="3">${safeMono}</text>
  <text x="28" y="132" fill="#94a3b8" font-family="system-ui,sans-serif" font-size="14" font-weight="500">${safeTitle}</text>
</svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

/**
 * Resolves offline bundled key-art thumbnails for core P1-P4 flagship games
 * (`Apex Legends`, `Warzone`/`Call of Duty`, `Fortnite`, `Delta Force`) and
 * synthesizes themed SVG artwork badges cleanly for any custom game label.
 */
export function resolveGameArtwork(title: string): GameArtworkMeta {
  const lower = title.toLowerCase().trim();
  const monogram = deriveGameMonogram(title);

  if (lower.includes("apex")) {
    return { id: "apex", src: "/games/apex.jpg", accentColor: "#e11d48", monogram };
  }
  if (
    lower.includes("warzone") ||
    lower === "wz" ||
    lower.includes("call of duty") ||
    lower.includes("black ops") ||
    lower.includes("bo6") ||
    lower.includes("mw3") ||
    /\bcod\b/.test(lower)
  ) {
    return { id: "warzone", src: "/games/warzone.jpg", accentColor: "#38bdf8", monogram };
  }
  if (lower.includes("fortnite") || lower === "fn") {
    return { id: "fortnite", src: "/games/fortnite.jpg", accentColor: "#a855f7", monogram };
  }
  if (lower.includes("delta") || lower === "df") {
    return { id: "delta-force", src: "/games/delta-force.jpg", accentColor: "#2dd4bf", monogram };
  }

  let palette = hashHue(lower || monogram);
  if (lower.includes("valorant")) palette = { accent: "#ff4655", secondary: "#7f1d1d" };
  else if (lower.includes("counter") || lower.includes("cs2")) palette = { accent: "#f59e0b", secondary: "#78350f" };
  else if (lower.includes("overwatch")) palette = { accent: "#fb923c", secondary: "#7c2d12" };
  else if (lower.includes("rainbow") || lower.includes("siege")) palette = { accent: "#60a5fa", secondary: "#1e3a8a" };
  else if (lower.includes("pubg") || lower.includes("battleground")) palette = { accent: "#eab308", secondary: "#713f12" };

  return {
    id: `custom-${monogram.toLowerCase()}`,
    src: buildFallbackSvgArtwork(title.trim() || monogram, monogram, palette.accent, palette.secondary),
    accentColor: palette.accent,
    monogram,
  };
}
