import type { CurveMode, GyroOutputMode, OutputMode, ProfileState, ProfileStoreSnapshot } from "../types";
import { inferGameForProfileName, setProfileGame, type ProfileGameMeta } from "./profileGameMeta.ts";

export type SlotId = "P1" | "P2" | "P3" | "P4";

export const SLOT_IDS: readonly SlotId[] = ["P1", "P2", "P3", "P4"];
const STORAGE_KEY = "ds5_connect_slot_deck_v1";
const MAX_GAME_LEN = 36;
const MAX_GAMES_PER_SLOT = 3;

export const DEFAULT_SLOT_GAMES: Record<SlotId, string> = {
  P1: "Apex Legends",
  P2: "Warzone",
  P3: "Fortnite",
  P4: "Delta Force",
};

export interface GameSlotEntry {
  slotId: SlotId;
  games: string[];
  activeGameIndex: number;
  profileName: string;
}

export interface ProfileSlotModalDraft {
  slotId: SlotId;
  gamesText: string;
  activeGameIndex: number;
  profileName: string;
  outputMode: OutputMode;
  curveType: CurveMode["type"];
  deadzoneInner: number;
  yOffset: number;
  pointAdjEnabled: boolean;
  pointAdjLatchedOff: boolean;
  pointAdjWasOriginallyOffWithAlways: boolean;
  rcEnabled: boolean;
  snapEnabled: boolean;
  bitZonesEnabled: boolean;
  gyroEnabled: boolean;
  gyroOutputMode: GyroOutputMode;
}

function cleanGameLabel(raw: unknown): string {
  if (typeof raw !== "string") return "";
  return raw
    .replace(/[\u0000-\u001F\u007F]/g, "")
    .trim()
    .slice(0, MAX_GAME_LEN);
}

export function parseGameTagsInput(raw: string, fallbackProfileName = ""): string[] {
  const parts = raw
    .split(",")
    .map((p) => cleanGameLabel(p))
    .filter((p) => p.length > 0);
  const deduped: string[] = [];
  const seen = new Set<string>();
  for (const p of parts) {
    const k = p.toLowerCase();
    if (!seen.has(k)) {
      seen.add(k);
      deduped.push(p);
    }
    if (deduped.length >= MAX_GAMES_PER_SLOT) break;
  }
  if (deduped.length > 0) return deduped;
  if (fallbackProfileName.trim()) {
    return [inferGameForProfileName(fallbackProfileName)];
  }
  return ["Competitive FPS"];
}

export function deriveGameMonogram(title: string): string {
  const lower = title.toLowerCase().trim();
  if (lower.includes("apex")) return "APEX";
  if (lower.includes("warzone") || lower === "wz") return "WZ";
  if (lower.includes("fortnite") || lower === "fn") return "FN";
  if (lower.includes("delta force") || lower === "df") return "DF";
  if (lower.includes("call of duty") || lower.includes("cod")) return "COD";
  const words = title
    .replace(/[^a-zA-Z0-9\s]/g, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean);
  if (words.length >= 2) {
    return `${words[0][0] ?? ""}${words[1][0] ?? ""}`.toUpperCase();
  }
  if (words.length === 1) {
    return words[0].slice(0, 2).toUpperCase() || "DS";
  }
  return "DS";
}

function findBestProfileForSlot(
  slotId: SlotId,
  profiles: readonly ProfileState[],
  activeIndex: number,
  used: Set<string>,
  legacyMap: Record<string, ProfileGameMeta>
): string {
  if (profiles.length === 0) return "Default";
  const safeActive = profiles[Math.min(Math.max(activeIndex, 0), profiles.length - 1)]?.name ?? profiles[0].name;
  if (slotId === "P1") {
    used.add(safeActive);
    return safeActive;
  }
  const slotHints: Record<Exclude<SlotId, "P1">, RegExp> = {
    P2: /warzone|cod|call of duty|smg/i,
    P3: /fortnite|build|linear/i,
    P4: /delta|df|casual|tested/i,
  };
  const hint = slotHints[slotId];
  const matched = profiles.find((p) => {
    if (used.has(p.name)) return false;
    const legacy = legacyMap[p.name]?.game ?? "";
    return hint.test(p.name) || hint.test(legacy);
  });
  if (matched) {
    used.add(matched.name);
    return matched.name;
  }
  const unused = profiles.find((p) => !used.has(p.name));
  if (unused) {
    used.add(unused.name);
    return unused.name;
  }
  const fallbackIdx = Math.min(SLOT_IDS.indexOf(slotId), profiles.length - 1);
  return profiles[fallbackIdx].name;
}

export function seedDefaultSlotDeck(
  profiles: readonly ProfileState[],
  activeIndex: number,
  legacyGameMap: Record<string, ProfileGameMeta> = {}
): GameSlotEntry[] {
  const used = new Set<string>();
  return SLOT_IDS.map((slotId) => ({
    slotId,
    games: [DEFAULT_SLOT_GAMES[slotId]],
    activeGameIndex: 0,
    profileName: findBestProfileForSlot(slotId, profiles, activeIndex, used, legacyGameMap),
  }));
}

export function saveSlotDeck(deck: readonly GameSlotEntry[]): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(deck));
  } catch {
    // Ignore storage quota errors gracefully.
  }
}

export function loadSlotDeck(
  profiles: readonly ProfileState[],
  activeIndex: number,
  legacyGameMap: Record<string, ProfileGameMeta> = {}
): GameSlotEntry[] {
  const fallbackDeck = seedDefaultSlotDeck(profiles, activeIndex, legacyGameMap);
  const validProfileSet = new Set(profiles.map((p) => p.name));
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) {
      saveSlotDeck(fallbackDeck);
      return fallbackDeck;
    }
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) {
      saveSlotDeck(fallbackDeck);
      return fallbackDeck;
    }
    let dirty = false;
    const normalized: GameSlotEntry[] = SLOT_IDS.map((slotId, idx) => {
      const candidate = parsed.find((item) => item && typeof item === "object" && (item as GameSlotEntry).slotId === slotId) as Partial<GameSlotEntry> | undefined;
      const fb = fallbackDeck[idx];
      if (!candidate) {
        dirty = true;
        return fb;
      }
      const gamesRaw = Array.isArray(candidate.games)
        ? candidate.games.map((g) => cleanGameLabel(g)).filter((g) => g.length > 0).slice(0, MAX_GAMES_PER_SLOT)
        : [];
      const games = gamesRaw.length > 0 ? gamesRaw : fb.games;
      const profileName =
        typeof candidate.profileName === "string" && (profiles.length === 0 || validProfileSet.has(candidate.profileName))
          ? candidate.profileName
          : fb.profileName;
      if (profileName !== candidate.profileName || games.length === 0) dirty = true;
      const rawIdx = typeof candidate.activeGameIndex === "number" && Number.isFinite(candidate.activeGameIndex)
        ? Math.floor(candidate.activeGameIndex)
        : 0;
      const activeGameIndex = Math.max(0, Math.min(games.length - 1, rawIdx));
      return {
        slotId,
        games,
        activeGameIndex,
        profileName,
      };
    });
    if (dirty) saveSlotDeck(normalized);
    return normalized;
  } catch {
    saveSlotDeck(fallbackDeck);
    return fallbackDeck;
  }
}

export type SlotDeckMutation =
  | { type: "rename"; from: string; to: string }
  | { type: "delete"; name: string; remainingNames: string[] };

export function reconcileSlotDeck(
  deck: readonly GameSlotEntry[],
  action: SlotDeckMutation,
  profiles: readonly ProfileState[]
): GameSlotEntry[] {
  const validSet = new Set(profiles.map((p) => p.name));
  const fallbackName = profiles[0]?.name ?? "Default";
  const next = deck.map((slot) => {
    if (action.type === "rename" && slot.profileName === action.from) {
      return { ...slot, profileName: action.to };
    }
    if (action.type === "delete") {
      if (slot.profileName === action.name || (validSet.size > 0 && !validSet.has(slot.profileName))) {
        return { ...slot, profileName: fallbackName };
      }
    }
    return { ...slot, games: [...slot.games] };
  });
  saveSlotDeck(next);
  return next;
}

export function resolveSlotForProfileSwitch(
  deck: readonly GameSlotEntry[],
  preferredSlotId: SlotId | null,
  profileName: string
): SlotId | null {
  if (preferredSlotId) {
    const preferred = deck.find((s) => s.slotId === preferredSlotId);
    if (preferred && preferred.profileName === profileName) {
      return preferred.slotId;
    }
  }
  const first = deck.find((s) => s.profileName === profileName);
  return first?.slotId ?? null;
}

export function createModalDraft(slot: GameSlotEntry, profile: ProfileState): ProfileSlotModalDraft {
  const ptAdj = profile.right_stick.point_adjustment ?? {
    enabled: false,
    x_offset: 0,
    y_offset: 0,
    mode: "while_firing" as const,
  };
  return {
    slotId: slot.slotId,
    gamesText: slot.games.join(", "),
    activeGameIndex: Math.max(0, Math.min(slot.games.length - 1, slot.activeGameIndex)),
    profileName: profile.name,
    outputMode: profile.output_mode,
    curveType: profile.right_stick.curve_mode.type,
    deadzoneInner: profile.right_stick.deadzone.inner,
    yOffset: Math.max(-0.2, Math.min(0.2, ptAdj.y_offset)),
    pointAdjEnabled: !!ptAdj.enabled,
    pointAdjLatchedOff: false,
    pointAdjWasOriginallyOffWithAlways: !ptAdj.enabled && ptAdj.mode === "always",
    rcEnabled: !!profile.right_stick.rc_filter.enabled,
    snapEnabled: !!profile.right_stick.snapback_filter.enabled,
    bitZonesEnabled: !!profile.right_stick.bit_zones?.enabled,
    gyroEnabled: !!profile.gyro?.enabled,
    gyroOutputMode: profile.gyro?.output_mode ?? "off",
  };
}

export function applyProfileSelectionToDraft(
  currentDraft: ProfileSlotModalDraft,
  nextProfile: ProfileState
): ProfileSlotModalDraft {
  const pseudoSlot: GameSlotEntry = {
    slotId: currentDraft.slotId,
    games: parseGameTagsInput(currentDraft.gamesText, nextProfile.name),
    activeGameIndex: currentDraft.activeGameIndex,
    profileName: nextProfile.name,
  };
  const rebuilt = createModalDraft(pseudoSlot, nextProfile);
  return {
    ...rebuilt,
    gamesText: currentDraft.gamesText,
    activeGameIndex: currentDraft.activeGameIndex,
  };
}

export function updateYRecoilInDraft(
  draft: ProfileSlotModalDraft,
  rawYOffset: number
): ProfileSlotModalDraft {
  const clamped = Math.max(-0.2, Math.min(0.2, Math.round(rawYOffset * 1000) / 1000));
  const valueChanged = Math.abs(clamped - draft.yOffset) > 0.0001;
  const shouldAutoArm = valueChanged && !draft.pointAdjEnabled && Math.abs(clamped) > 0.0001;
  return {
    ...draft,
    yOffset: clamped,
    pointAdjLatchedOff: valueChanged ? false : draft.pointAdjLatchedOff,
    pointAdjEnabled: shouldAutoArm ? true : draft.pointAdjEnabled,
  };
}

export function togglePointAdjInDraft(
  draft: ProfileSlotModalDraft,
  enabled: boolean
): ProfileSlotModalDraft {
  return {
    ...draft,
    pointAdjEnabled: enabled,
    pointAdjLatchedOff: !enabled,
  };
}

export function isModalDraftDirty(
  initial: ProfileSlotModalDraft,
  current: ProfileSlotModalDraft
): boolean {
  return (
    initial.gamesText.trim() !== current.gamesText.trim() ||
    initial.profileName !== current.profileName ||
    initial.outputMode !== current.outputMode ||
    initial.curveType !== current.curveType ||
    Math.abs(initial.deadzoneInner - current.deadzoneInner) > 0.0005 ||
    Math.abs(initial.yOffset - current.yOffset) > 0.0005 ||
    initial.pointAdjEnabled !== current.pointAdjEnabled ||
    initial.rcEnabled !== current.rcEnabled ||
    initial.snapEnabled !== current.snapEnabled ||
    initial.bitZonesEnabled !== current.bitZonesEnabled ||
    initial.gyroEnabled !== current.gyroEnabled
  );
}

export function applyDraftPatchToProfile(
  target: ProfileState,
  draft: ProfileSlotModalDraft
): { stickChanged: boolean; gyroChanged: boolean; outputModeChanged: boolean } {
  const outputModeChanged = target.output_mode !== draft.outputMode;
  target.output_mode = draft.outputMode;

  const prevStick = target.right_stick;
  const prevPt = prevStick.point_adjustment ?? {
    enabled: false,
    x_offset: 0,
    y_offset: 0,
    mode: "while_firing" as const,
  };
  let nextCurve: CurveMode = prevStick.curve_mode;
  if (prevStick.curve_mode.type !== draft.curveType) {
    if (draft.curveType === "linear") {
      nextCurve = { type: "linear" };
    } else if (draft.curveType === "custom") {
      nextCurve = { type: "custom", curvature: 1.0 };
    } else {
      const prevC = prevStick.curve_mode.type === "linear" ? 0.5 : prevStick.curve_mode.curvature;
      nextCurve = { type: draft.curveType, curvature: prevC || 0.5 };
    }
  }

  const nextPtMode =
    draft.pointAdjEnabled && draft.pointAdjWasOriginallyOffWithAlways && Math.abs(draft.yOffset) > 0.0001
      ? "while_firing"
      : prevPt.mode;

  const stickChanged =
    Math.abs(prevStick.deadzone.inner - draft.deadzoneInner) > 0.0005 ||
    prevStick.curve_mode.type !== nextCurve.type ||
    prevStick.rc_filter.enabled !== draft.rcEnabled ||
    prevStick.snapback_filter.enabled !== draft.snapEnabled ||
    prevPt.enabled !== draft.pointAdjEnabled ||
    Math.abs(prevPt.y_offset - draft.yOffset) > 0.0005 ||
    !!prevStick.bit_zones?.enabled !== draft.bitZonesEnabled;

  target.right_stick.deadzone.inner = Math.max(0, Math.min(0.25, draft.deadzoneInner));
  if (target.right_stick.deadzone.anti_inner < target.right_stick.deadzone.inner) {
    target.right_stick.deadzone.anti_inner = target.right_stick.deadzone.inner;
  }
  target.right_stick.curve_mode = nextCurve;
  target.right_stick.rc_filter.enabled = draft.rcEnabled;
  target.right_stick.snapback_filter.enabled = draft.snapEnabled;
  target.right_stick.point_adjustment = {
    ...prevPt,
    enabled: draft.pointAdjEnabled,
    y_offset: Math.max(-0.2, Math.min(0.2, draft.yOffset)),
    mode: nextPtMode,
  };
  if (target.right_stick.bit_zones) {
    target.right_stick.bit_zones.enabled = draft.bitZonesEnabled;
  }

  let gyroChanged = false;
  if (target.gyro) {
    const nextGyroMode: GyroOutputMode = draft.gyroEnabled
      ? target.gyro.output_mode === "off"
        ? "stick_fusion"
        : target.gyro.output_mode
      : "off";
    gyroChanged =
      target.gyro.enabled !== draft.gyroEnabled || target.gyro.output_mode !== nextGyroMode;
    target.gyro.enabled = draft.gyroEnabled;
    target.gyro.output_mode = nextGyroMode;
  }

  return { stickChanged, gyroChanged, outputModeChanged };
}

export function syncPrimaryGameToLegacyMap(
  legacyMap: Record<string, ProfileGameMeta>,
  slot: GameSlotEntry
): Record<string, ProfileGameMeta> {
  const activeGame = slot.games[slot.activeGameIndex] ?? slot.games[0];
  if (!activeGame) return legacyMap;
  return setProfileGame(legacyMap, slot.profileName, activeGame);
}

export interface SaveModalDraftDeps {
  draft: ProfileSlotModalDraft;
  nextSlotId?: SlotId;
  store: ProfileStoreSnapshot;
  slotDeck: readonly GameSlotEntry[];
  legacyGameMap: Record<string, ProfileGameMeta>;
  flushDiskSave: () => Promise<void>;
  switchProfile: (index: number) => Promise<ProfileStoreSnapshot>;
  commitProfile: (
    target: ProfileState,
    flags: { stickChanged: boolean; gyroChanged: boolean; outputModeChanged: boolean },
    switchedProfile: boolean
  ) => Promise<void>;
  openSlotModal: (slotId: SlotId) => Promise<void>;
}

export interface SaveModalDraftResult {
  saved: boolean;
  profileName?: string;
  nextStore?: ProfileStoreSnapshot;
  nextDeck?: GameSlotEntry[];
  nextLegacyMap?: Record<string, ProfileGameMeta>;
  nextActiveSlotId?: SlotId | null;
  keepOpenForSlot?: SlotId;
}

/**
 * Executes the atomic Save & Apply (or Save & Switch) draft pipeline sequentially:
 * aborts without side-effects if `draft.profileName` no longer exists, commits hardware
 * IPC updates before opening any pending next slot, and updates local deck metadata.
 */
export async function executeSaveModalDraftSequence(
  deps: SaveModalDraftDeps
): Promise<SaveModalDraftResult> {
  const targetIdx = deps.store.profiles.findIndex((p) => p.name === deps.draft.profileName);
  if (targetIdx < 0) {
    return { saved: false };
  }

  await deps.flushDiskSave();
  let latestStore = deps.store;
  const switchedProfile = targetIdx !== latestStore.active_index;
  if (switchedProfile) {
    latestStore = await deps.switchProfile(targetIdx);
  }

  const activeProf = latestStore.profiles[latestStore.active_index];
  const currentProf =
    activeProf && activeProf.name === deps.draft.profileName
      ? activeProf
      : latestStore.profiles.find((p) => p.name === deps.draft.profileName);
  if (!currentProf) {
    return { saved: false };
  }

  const flags = applyDraftPatchToProfile(currentProf, deps.draft);
  await deps.commitProfile(currentProf, flags, switchedProfile);

  const parsedGames = parseGameTagsInput(deps.draft.gamesText, currentProf.name);
  const safeGameIdx = Math.max(0, Math.min(parsedGames.length - 1, deps.draft.activeGameIndex));
  const nextDeck = deps.slotDeck.map((entry) =>
    entry.slotId === deps.draft.slotId
      ? {
          ...entry,
          profileName: currentProf.name,
          games: parsedGames,
          activeGameIndex: safeGameIdx,
        }
      : entry
  );
  saveSlotDeck(nextDeck);

  const updatedEntry = nextDeck.find((e) => e.slotId === deps.draft.slotId);
  const nextLegacyMap = updatedEntry
    ? syncPrimaryGameToLegacyMap(deps.legacyGameMap, updatedEntry)
    : deps.legacyGameMap;

  if (deps.nextSlotId) {
    await deps.openSlotModal(deps.nextSlotId);
    return {
      saved: true,
      profileName: currentProf.name,
      nextStore: latestStore,
      nextDeck,
      nextLegacyMap,
      keepOpenForSlot: deps.nextSlotId,
    };
  }

  return {
    saved: true,
    profileName: currentProf.name,
    nextStore: latestStore,
    nextDeck,
    nextLegacyMap,
    nextActiveSlotId: resolveSlotForProfileSwitch(nextDeck, deps.draft.slotId, currentProf.name),
  };
}
