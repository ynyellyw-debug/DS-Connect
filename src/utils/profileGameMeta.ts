export interface ProfileGameMeta {
  game: string;
  note?: string;
}

const STORAGE_KEY = "ds5_connect_profile_games_v1";
const MAX_GAME_LEN = 36;

export const GAME_SUGGESTIONS: string[] = [
  "Apex Legends",
  "Call of Duty",
  "Delta Force",
  "Competitive FPS",
  "Casual / Story",
];

function cleanTag(raw: unknown): string {
  if (typeof raw !== "string") return "";
  return raw
    .replace(/[\u0000-\u001F\u007F]/g, "")
    .trim()
    .slice(0, MAX_GAME_LEN);
}

/** Infers a sensible default game category from the built-in or user profile name. */
export function inferGameForProfileName(name: string): string {
  const lower = name.toLowerCase();
  if (lower.includes("apex")) return "Apex Legends";
  if (lower.includes("cod") || lower.includes("warzone")) return "Call of Duty";
  if (lower.includes("delta")) return "Delta Force";
  if (lower.includes("casual") || lower.includes("story") || lower.includes("rpg")) {
    return "Casual / Story";
  }
  if (
    lower.includes("steady beam") ||
    lower.includes("treshold") ||
    lower.includes("threshold") ||
    lower.includes("lotr") ||
    lower.includes("tested") ||
    lower.includes("fps") ||
    lower.includes("beam") ||
    lower.includes("aim")
  ) {
    return "Competitive FPS";
  }
  return "General FPS";
}

export function loadProfileGameMap(): Record<string, ProfileGameMeta> {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw) as unknown;
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
    const clean: Record<string, ProfileGameMeta> = {};
    for (const [key, entry] of Object.entries(parsed)) {
      if (!entry || typeof entry !== "object") continue;
      const g = cleanTag((entry as ProfileGameMeta).game);
      if (g) {
        clean[key] = { game: g };
      }
    }
    return clean;
  } catch {
    return {};
  }
}

export function saveProfileGameMap(map: Record<string, ProfileGameMeta>): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(map));
  } catch {
    // Ignore storage quota errors gracefully.
  }
}

export function getProfileGame(map: Record<string, ProfileGameMeta>, name: string): string {
  const stored = cleanTag(map[name]?.game);
  return stored || inferGameForProfileName(name);
}

export function setProfileGame(
  map: Record<string, ProfileGameMeta>,
  name: string,
  game: string
): Record<string, ProfileGameMeta> {
  const next = { ...map };
  const cleaned = cleanTag(game);
  if (!cleaned) {
    delete next[name];
  } else {
    next[name] = { game: cleaned };
  }
  saveProfileGameMap(next);
  return next;
}

export type ProfileMetaAction =
  | { type: "rename"; from: string; to: string }
  | { type: "clone"; from: string; to: string }
  | { type: "delete"; name: string; remainingNames: string[] };

export function reconcileProfileGameMap(
  map: Record<string, ProfileGameMeta>,
  action: ProfileMetaAction
): Record<string, ProfileGameMeta> {
  const next = { ...map };
  if (action.type === "rename") {
    if (next[action.from]) {
      next[action.to] = { ...next[action.from] };
      delete next[action.from];
    }
  } else if (action.type === "clone") {
    const sourceGame = getProfileGame(next, action.from);
    if (next[action.from] || sourceGame) {
      next[action.to] = { game: sourceGame };
    }
  } else if (action.type === "delete") {
    delete next[action.name];
    const allowed = new Set(action.remainingNames);
    for (const k of Object.keys(next)) {
      if (!allowed.has(k)) delete next[k];
    }
  }
  saveProfileGameMap(next);
  return next;
}

export async function runConfigureProfileSequence(
  index: number,
  switchProfile: (idx: number) => Promise<void>,
  navigate: (target: { tab: "sticks"; side: "right"; section: "curve" }) => void
): Promise<void> {
  await switchProfile(index);
  navigate({ tab: "sticks", side: "right", section: "curve" });
}
