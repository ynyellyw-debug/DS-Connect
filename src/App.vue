<script setup lang="ts">
import { computed, defineAsyncComponent, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { invoke, listen } from "./utils/tauriBridge";
import DualRangeSlider from "./components/DualRangeSlider.vue";
import HomeOverviewPanel from "./components/HomeOverviewPanel.vue";
import {
  getProfileGame,
  loadProfileGameMap,
  reconcileProfileGameMap,
  setProfileGame,
  type ProfileGameMeta,
} from "./utils/profileGameMeta";
import ProfileSettingsModal from "./components/ProfileSettingsModal.vue";
import {
  executeSaveModalDraftSequence,
  loadSlotDeck,
  reconcileSlotDeck,
  resolveSlotForProfileSwitch,
  saveSlotDeck,
  type GameSlotEntry,
  type ProfileSlotModalDraft,
  type SlotId,
} from "./utils/profileSlotMeta";
import { buildProfileFromShareImport, type DecodedSharePayload } from "./utils/profileShareCode";
import NavIcon from "./components/NavIcon.vue";
import StickCurveEditor from "./components/StickCurveEditor.vue";
import StickVisualizer from "./components/StickVisualizer.vue";
import TriggerVisualizer from "./components/TriggerVisualizer.vue";
import TurboControlBlock from "./components/TurboControlBlock.vue";
import ValStepper from "./components/ValStepper.vue";

// Lazy-load secondary & 3D WebGL panels so startup JS heap and Three.js parsing stay off budget PCs until opened.
const BumperPanel = defineAsyncComponent(() => import("./components/BumperPanel.vue"));
const GyroPanel = defineAsyncComponent(() => import("./components/GyroPanel.vue"));
const LightbarPanel = defineAsyncComponent(() => import("./components/LightbarPanel.vue"));
const SettingsHubPanel = defineAsyncComponent(() => import("./components/SettingsHubPanel.vue"));
const StickAnglePanel = defineAsyncComponent(() => import("./components/StickAnglePanel.vue"));
const StickBitZonesPanel = defineAsyncComponent(() => import("./components/StickBitZonesPanel.vue"));
const StickCalibrationPanel = defineAsyncComponent(() => import("./components/StickCalibrationPanel.vue"));
const StickFilterPanel = defineAsyncComponent(() => import("./components/StickFilterPanel.vue"));
import { LOCALE_OPTIONS, locale, setLocale, t } from "./i18n";
import {
  DEFAULT_BOOT_TAB,
  PRIMARY_TOPBAR_ITEMS,
  resolveDeepLinkRoute,
  SETTINGS_TABS,
  type AppTabId,
  type DeepLinkKind,
  type HardwareSubTabId,
  type SettingsTabId,
  type TopbarNavItem,
} from "./utils/settingsRoute";
import {
  applyDesignPrefsToRoot,
  findThemeConcept,
  loadDesignPrefs,
  saveDesignPrefs,
  THEME_CONCEPTS,
  type DesignPreferences,
} from "./themes";
import type {
  AnalogModuleKind,
  BumperConfig,
  CurvePoint,
  CurvePreset,
  DualStickModuleConfig,
  DualTriggerHardwareConfig,
  GyroCalibrationSnapshot,
  GyroConfig,
  GyroOutput,
  GyroPreset,
  HardwareSwitchConfig,
  LightbarConfig,
  ModulePresetInfo,
  ModuleProbeResult,
  OutputMode,
  ProfileState,
  ProfileStoreSnapshot,
  StickBitZonesConfig,
  StickConfig,
  StickSide,
  SwitchModuleKind,
  SwitchPresetInfo,
  TelemetryFrame,
  TriggerConfig,
  TriggerModuleKind,
  TriggerPresetInfo,
  UsbPollingStatus,
} from "./types";

const store = ref<ProfileStoreSnapshot | null>(null);
const presets = ref<CurvePreset[]>([]);
const gyroPresets = ref<GyroPreset[]>([]);
const modulePresets = ref<ModulePresetInfo[]>([]);
const triggerPresets = ref<TriggerPresetInfo[]>([]);
const switchPresets = ref<SwitchPresetInfo[]>([]);
const lastModuleProbeResult = ref<ModuleProbeResult | null>(null);
const activeTab = ref<AppTabId>(DEFAULT_BOOT_TAB);
const settingsTab = ref<SettingsTabId>("general");
const hardwareSubTab = ref<HardwareSubTabId>("sticks");

function openSettingsTarget(target: DeepLinkKind) {
  const res = resolveDeepLinkRoute(target);
  activeTab.value = res.activeTab;
  settingsTab.value = res.settingsTab;
  hardwareSubTab.value = res.hardwareSubTab;
}

const profileGameMap = ref<Record<string, ProfileGameMeta>>(loadProfileGameMap());
const activeGameLabel = computed(() =>
  profile.value ? getProfileGame(profileGameMap.value, profile.value.name) : "FPS"
);

const slotDeck = ref<GameSlotEntry[]>([]);
const activeSlotId = ref<SlotId | null>("P1");
const modalSlotId = ref<SlotId | null>(null);
const isModalSaving = ref(false);
const modalImportResult = ref<{ seq: number; ok: boolean }>({ seq: 0, ok: false });
const modalSlot = computed(
  () => slotDeck.value.find((s) => s.slotId === modalSlotId.value) ?? null
);

function syncInitialSlotDeck() {
  if (!store.value || store.value.profiles.length === 0) return;
  slotDeck.value = loadSlotDeck(
    store.value.profiles,
    store.value.active_index,
    profileGameMap.value
  );
  const activeProf = store.value.profiles[store.value.active_index]?.name ?? "";
  activeSlotId.value = resolveSlotForProfileSwitch(
    slotDeck.value,
    activeSlotId.value,
    activeProf
  );
}

function onUpdateProfileGame(profileName: string, gameTag: string) {
  profileGameMap.value = setProfileGame(profileGameMap.value, profileName, gameTag);
  notifyApplied(`${t("home.gameLabel")}: ${getProfileGame(profileGameMap.value, profileName)}`, "profile-game");
}

async function onActivateSlot(slotId: SlotId) {
  const targetSlot = slotDeck.value.find((s) => s.slotId === slotId);
  if (!targetSlot || !store.value) return;
  activeSlotId.value = slotId;
  const idx = store.value.profiles.findIndex((p) => p.name === targetSlot.profileName);
  if (idx >= 0 && idx !== store.value.active_index) {
    await onSwitchProfile(idx, slotId);
  }
}

async function onOpenSlotModal(slotId: SlotId, gameIdx?: number) {
  const slotIdx = slotDeck.value.findIndex((s) => s.slotId === slotId);
  if (slotIdx < 0 || !store.value) return;
  if (
    typeof gameIdx === "number" &&
    gameIdx >= 0 &&
    gameIdx < slotDeck.value[slotIdx].games.length
  ) {
    const nextDeck = slotDeck.value.map((s, i) =>
      i === slotIdx ? { ...s, activeGameIndex: gameIdx } : s
    );
    slotDeck.value = nextDeck;
    saveSlotDeck(nextDeck);
  }
  if (activeSlotId.value !== slotId) {
    await onActivateSlot(slotId);
  }
  modalSlotId.value = slotId;
}

async function onSwitchModalSlot(slotId: SlotId) {
  await onOpenSlotModal(slotId);
}

async function commitModalProfileToBackend(
  target: ProfileState,
  flags: { stickChanged: boolean; gyroChanged: boolean; outputModeChanged: boolean },
  switchedProfile: boolean
) {
  if (flags.stickChanged) {
    await invoke("update_stick_config", { side: "right", config: target.right_stick });
  }
  if (flags.gyroChanged) {
    await invoke("update_gyro_config", { config: target.gyro });
  }
  if (flags.outputModeChanged) {
    await invoke("set_output_mode", { mode: target.output_mode });
  }
  if (flags.stickChanged || flags.gyroChanged || flags.outputModeChanged) {
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  }
  if (switchedProfile || flags.stickChanged) {
    await refreshCurveSamples();
  }
}

async function onSaveModalDraft(draft: ProfileSlotModalDraft, nextSlotId?: SlotId) {
  if (!store.value || isModalSaving.value) return;
  isModalSaving.value = true;
  try {
    const res = await executeSaveModalDraftSequence({
      draft,
      nextSlotId,
      store: store.value,
      slotDeck: slotDeck.value,
      legacyGameMap: profileGameMap.value,
      flushDiskSave,
      switchProfile: (idx) => invoke<ProfileStoreSnapshot>("switch_profile", { index: idx }),
      commitProfile: commitModalProfileToBackend,
      openSlotModal: (slotId) => onOpenSlotModal(slotId),
    });
    if (!res.saved || !res.profileName || !res.nextDeck || !res.nextLegacyMap) {
      return;
    }
    if (res.nextStore) {
      store.value = res.nextStore;
    }
    slotDeck.value = res.nextDeck;
    profileGameMap.value = res.nextLegacyMap;
    if (!nextSlotId) {
      if (res.nextActiveSlotId !== undefined) {
        activeSlotId.value = res.nextActiveSlotId;
      }
      modalSlotId.value = null;
    }
    notifyApplied(
      t("modal.savedToast", { slot: draft.slotId, profile: res.profileName }),
      `slot-save:${draft.slotId}`
    );
  } finally {
    isModalSaving.value = false;
  }
}

async function onModalCloneProfile(sourceProfileName: string) {
  if (!store.value) return;
  const idx = store.value.profiles.findIndex((p) => p.name === sourceProfileName);
  if (idx >= 0) {
    await onCloneProfileAt(idx);
  }
}

async function onImportShareCode(
  payload: DecodedSharePayload,
  opts: { profileName: string; replaceActive: boolean; sourceProfileName?: string },
  modalSlotTarget?: SlotId
) {
  if (!store.value) return;
  if (modalSlotTarget) isModalSaving.value = true;
  let importOk = false;
  try {
    await flushDiskSave();
    if (opts.replaceActive && opts.sourceProfileName) {
      const targetIdx = store.value.profiles.findIndex((p) => p.name === opts.sourceProfileName);
      if (targetIdx >= 0 && targetIdx !== store.value.active_index) {
        store.value = await invoke<ProfileStoreSnapshot>("switch_profile", { index: targetIdx });
      }
    }
    const baseProf = store.value.profiles[store.value.active_index] ?? store.value.profiles[0];
    if (!baseProf) return;
    const built = buildProfileFromShareImport(baseProf, payload, opts.profileName);
    const prevCount = store.value.profiles.length;
    const prevName = baseProf.name;
    try {
      store.value = await invoke<ProfileStoreSnapshot>("import_profile", {
        profile: built,
        replaceActive: opts.replaceActive,
      });
    } catch (err) {
      notifyApplied(String(err), "profile-import-err");
      return;
    }
    await refreshCurveSamples();
    const importedProf = store.value.profiles[store.value.active_index];
    if (!importedProf) return;

    const targetName = importedProf.name;
    if (payload.gameTag) {
      profileGameMap.value = setProfileGame(profileGameMap.value, targetName, payload.gameTag);
    } else if (!opts.replaceActive && store.value.profiles.length > prevCount) {
      profileGameMap.value = reconcileProfileGameMap(profileGameMap.value, {
        type: "clone",
        from: prevName,
        to: targetName,
      });
    }

    if (opts.replaceActive && prevName !== targetName) {
      slotDeck.value = reconcileSlotDeck(
        slotDeck.value,
        { type: "rename", from: prevName, to: targetName },
        store.value.profiles
      );
      saveSlotDeck(slotDeck.value);
    }

    if (modalSlotTarget) {
      const nextDeck = slotDeck.value.map((s) => {
        if (s.slotId !== modalSlotTarget) return s;
        const nextGames =
          payload.gameTag && !s.games.some((g) => g.toLowerCase() === payload.gameTag!.toLowerCase())
            ? [payload.gameTag, ...s.games].slice(0, 3)
            : s.games;
        return {
          ...s,
          profileName: targetName,
          games: nextGames,
          activeGameIndex: payload.gameTag ? 0 : s.activeGameIndex,
        };
      });
      slotDeck.value = nextDeck;
      saveSlotDeck(nextDeck);
      activeSlotId.value = modalSlotTarget;
    } else {
      activeSlotId.value = resolveSlotForProfileSwitch(
        slotDeck.value,
        activeSlotId.value,
        targetName
      );
    }
    importOk = true;
    notifyApplied(t("share.importedToast", { name: targetName }), "profile-import");
  } finally {
    if (modalSlotTarget) isModalSaving.value = false;
    modalImportResult.value = { seq: modalImportResult.value.seq + 1, ok: importOk };
  }
}

async function onModalOpenFullCurve(pendingDraft: ProfileSlotModalDraft | null) {
  if (pendingDraft) {
    await onSaveModalDraft(pendingDraft);
  } else {
    modalSlotId.value = null;
  }
  onNavigateFromHome({ tab: "sticks", side: "right", section: "curve" });
}

function selectTopbarItem(item: TopbarNavItem) {
  activeTab.value = item.tab;
}

function isTopbarItemActive(item: TopbarNavItem): boolean {
  return activeTab.value === item.tab;
}

function onNavigateFromHome(
  target:
    | { tab: "sticks"; side: "left" | "right"; section?: "curve" | "filters" | "bitzones" }
    | { tab: "triggers" | "bumpers" | "gyro" | "lightbar" | "settings" }
) {
  if (target.tab === "sticks") {
    void selectStickChannel(target.side);
    if (target.section) stickSection.value = target.section;
    return;
  }
  if (target.tab === "settings") {
    openSettingsTarget("general");
    return;
  }
  activeTab.value = target.tab;
}

function topbarBrandStatus(): string {
  if (!telemetry.value?.connected) return t("hw.simulator");
  return `${telemetry.value.polling_hz || 0} Hz`;
}

function cycleNextLocale() {
  const idx = LOCALE_OPTIONS.findIndex((o) => o.code === locale.value);
  const next = LOCALE_OPTIONS[(idx + 1) % LOCALE_OPTIONS.length];
  setLocale(next.code);
  notifyApplied(`${t("settings.langTitle")}: ${next.nativeLabel}`, "topbar-lang");
}

const usbStatus = ref<UsbPollingStatus | null>(null);
const stickSection = ref<"curve" | "filters" | "angle" | "bitzones" | "calibration">("curve");

function syncUiTelemetryMode() {
  const active = !document.hidden;
  const focused = active && document.hasFocus();
  const waveActive = active && activeTab.value === "sticks" && stickSection.value === "filters";
  document.body.classList.toggle("app-inactive", !active || !focused);
  void invoke("set_ui_telemetry_mode", { active, focused, waveActive }).catch(() => {});
}

watch([activeTab, stickSection], () => {
  syncUiTelemetryMode();
});
const designPrefs = ref<DesignPreferences>(loadDesignPrefs());
const activeThemeConcept = computed(() => findThemeConcept(designPrefs.value.themeId));

function onUpdateDesignPrefs(next: DesignPreferences) {
  designPrefs.value = next;
  applyDesignPrefsToRoot(next);
  saveDesignPrefs(next);
}

function cycleNextConcept() {
  const idx = THEME_CONCEPTS.findIndex((c) => c.id === designPrefs.value.themeId);
  const next = THEME_CONCEPTS[(idx + 1) % THEME_CONCEPTS.length];
  onUpdateDesignPrefs({
    ...designPrefs.value,
    themeId: next.id,
    layout: next.recommended.layout,
    surface: next.recommended.surface,
    radius: next.recommended.radius,
    customAccent: null,
  });
  notifyApplied(`Concept Applied: ${next.name}`, "theme-next");
}

function onInspectHairlineZone(zone: "r-aim" | "l-stick" | "dsp" | "triggers" | "bumpers") {
  if (zone === "r-aim") {
    void selectStickChannel("right");
    stickSection.value = "curve";
    notifyApplied("Opened Right Stick curve");
  } else if (zone === "l-stick") {
    void selectStickChannel("left");
    stickSection.value = "curve";
    notifyApplied("Opened Left Stick curve");
  } else if (zone === "dsp") {
    activeTab.value = "sticks";
    stickSection.value = "filters";
    notifyApplied("Opened RC & Snapback DSP");
  } else if (zone === "bumpers") {
    activeTab.value = "bumpers";
    notifyApplied("Opened Bumper tuning");
  } else {
    activeTab.value = "triggers";
    notifyApplied("Opened Trigger tuning");
  }
}
const activeSide = ref<StickSide>("right");
const curveSamples = ref<CurvePoint[]>([]);
const triggerCurveSamples = ref<CurvePoint[]>([]);
const telemetry = shallowRef<TelemetryFrame | null>(null);

function isSameVisualTelemetry(a: TelemetryFrame | null, b: TelemetryFrame): boolean {
  if (!a) return false;
  if (
    a.connected !== b.connected ||
    a.polling_hz !== b.polling_hz ||
    (a.mcu_hz ?? 0) !== (b.mcu_hz ?? 0) ||
    (a.monitor_hz ?? 60) !== (b.monitor_hz ?? 60) ||
    a.vigem_available !== b.vigem_available ||
    a.hidhide_detected !== b.hidhide_detected ||
    a.output_mode !== b.output_mode ||
    a.active_profile !== b.active_profile ||
    a.raw_lx !== b.raw_lx ||
    a.raw_ly !== b.raw_ly ||
    a.raw_rx !== b.raw_rx ||
    a.raw_ry !== b.raw_ry ||
    a.raw_l2 !== b.raw_l2 ||
    a.raw_r2 !== b.raw_r2 ||
    a.raw_buttons !== b.raw_buttons ||
    a.raw_special !== b.raw_special ||
    a.left_out.out_u8_x !== b.left_out.out_u8_x ||
    a.left_out.out_u8_y !== b.left_out.out_u8_y ||
    a.right_out.out_u8_x !== b.right_out.out_u8_x ||
    a.right_out.out_u8_y !== b.right_out.out_u8_y ||
    a.left_trigger_out.out_u8 !== b.left_trigger_out.out_u8 ||
    a.right_trigger_out.out_u8 !== b.right_trigger_out.out_u8 ||
    a.left_bumper_out.out_pressed !== b.left_bumper_out.out_pressed ||
    a.right_bumper_out.out_pressed !== b.right_bumper_out.out_pressed ||
    a.left_wave.length > 0 ||
    b.left_wave.length > 0 ||
    a.right_wave.length > 0 ||
    b.right_wave.length > 0 ||
    a.calibration?.phase !== b.calibration?.phase ||
    a.calibration?.neutral_progress !== b.calibration?.neutral_progress ||
    a.calibration?.rim_coverage_pct !== b.calibration?.rim_coverage_pct ||
    a.gyro_calibration?.active !== b.gyro_calibration?.active ||
    a.gyro_calibration?.collected !== b.gyro_calibration?.collected ||
    a.gyro_calibration?.done !== b.gyro_calibration?.done ||
    a.virtual_16bit_active !== b.virtual_16bit_active ||
    a.module_probe?.phase !== b.module_probe?.phase ||
    a.module_probe?.active_side !== b.module_probe?.active_side ||
    a.module_probe?.release_count !== b.module_probe?.release_count ||
    Math.round((a.module_probe?.idle_progress ?? 0) * 100) !== Math.round((b.module_probe?.idle_progress ?? 0) * 100) ||
    Math.round((a.module_probe?.sweep_coverage_pct ?? 0) * 10) !== Math.round((b.module_probe?.sweep_coverage_pct ?? 0) * 10) ||
    a.last_error !== b.last_error
  ) {
    return false;
  }
  if (activeTab.value === "settings" && settingsTab.value === "hardware") {
    const adl = a.left_hw_drift_lsb ?? [0, 0];
    const bdl = b.left_hw_drift_lsb ?? [0, 0];
    const adr = a.right_hw_drift_lsb ?? [0, 0];
    const bdr = b.right_hw_drift_lsb ?? [0, 0];
    if (
      Math.round(adl[0] * 100) !== Math.round(bdl[0] * 100) ||
      Math.round(adl[1] * 100) !== Math.round(bdl[1] * 100) ||
      Math.round(adr[0] * 100) !== Math.round(bdr[0] * 100) ||
      Math.round(adr[1] * 100) !== Math.round(bdr[1] * 100) ||
      a.hardware_switch_stats?.conditioned_buttons !== b.hardware_switch_stats?.conditioned_buttons ||
      a.hardware_switch_stats?.dropouts_bridged !== b.hardware_switch_stats?.dropouts_bridged ||
      a.hardware_switch_stats?.chatter_blocked !== b.hardware_switch_stats?.chatter_blocked ||
      a.hardware_switch_stats?.dpad_diagonals_blocked !== b.hardware_switch_stats?.dpad_diagonals_blocked ||
      a.hardware_switch_stats?.stick_clicks_blocked !== b.hardware_switch_stats?.stick_clicks_blocked ||
      Math.round((a.left_trigger_phase_lead_ms ?? 0) * 100) !== Math.round((b.left_trigger_phase_lead_ms ?? 0) * 100) ||
      Math.round((a.right_trigger_phase_lead_ms ?? 0) * 100) !== Math.round((b.right_trigger_phase_lead_ms ?? 0) * 100)
    ) {
      return false;
    }
  }
  if (activeTab.value === "sticks" && stickSection.value === "bitzones") {
    if (
      Math.round((a.left_out.active_bit_depth ?? 16) * 10) !== Math.round((b.left_out.active_bit_depth ?? 16) * 10) ||
      Math.round((a.right_out.active_bit_depth ?? 16) * 10) !== Math.round((b.right_out.active_bit_depth ?? 16) * 10) ||
      Math.round((a.left_out.combat_zone_blend ?? 0) * 100) !== Math.round((b.left_out.combat_zone_blend ?? 0) * 100) ||
      Math.round((a.right_out.combat_zone_blend ?? 0) * 100) !== Math.round((b.right_out.combat_zone_blend ?? 0) * 100)
    ) {
      return false;
    }
  }
  const al = a.lightbar_rgb;
  const bl = b.lightbar_rgb;
  if (!!al !== !!bl || (al && bl && (al[0] !== bl[0] || al[1] !== bl[1] || al[2] !== bl[2]))) {
    return false;
  }
  return !(a.gyro_out?.active || b.gyro_out?.active);
}

const saveStatus = ref<"saved" | "saving">("saved");
const selectedFilterPreset = ref<string>("");
const editingFilterName = ref(false);
const draftFilterName = ref("");

const actionToast = ref<{ id: number; text: string } | null>(null);
const appliedFlashKey = ref("");
let toastTimer: number | null = null;
let flashKeyTimer: number | null = null;

function notifyApplied(text: string, flashKey = "") {
  actionToast.value = { id: Date.now(), text };
  if (toastTimer !== null) window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    actionToast.value = null;
  }, 2300);
  if (flashKey) {
    appliedFlashKey.value = flashKey;
    if (flashKeyTimer !== null) window.clearTimeout(flashKeyTimer);
    flashKeyTimer = window.setTimeout(() => {
      appliedFlashKey.value = "";
    }, 1300);
  }
}

function formatTrigPct(norm: number): string {
  const pct = norm * 100;
  return pct < 2 || Math.abs(pct - Math.round(pct)) > 0.05
    ? `${pct.toFixed(1)}%`
    : `${Math.round(pct)}%`;
}

type FilterPresetEntry = NonNullable<ProfileStoreSnapshot["filter_presets"]>[number];
const filterPresetOptions = computed<FilterPresetEntry[]>(
  () => store.value?.filter_presets ?? []
);
const selectedFilterPresetObj = computed<FilterPresetEntry | null>(
  () => filterPresetOptions.value.find((p) => p.id === selectedFilterPreset.value) ?? null
);

let unlistenTelemetry: UnlistenFn | null = null;
let saveTimer: number | null = null;

const profile = computed<ProfileState | null>(() => {
  if (!store.value || store.value.profiles.length === 0) return null;
  return store.value.profiles[store.value.active_index] ?? store.value.profiles[0];
});

const DEFAULT_GYRO_CONFIG: GyroConfig = {
  enabled: false,
  output_mode: "stick_fusion",
  activation: "while_ads",
  space: "player_space",
  sens_x: 1.5,
  sens_y: 1.35,
  invert_x: false,
  invert_y: false,
  tightening_dps: 1.2,
  smoothing_ms: 0.0,
  accel_curve: 0.25,
  stick_max_dps: 140.0,
  stick_anti_deadzone: 0.06,
  stick_curve_power: 1.0,
  stick_blend_mode: "additive",
  mouse_counts_per_deg: 12.0,
  mouse_fov_scale: 0.75,
  auto_bias_drift: true,
  calibration: { bias_dps: [0, 0, 0], noise_rms_dps: 0, calibrated: false },
};

const DEFAULT_GYRO_OUT: GyroOutput = {
  active: false,
  route_mode: "off",
  gyro_dps: [0, 0, 0],
  accel_g: [0, 1, 0],
  rate_x_dps: 0,
  rate_y_dps: 0,
  stick_dx: 0,
  stick_dy: 0,
  mouse_dx: 0,
  mouse_dy: 0,
  tilt_pitch_deg: 0,
  tilt_roll_deg: 0,
  bias_dps: [0, 0, 0],
  sample_dt_ms: 0,
};

const DEFAULT_GYRO_CAL: GyroCalibrationSnapshot = {
  active: false,
  progress: 0,
  collected: 0,
  target: 0,
  bias_dps: [0, 0, 0],
  noise_rms_dps: 0,
  done: false,
};

const DEFAULT_LIGHTBAR_CONFIG: LightbarConfig = {
  mode: "static",
  color: [56, 189, 248],
  secondary: [252, 87, 94],
  brightness_pct: 85,
  speed_pct: 50,
  player_leds: 0x04,
};

const activeGyro = computed<GyroConfig>(() => {
  if (!profile.value) return { ...DEFAULT_GYRO_CONFIG };
  if (!profile.value.gyro) {
    profile.value.gyro = JSON.parse(JSON.stringify(DEFAULT_GYRO_CONFIG));
  }
  return profile.value.gyro!;
});

const activeLightbar = computed<LightbarConfig>(() => {
  if (!profile.value) return { ...DEFAULT_LIGHTBAR_CONFIG };
  if (!profile.value.lightbar) {
    profile.value.lightbar = JSON.parse(JSON.stringify(DEFAULT_LIGHTBAR_CONFIG));
  }
  return profile.value.lightbar!;
});

const DEFAULT_HARDWARE_MODULES: DualStickModuleConfig = {
  left: {
    kind: "gulikit_linear_tmr",
    linearity_bias: 0,
    diagonal_balance: 0,
    micro_stiction_comp: 0,
    idle_noise_lsb: 0,
    spring_recoil_damping: 1,
    phase_lag_comp_ms: 0,
    drift_track_lsb: 0,
  },
  right: {
    kind: "gulikit_linear_tmr",
    linearity_bias: 0,
    diagonal_balance: 0,
    micro_stiction_comp: 0,
    idle_noise_lsb: 0,
    spring_recoil_damping: 1,
    phase_lag_comp_ms: 0,
    drift_track_lsb: 0,
  },
  low_latency_8k_16bit: true,
};

const DEFAULT_HARDWARE_TRIGGERS: DualTriggerHardwareConfig = {
  left: {
    kind: "oem_pot_trigger",
    snap_binary: false,
    linearity_bias: 0,
    micro_stiction_comp: 0.03,
    idle_noise_lsb: 0.45,
    phase_lag_comp_ms: 0.35,
    spray_hold_ms: 4,
    post_release_chatter_ms: 2,
  },
  right: {
    kind: "oem_pot_trigger",
    snap_binary: false,
    linearity_bias: 0,
    micro_stiction_comp: 0.03,
    idle_noise_lsb: 0.45,
    phase_lag_comp_ms: 0.35,
    spray_hold_ms: 4,
    post_release_chatter_ms: 2,
  },
};

const DEFAULT_HARDWARE_SWITCHES: HardwareSwitchConfig = {
  bumpers: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
  face: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
  dpad: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
  stick_clicks: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
  dpad_strict_4way: false,
  l3_press_guard_ms: 0,
  r3_press_guard_ms: 0,
};

const activeHardwareModules = computed<DualStickModuleConfig>(
  () => store.value?.hardware_modules ?? DEFAULT_HARDWARE_MODULES
);

const activeHardwareTriggers = computed<DualTriggerHardwareConfig>(
  () => store.value?.hardware_triggers ?? DEFAULT_HARDWARE_TRIGGERS
);

const activeHardwareSwitches = computed<HardwareSwitchConfig>(
  () => store.value?.hardware_switches ?? DEFAULT_HARDWARE_SWITCHES
);

const TRIG_SHORT_TAGS: Record<TriggerModuleKind, string> = {
  oem_pot_trigger: "OEM Pot",
  hall_trigger: "Hall",
  mouse_click_trigger: "Clicky",
  raw_bypass: "Raw 1:1",
  custom: "Custom",
};

const SW_SHORT_TAGS: Record<SwitchModuleKind, string> = {
  oem_silicone_membrane: "OEM Silicone",
  microswitch_clicky: "Clicky Mod",
  worn_chatter_guard: "Worn Fix",
  raw_bypass: "Raw 1:1",
  custom: "Custom",
};

function trigShortTagForSide(side: StickSide): string {
  const m = side === "left" ? activeHardwareTriggers.value.left : activeHardwareTriggers.value.right;
  return TRIG_SHORT_TAGS[m.kind] ?? "Custom";
}

function switchGroupTag(key: "bumpers" | "face" | "dpad" | "stick_clicks"): string {
  return SW_SHORT_TAGS[activeHardwareSwitches.value[key].kind] ?? "Custom";
}

const MODULE_SHORT_TAGS: Record<AnalogModuleKind, string> = {
  gulikit_linear_tmr: "GuliKit",
  alps_pot_ori: "Pot Ori",
  ksilver_js13pro_plus: "JS13Pro+",
  aknes_hallpi_v7: "HallPi V7",
  ginfull_rs13_tmr: "RS13 TMR",
  standard_hall: "Hall Std",
  custom: "Custom",
};

function moduleShortTagForSide(side: StickSide): string {
  const m = side === "left" ? activeHardwareModules.value.left : activeHardwareModules.value.right;
  return MODULE_SHORT_TAGS[m.kind] ?? "Custom";
}

const modulesNavTag = computed(() => {
  const r = moduleShortTagForSide("right");
  return activeHardwareModules.value.low_latency_8k_16bit ? "16b · 8K" : r;
});

const lightbarNavTag = computed(() => {
  const m = profile.value?.lightbar?.mode ?? "static";
  if (m === "off") return t("lb.offTag");
  if (m === "static") return t("lb.staticTag");
  if (m === "breathing") return t("lb.breatheTag");
  if (m === "rainbow") return t("lb.rainbowTag");
  if (m === "dual_pulse") return t("lb.dualTag");
  return t("lb.reactiveTag");
});

const gyroOut = computed<GyroOutput>(() => telemetry.value?.gyro_out ?? DEFAULT_GYRO_OUT);
const gyroCal = computed<GyroCalibrationSnapshot>(() => telemetry.value?.gyro_calibration ?? DEFAULT_GYRO_CAL);

const gyroNavTag = computed(() => {
  const g = activeGyro.value;
  if (!g.enabled || g.output_mode === "off") return t("nav.offTag");
  if (g.output_mode === "stick_fusion") return t("nav.fusionTag");
  if (g.output_mode === "mouse_direct") return t("nav.mouseTag");
  return t("nav.hybridTag");
});

const activeStick = computed<StickConfig | null>(() => {
  if (!profile.value) return null;
  return activeSide.value === "left" ? profile.value.left_stick : profile.value.right_stick;
});

const activeTrigger = computed<TriggerConfig | null>(() => {
  if (!profile.value) return null;
  return activeSide.value === "left" ? profile.value.left_trigger : profile.value.right_trigger;
});

const DEFAULT_STICK_OUT = {
  raw_norm_x: 0,
  raw_norm_y: 0,
  filtered_norm_x: 0,
  filtered_norm_y: 0,
  out_norm_x: 0,
  out_norm_y: 0,
  out_u8_x: 128,
  out_u8_y: 128,
  r_raw: 0,
  r_normalized: 0,
  r_curved: 0,
  r_final: 0,
  snapbacks_blocked: 0,
  snapback_active: false,
  stick_velocity: 0,
  effective_rc_value: 0,
  raw_angle_deg: 0,
  out_angle_deg: 0,
};

const activeRaw = computed(() => {
  const t = telemetry.value;
  if (!t || t.raw_lx === undefined) return { x: 128, y: 128 };
  return activeSide.value === "left"
    ? { x: t.raw_lx, y: t.raw_ly }
    : { x: t.raw_rx, y: t.raw_ry };
});

const activeOutput = computed(() => {
  const t = telemetry.value;
  const out = activeSide.value === "left" ? t?.left_out : t?.right_out;
  return out ?? DEFAULT_STICK_OUT;
});

const pointAdjEngagedNow = computed(() => {
  const pa = pointAdj();
  if (!pa.enabled) return false;
  if (pa.mode === "always") return true;
  const t = telemetry.value;
  const ads = Boolean(t?.left_bumper_out?.held_pressed || t?.left_trigger_out?.held_actuated);
  const fire = Boolean(t?.right_bumper_out?.held_pressed || t?.right_trigger_out?.held_actuated);
  if (pa.mode === "while_ads") return ads;
  if (pa.mode === "while_firing") return fire;
  return ads && fire;
});

const activeWaveSamples = computed(() => {
  const t = telemetry.value;
  const wave = activeSide.value === "left" ? t?.left_wave : t?.right_wave;
  return wave ?? [];
});

const activeTriggerRaw = computed(() => {
  const t = telemetry.value;
  if (!t) return 0;
  return (activeSide.value === "left" ? t.raw_l2 : t.raw_r2) ?? 0;
});

const activeTriggerOut = computed(() => {
  const t = telemetry.value;
  const out = activeSide.value === "left" ? t?.left_trigger_out : t?.right_trigger_out;
  return (
    out ?? {
      raw_norm: 0,
      out_norm: 0,
      out_u8: 0,
      actuated: false,
      held_actuated: false,
      turbo_active: false,
    }
  );
});

const leftBumperOut = computed(() => {
  return (
    telemetry.value?.left_bumper_out ?? {
      raw_pressed: false,
      out_pressed: false,
      dropouts_bridged: 0,
      max_dropout_ms: 0,
    }
  );
});

const rightBumperOut = computed(() => {
  return (
    telemetry.value?.right_bumper_out ?? {
      raw_pressed: false,
      out_pressed: false,
      dropouts_bridged: 0,
      max_dropout_ms: 0,
    }
  );
});

const currentCurvaturePct = computed(() => {
  const mode = activeStick.value?.curve_mode;
  if (!mode || mode.type === "linear") return 0;
  return Math.round(mode.curvature * 100);
});

const currentTriggerCurvaturePct = computed(() => {
  const mode = activeTrigger.value?.curve_mode;
  if (!mode || mode.type === "linear") return 0;
  return Math.round(mode.curvature * 100);
});

async function refreshCurveSamples() {
  if (activeStick.value) {
    curveSamples.value = await invoke<CurvePoint[]>("sample_curve", {
      config: activeStick.value,
      steps: 101,
    });
  }
  if (activeTrigger.value) {
    triggerCurveSamples.value = await invoke<CurvePoint[]>("sample_trigger_curve", {
      config: activeTrigger.value,
      steps: 101,
    });
  }
}

function scheduleDiskSave() {
  saveStatus.value = "saving";
  if (saveTimer !== null) {
    window.clearTimeout(saveTimer);
  }
  saveTimer = window.setTimeout(async () => {
    saveTimer = null;
    await invoke("save_profiles");
    saveStatus.value = "saved";
  }, 250);
}

async function flushDiskSave() {
  if (hwThrottleTimer !== null && store.value?.hardware_modules) {
    window.clearTimeout(hwThrottleTimer);
    hwThrottleTimer = null;
    await syncHardwareModules(store.value.hardware_modules, true);
  }
  if (hwTrigThrottleTimer !== null && store.value?.hardware_triggers) {
    window.clearTimeout(hwTrigThrottleTimer);
    hwTrigThrottleTimer = null;
    await syncHardwareTriggers(store.value.hardware_triggers, true);
  }
  if (hwSwThrottleTimer !== null && store.value?.hardware_switches) {
    window.clearTimeout(hwSwThrottleTimer);
    hwSwThrottleTimer = null;
    await syncHardwareSwitches(store.value.hardware_switches, true);
  }
  if (saveTimer !== null) {
    window.clearTimeout(saveTimer);
    saveTimer = null;
    await invoke("save_profiles");
    saveStatus.value = "saved";
  }
}

async function syncStickConfig(immediate = false) {
  if (!activeStick.value) return;
  await invoke("update_stick_config", {
    side: activeSide.value,
    config: activeStick.value,
  });
  await refreshCurveSamples();
  if (immediate) {
    if (saveTimer !== null) {
      window.clearTimeout(saveTimer);
      saveTimer = null;
    }
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  } else {
    scheduleDiskSave();
  }
}

async function syncTriggerConfig(immediate = false) {
  if (!activeTrigger.value) return;
  await invoke("update_trigger_config", {
    side: activeSide.value,
    config: activeTrigger.value,
  });
  await refreshCurveSamples();
  if (immediate) {
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  } else {
    scheduleDiskSave();
  }
}

async function syncBumperSide(side: StickSide, immediate = false) {
  if (!profile.value) return;
  const cfg: BumperConfig = side === "left" ? profile.value.left_bumper : profile.value.right_bumper;
  await invoke("update_bumper_config", { side, config: cfg });
  if (immediate) {
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  } else {
    scheduleDiskSave();
  }
}

async function syncGyroConfig(immediate = false) {
  if (!profile.value) return;
  const cfg = activeGyro.value;
  await invoke("update_gyro_config", { config: cfg });
  if (immediate) {
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  } else {
    scheduleDiskSave();
  }
}

async function syncLightbarConfig(immediate = false) {
  if (!profile.value) return;
  const cfg = activeLightbar.value;
  await invoke("update_lightbar_config", { config: cfg });
  if (immediate) {
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  } else {
    scheduleDiskSave();
  }
}

let finishingGyroCal = false;
async function startGyroCalibration() {
  finishingGyroCal = false;
  await invoke("start_gyro_calibration");
}

async function cancelGyroCalibration() {
  await invoke("cancel_gyro_calibration");
}

async function finishGyroCalibration() {
  if (finishingGyroCal) return;
  finishingGyroCal = true;
  try {
    const updated = await invoke<GyroConfig>("finish_gyro_calibration");
    if (profile.value) {
      profile.value.gyro = updated;
    }
    notifyApplied("Gyro Still Bias Calibrated & Saved", "gyro-cal");
  } finally {
    finishingGyroCal = false;
  }
}

async function resetGyroCalibration() {
  const updated = await invoke<GyroConfig>("reset_gyro_calibration");
  if (profile.value) {
    profile.value.gyro = updated;
  }
  notifyApplied("Gyro Bias Reset", "gyro-reset");
}

function applyGyroPreset(preset: GyroPreset) {
  if (!profile.value) return;
  const prevCal = activeGyro.value.calibration;
  profile.value.gyro = {
    ...JSON.parse(JSON.stringify(preset.config)),
    calibration: { ...prevCal },
  };
  void syncGyroConfig(true);
  notifyApplied(`Gyro Applied: ${preset.name}`, `gyro-preset:${preset.id}`);
}

async function onSimulateGyro(pitchDps: number, yawDps: number, rollDps: number) {
  await invoke("set_simulated_gyro", { pitchDps, yawDps, rollDps });
}

async function onSwitchProfile(index: number, preferredSlotId?: SlotId) {
  await flushDiskSave();
  store.value = await invoke<ProfileStoreSnapshot>("switch_profile", { index });
  await refreshCurveSamples();
  const nextName = store.value.profiles[index]?.name ?? "";
  activeSlotId.value = resolveSlotForProfileSwitch(
    slotDeck.value,
    preferredSlotId ?? activeSlotId.value,
    nextName
  );
  notifyApplied(`Profile Active: ${nextName || "Profile"}`);
}

async function renameActiveProfileDirect(newName: string) {
  if (!store.value) return;
  const trimmed = newName.trim();
  if (!trimmed) return;
  const prevName = store.value.profiles[store.value.active_index]?.name;
  store.value = await invoke<ProfileStoreSnapshot>("rename_profile", {
    index: store.value.active_index,
    name: trimmed,
  });
  if (prevName && prevName !== trimmed) {
    profileGameMap.value = reconcileProfileGameMap(profileGameMap.value, {
      type: "rename",
      from: prevName,
      to: trimmed,
    });
    slotDeck.value = reconcileSlotDeck(
      slotDeck.value,
      { type: "rename", from: prevName, to: trimmed },
      store.value.profiles
    );
  }
  notifyApplied(`Renamed Profile: ${trimmed}`, "profile-rename");
}

async function applyQuickProfileKind(kind: string) {
  await flushDiskSave();
  store.value = await invoke<ProfileStoreSnapshot>("create_quick_profile", { kind });
  await refreshCurveSamples();
  activeSlotId.value = resolveSlotForProfileSwitch(
    slotDeck.value,
    activeSlotId.value,
    store.value.profiles[store.value.active_index]?.name ?? ""
  );
  notifyApplied(
    kind === "casual" ? "Created Casual Friendly (DS5)" : "Created FPS Aim Assist+",
    "profile-new"
  );
}

async function onCreateProfile() {
  await flushDiskSave();
  const prevName = profile.value?.name;
  const maxTreshold = (store.value?.profiles ?? []).reduce((acc, p) => {
    const m = /Steady Beam Treshold\s+(\d+)/i.exec(p.name);
    return m ? Math.max(acc, Number(m[1])) : acc;
  }, 0);
  const nextName = `Steady Beam Treshold ${maxTreshold + 1}`;
  store.value = await invoke<ProfileStoreSnapshot>("create_profile", {
    name: nextName,
  });
  if (prevName) {
    profileGameMap.value = reconcileProfileGameMap(profileGameMap.value, {
      type: "clone",
      from: prevName,
      to: nextName,
    });
  }
  await refreshCurveSamples();
  activeSlotId.value = resolveSlotForProfileSwitch(
    slotDeck.value,
    activeSlotId.value,
    store.value.profiles[store.value.active_index]?.name ?? ""
  );
  notifyApplied(`Created Profile: ${nextName}`, "profile-new");
}

async function onCloneProfileAt(index: number) {
  await flushDiskSave();
  const srcName = store.value?.profiles[index]?.name;
  if (!store.value || !srcName) return;
  if (store.value.active_index !== index) {
    store.value = await invoke<ProfileStoreSnapshot>("switch_profile", { index });
  }
  const base = srcName.replace(/\s+Copy(\s+\d+)?$/i, "");
  let copyIdx = 2;
  let candidate = `${base} Copy`;
  const existing = new Set(store.value.profiles.map((p) => p.name));
  while (existing.has(candidate)) {
    candidate = `${base} Copy ${copyIdx++}`;
  }
  const prevCount = store.value.profiles.length;
  store.value = await invoke<ProfileStoreSnapshot>("create_profile", { name: candidate });
  await refreshCurveSamples();
  activeSlotId.value = resolveSlotForProfileSwitch(
    slotDeck.value,
    activeSlotId.value,
    store.value.profiles[store.value.active_index]?.name ?? ""
  );
  if (store.value.profiles.length <= prevCount) {
    return;
  }
  profileGameMap.value = reconcileProfileGameMap(profileGameMap.value, {
    type: "clone",
    from: srcName,
    to: candidate,
  });
  notifyApplied(`Cloned Profile: ${candidate}`, "profile-new");
}

async function onDeleteProfile() {
  if (!store.value || store.value.profiles.length <= 1) return;
  const deletedName = store.value.profiles[store.value.active_index]?.name ?? "";
  store.value = await invoke<ProfileStoreSnapshot>("delete_profile", {
    index: store.value.active_index,
  });
  if (deletedName) {
    const remainingNames = store.value.profiles.map((p) => p.name);
    profileGameMap.value = reconcileProfileGameMap(profileGameMap.value, {
      type: "delete",
      name: deletedName,
      remainingNames,
    });
    slotDeck.value = reconcileSlotDeck(
      slotDeck.value,
      { type: "delete", name: deletedName, remainingNames },
      store.value.profiles
    );
    activeSlotId.value = resolveSlotForProfileSwitch(
      slotDeck.value,
      activeSlotId.value,
      store.value.profiles[store.value.active_index]?.name ?? ""
    );
  }
  await refreshCurveSamples();
  notifyApplied("Profile Deleted", "profile-del");
}

async function switchSide(side: StickSide) {
  activeSide.value = side;
  await refreshCurveSamples();
}

async function selectStickChannel(side: StickSide) {
  activeTab.value = "sticks";
  await switchSide(side);
}

const rcSummaryText = computed(() => {
  const rc = activeStick.value?.rc_filter;
  if (!rc || !rc.enabled) return "Bypass";
  if (rc.mode === "advanced") return `${rc.idle_value} → ${rc.max_speed_value}`;
  return `${rc.filter_value}`;
});

const snapSummaryText = computed(() => {
  const sb = activeStick.value?.snapback_filter;
  if (!sb || !sb.enabled) return "Off";
  return sb.mode === "advanced" ? `${sb.sensitivity} / ${sb.time_ticks * 3}ms` : `Str ${sb.strength}`;
});

const angleSummaryText = computed(() => {
  const ang = activeStick.value?.angle_correction;
  if (!ang || !ang.enabled) return "Identity 1:1";
  if (ang.angle_snap !== "off") return `${ang.angle_snap} ±${ang.snap_width}°`;
  const h = ang.basic_map?.[2]?.deadzone ?? 0;
  return h > 0 ? `Horiz ±${h}°` : `Offset ${ang.angle_offset}°`;
});

async function setOutputMode(mode: OutputMode) {
  if (!profile.value) return;
  profile.value.output_mode = mode;
  await invoke("set_output_mode", { mode });
  saveStatus.value = "saved";
  notifyApplied(`Output Mode: ${mode === "virtual_ds4" ? "Virtual DS4" : "Pass-Thru"}`);
}

function selectCurveKind(kind: "linear" | "concave" | "convex" | "custom") {
  if (!activeStick.value) return;
  const prevCurv =
    activeStick.value.curve_mode.type === "linear" ? 0.55 : activeStick.value.curve_mode.curvature;
  if (kind === "linear") {
    activeStick.value.curve_mode = { type: "linear" };
  } else if (kind === "custom") {
    activeStick.value.curve_mode = { type: "custom", curvature: 1.0 };
  } else {
    activeStick.value.curve_mode = { type: kind, curvature: prevCurv || 0.55 };
  }
  syncStickConfig(true);
  notifyApplied(`Stick Curve Mode: ${kind}`);
}

function updateCurvature(pct: number) {
  if (!activeStick.value || activeStick.value.curve_mode.type === "linear") return;
  activeStick.value.curve_mode = {
    ...activeStick.value.curve_mode,
    curvature: Math.round(pct) / 100,
  };
  syncStickConfig(false);
}

function selectTriggerCurveKind(kind: "linear" | "concave" | "convex" | "custom") {
  if (!activeTrigger.value) return;
  const prevCurv =
    activeTrigger.value.curve_mode.type === "linear"
      ? 0.55
      : activeTrigger.value.curve_mode.curvature;
  if (kind === "linear") {
    activeTrigger.value.curve_mode = { type: "linear" };
  } else if (kind === "custom") {
    activeTrigger.value.curve_mode = { type: "custom", curvature: 1.0 };
  } else {
    activeTrigger.value.curve_mode = { type: kind, curvature: prevCurv || 0.55 };
  }
  syncTriggerConfig(true);
  notifyApplied(`Trigger Curve Mode: ${kind}`);
}

function updateTriggerCurvature(pct: number) {
  if (!activeTrigger.value || activeTrigger.value.curve_mode.type === "linear") return;
  activeTrigger.value.curve_mode = {
    ...activeTrigger.value.curve_mode,
    curvature: Math.round(pct) / 100,
  };
  syncTriggerConfig(false);
}

function onTriggerInitialChange(val: number) {
  if (!activeTrigger.value) return;
  activeTrigger.value.actuation_point = val;
  if ((activeTrigger.value.fixed_max ?? val) < val) {
    activeTrigger.value.fixed_max = val;
  }
  syncTriggerConfig(false);
}

function onTriggerMaxChange(val: number) {
  if (!activeTrigger.value) return;
  activeTrigger.value.fixed_max = Math.max(val, activeTrigger.value.actuation_point);
  syncTriggerConfig(false);
}

async function applyTriggerPreset(
  kind:
    | "feather_stock"
    | "feather_short"
    | "fast_analog"
    | "clicky_hair"
    | "rapid_trigger"
    | "turbo_r2_30hz"
    | "stock"
) {
  if (!profile.value) return;
  for (const trig of [profile.value.left_trigger, profile.value.right_trigger]) {
    trig.turbo_enabled = false;
    trig.continuous_trigger = false;
  }
  if (kind === "feather_stock") {
    for (const trig of [profile.value.left_trigger, profile.value.right_trigger]) {
      trig.hair_mode = "fixed";
      trig.actuation_point = 0.008;
      trig.fixed_max = 0.008;
      trig.deadzone.inner = 0.0;
      trig.deadzone.outer = 0.98;
      trig.deadzone.anti_inner = 0.0;
      trig.deadzone.anti_outer = 1.0;
      trig.curve_mode = { type: "linear" };
      trig.physical_stop = "off";
      trig.hysteresis = 0.004;
      trig.min_pulse_ms = 14;
      trig.release_hold_ms = 8;
    }
  } else if (kind === "feather_short") {
    for (const trig of [profile.value.left_trigger, profile.value.right_trigger]) {
      trig.hair_mode = "fixed";
      trig.actuation_point = 0.01;
      trig.fixed_max = 0.12;
      trig.deadzone.inner = 0.0;
      trig.deadzone.outer = 0.98;
      trig.deadzone.anti_inner = 0.45;
      trig.deadzone.anti_outer = 1.0;
      trig.curve_mode = { type: "convex", curvature: 0.70 };
      trig.physical_stop = "off";
      trig.hysteresis = 0.005;
      trig.min_pulse_ms = 12;
      trig.release_hold_ms = 8;
    }
  } else if (kind === "fast_analog") {
    for (const trig of [profile.value.left_trigger, profile.value.right_trigger]) {
      trig.hair_mode = "off";
      trig.deadzone.inner = 0.0;
      trig.deadzone.outer = 0.90;
      trig.deadzone.anti_inner = 0.40;
      trig.deadzone.anti_outer = 1.0;
      trig.curve_mode = { type: "convex", curvature: 0.75 };
      trig.physical_stop = "off";
      trig.hysteresis = 0.004;
      trig.min_pulse_ms = 10;
      trig.release_hold_ms = 6;
    }
  } else if (kind === "clicky_hair") {
    for (const trig of [profile.value.left_trigger, profile.value.right_trigger]) {
      trig.hair_mode = "fixed";
      trig.actuation_point = 0.02;
      trig.fixed_max = 0.02;
      trig.deadzone.inner = 0.01;
      trig.deadzone.outer = 0.98;
      trig.deadzone.anti_inner = 0.0;
      trig.deadzone.anti_outer = 1.0;
      trig.physical_stop = "clicky_snap";
      trig.hysteresis = 0.005;
      trig.min_pulse_ms = 10;
      trig.release_hold_ms = 6;
    }
  } else if (kind === "rapid_trigger") {
    const l2 = profile.value.left_trigger;
    l2.hair_mode = "fixed";
    l2.actuation_point = 0.01;
    l2.fixed_max = 0.01;
    l2.deadzone.inner = 0.0;
    l2.physical_stop = "off";
    l2.hysteresis = 0.005;
    l2.min_pulse_ms = 12;
    l2.release_hold_ms = 8;

    const r2 = profile.value.right_trigger;
    r2.hair_mode = "adaptive";
    r2.actuation_point = 0.01;
    r2.fixed_max = 0.01;
    r2.rapid_press_delta = 0.02;
    r2.rapid_release_delta = 0.06;
    r2.deadzone.inner = 0.0;
    r2.physical_stop = "off";
    r2.hysteresis = 0.005;
    r2.min_pulse_ms = 10;
    r2.release_hold_ms = 0;
  } else if (kind === "turbo_r2_30hz") {
    const l2 = profile.value.left_trigger;
    l2.hair_mode = "fixed";
    l2.actuation_point = 0.008;
    l2.fixed_max = 0.008;
    l2.deadzone.inner = 0.0;
    l2.deadzone.outer = 0.98;
    l2.deadzone.anti_inner = 0.0;
    l2.deadzone.anti_outer = 1.0;
    l2.curve_mode = { type: "linear" };
    l2.physical_stop = "off";
    l2.hysteresis = 0.004;
    l2.min_pulse_ms = 12;
    l2.release_hold_ms = 8;

    const r2 = profile.value.right_trigger;
    r2.hair_mode = "fixed";
    r2.actuation_point = 0.01;
    r2.fixed_max = 0.01;
    r2.deadzone.inner = 0.0;
    r2.deadzone.outer = 0.98;
    r2.deadzone.anti_inner = 0.0;
    r2.deadzone.anti_outer = 1.0;
    r2.curve_mode = { type: "linear" };
    r2.physical_stop = "off";
    r2.hysteresis = 0.004;
    r2.min_pulse_ms = 0;
    r2.release_hold_ms = 0;
    r2.turbo_enabled = true;
    r2.turbo_rate_hz = 30;
    r2.turbo_duty_pct = 50;
    r2.continuous_trigger = false;
    activeSide.value = "right";
  } else {
    for (const trig of [profile.value.left_trigger, profile.value.right_trigger]) {
      trig.hair_mode = "off";
      trig.deadzone.inner = 0.02;
      trig.deadzone.outer = 0.98;
      trig.deadzone.anti_inner = 0.0;
      trig.deadzone.anti_outer = 1.0;
      trig.curve_mode = { type: "linear" };
      trig.physical_stop = "off";
      trig.hysteresis = 0.005;
      trig.min_pulse_ms = 0;
      trig.release_hold_ms = 0;
    }
  }

  await invoke("update_trigger_config", { side: "left", config: profile.value.left_trigger });
  await invoke("update_trigger_config", { side: "right", config: profile.value.right_trigger });
  await refreshCurveSamples();
  saveStatus.value = "saving";
  await invoke("save_profiles");
  saveStatus.value = "saved";
  const trigLabels = {
    feather_stock: "Feather Stock DS5 (0.8%)",
    feather_short: "Short-Stroke (1–12%)",
    fast_analog: "Zero-Delay Analog",
    clicky_hair: "Clicky Hair (2%)",
    rapid_trigger: "Rapid Trigger (R2)",
    turbo_r2_30hz: "R2 Turbo 30 Hz (Semi → Auto)",
    stock: "Stock Raw",
  } as const;
  notifyApplied(`Trigger Applied: ${trigLabels[kind]}`, `trigger-preset:${kind}`);
}

async function applyBumperPreset(kind: "raw_0ms" | "l1_r1_shooter" | "antidrop_light" | "antidrop_strong" | "turbo_r1_30hz") {
  if (!profile.value) return;
  if (kind === "l1_r1_shooter") {
    const l1 = profile.value.left_bumper;
    l1.stabilizer_enabled = true;
    l1.press_deadzone_ms = 0;
    l1.anti_deadzone_ms = 8;
    l1.release_hold_ms = 4;
    l1.chatter_guard_ms = 0;
    l1.turbo_enabled = false;
    l1.continuous_trigger = false;

    const r1 = profile.value.right_bumper;
    r1.stabilizer_enabled = true;
    r1.press_deadzone_ms = 0;
    r1.anti_deadzone_ms = 14;
    r1.release_hold_ms = 8;
    r1.chatter_guard_ms = 2;
    r1.turbo_enabled = false;
    r1.continuous_trigger = false;
  } else if (kind === "turbo_r1_30hz") {
    const l1 = profile.value.left_bumper;
    l1.stabilizer_enabled = true;
    l1.press_deadzone_ms = 0;
    l1.anti_deadzone_ms = 8;
    l1.release_hold_ms = 4;
    l1.chatter_guard_ms = 0;
    l1.turbo_enabled = false;
    l1.continuous_trigger = false;

    const r1 = profile.value.right_bumper;
    r1.stabilizer_enabled = false;
    r1.press_deadzone_ms = 0;
    r1.anti_deadzone_ms = 0;
    r1.release_hold_ms = 0;
    r1.chatter_guard_ms = 0;
    r1.turbo_enabled = true;
    r1.turbo_rate_hz = 30;
    r1.turbo_duty_pct = 50;
    r1.continuous_trigger = false;
  } else {
    for (const bump of [profile.value.left_bumper, profile.value.right_bumper]) {
      bump.turbo_enabled = false;
      bump.continuous_trigger = false;
      if (kind === "raw_0ms") {
        bump.stabilizer_enabled = false;
        bump.press_deadzone_ms = 0;
        bump.anti_deadzone_ms = 0;
        bump.release_hold_ms = 0;
        bump.chatter_guard_ms = 0;
      } else if (kind === "antidrop_light") {
        bump.stabilizer_enabled = true;
        bump.press_deadzone_ms = 0;
        bump.anti_deadzone_ms = 12;
        bump.release_hold_ms = 6;
        bump.chatter_guard_ms = 0;
      } else {
        bump.stabilizer_enabled = true;
        bump.press_deadzone_ms = 0;
        bump.anti_deadzone_ms = 20;
        bump.release_hold_ms = 16;
        bump.chatter_guard_ms = 2;
      }
    }
  }
  await invoke("update_bumper_config", { side: "left", config: profile.value.left_bumper });
  await invoke("update_bumper_config", { side: "right", config: profile.value.right_bumper });
  saveStatus.value = "saving";
  await invoke("save_profiles");
  saveStatus.value = "saved";
  const bumperLabels = {
    raw_0ms: "Pure Raw (0 ms)",
    l1_r1_shooter: "L1 Aim + R1 Shoot",
    antidrop_light: "Responsive Firing",
    antidrop_strong: "Heavy Anti-Drop",
    turbo_r1_30hz: "R1 Turbo 30 Hz (Semi → Auto)",
  } as const;
  notifyApplied(`Bumper Applied: ${bumperLabels[kind]}`, `bumper-preset:${kind}`);
}

async function applyPreset(preset: CurvePreset) {
  if (!activeStick.value) return;
  activeStick.value.curve_mode = { ...preset.curve_mode };
  activeStick.value.control_points = preset.control_points.map((p) => ({ ...p }));
  await syncStickConfig(true);
  notifyApplied(`Curve Applied: ${preset.name}`, `curve-preset:${preset.id}`);
}

function isCurvePresetActive(preset: CurvePreset): boolean {
  const s = activeStick.value;
  if (!s || s.curve_mode.type !== preset.curve_mode.type) return false;
  if (preset.curve_mode.type !== "custom") return true;
  if (s.control_points.length !== preset.control_points.length) return false;
  return preset.control_points.every(
    (p, i) =>
      Math.abs(p.x - s.control_points[i].x) < 0.005 &&
      Math.abs(p.y - s.control_points[i].y) < 0.005
  );
}

async function calibrateCenter() {
  const updated = await invoke<StickConfig>("calibrate_center", { side: activeSide.value });
  if (!profile.value) return;
  if (activeSide.value === "left") {
    profile.value.left_stick = updated;
  } else {
    profile.value.right_stick = updated;
  }
  await refreshCurveSamples();
  saveStatus.value = "saved";
  notifyApplied(
    `Center Zeroed (${activeSide.value === "left" ? "Left Stick" : "Right Stick"})`,
    "zero-center"
  );
}

function applyCalibratedStick(side: StickSide, updated: StickConfig) {
  if (!profile.value) return;
  if (side === "left") profile.value.left_stick = updated;
  else profile.value.right_stick = updated;
}

async function syncStickSide(side: StickSide, immediate = false) {
  if (!profile.value) return;
  const cfg = side === "left" ? profile.value.left_stick : profile.value.right_stick;
  await invoke("update_stick_config", { side, config: cfg });
  await refreshCurveSamples();
  if (immediate) {
    saveStatus.value = "saving";
    await invoke("save_profiles");
    saveStatus.value = "saved";
  } else {
    saveStatus.value = "saving";
    if (saveTimer !== null) window.clearTimeout(saveTimer);
    saveTimer = window.setTimeout(async () => {
      await invoke("save_profiles");
      saveStatus.value = "saved";
    }, 280);
  }
}

async function startCalibration(side: StickSide) {
  activeSide.value = side;
  await invoke("start_stick_calibration", { side });
}

async function advanceCalibration() {
  await invoke("advance_stick_calibration");
}

async function finishCalibration() {
  const targetSide = telemetry.value?.calibration?.active_side ?? activeSide.value;
  const updated = await invoke<StickConfig>("finish_stick_calibration");
  applyCalibratedStick(targetSide, updated);
  await refreshCurveSamples();
  saveStatus.value = "saved";
  notifyApplied(
    `Calibration Saved (${targetSide === "left" ? "Left Stick" : "Right Stick"})`,
    "cal-finish"
  );
}

async function cancelCalibration() {
  await invoke("cancel_stick_calibration");
  notifyApplied("Calibration Cancelled");
}

async function resetCalibration(side: StickSide) {
  const updated = await invoke<StickConfig>("reset_stick_calibration", { side });
  applyCalibratedStick(side, updated);
  await refreshCurveSamples();
  saveStatus.value = "saved";
  notifyApplied(`Calibration Reset (${side === "left" ? "Left Stick" : "Right Stick"})`);
}

let hwSyncSeq = 0;
let hwThrottleTimer: number | null = null;
let hwTrigSeq = 0;
let hwTrigThrottleTimer: number | null = null;
let hwSwSeq = 0;
let hwSwThrottleTimer: number | null = null;
let finishingModuleProbe = false;

async function syncHardwareModules(next: DualStickModuleConfig, immediate = false) {
  if (store.value) {
    store.value = { ...store.value, hardware_modules: next };
  }
  const seq = ++hwSyncSeq;
  const run = async () => {
    saveStatus.value = "saving";
    try {
      const snap = await invoke<ProfileStoreSnapshot>("update_hardware_modules", { config: next });
      if (seq === hwSyncSeq && store.value) {
        store.value.hardware_modules = snap.hardware_modules ?? next;
        saveStatus.value = "saved";
      }
    } catch (err) {
      saveStatus.value = "saved";
      notifyApplied(`Module Update Error: ${String(err)}`);
    }
  };
  if (hwThrottleTimer !== null) {
    window.clearTimeout(hwThrottleTimer);
    hwThrottleTimer = null;
  }
  if (immediate) {
    await run();
  } else {
    hwThrottleTimer = window.setTimeout(() => {
      hwThrottleTimer = null;
      void run();
    }, 45);
  }
}

async function syncHardwareTriggers(next: DualTriggerHardwareConfig, immediate = false) {
  if (store.value) {
    store.value = { ...store.value, hardware_triggers: next };
  }
  const seq = ++hwTrigSeq;
  const run = async () => {
    saveStatus.value = "saving";
    try {
      const snap = await invoke<ProfileStoreSnapshot>("update_hardware_triggers", { config: next });
      if (seq === hwTrigSeq && store.value) {
        store.value.hardware_triggers = snap.hardware_triggers ?? next;
        saveStatus.value = "saved";
      }
    } catch (err) {
      saveStatus.value = "saved";
      notifyApplied(`Trigger Hardware Save Error: ${String(err)}`);
    }
  };
  if (hwTrigThrottleTimer !== null) {
    window.clearTimeout(hwTrigThrottleTimer);
    hwTrigThrottleTimer = null;
  }
  if (immediate) {
    await run();
  } else {
    hwTrigThrottleTimer = window.setTimeout(() => {
      hwTrigThrottleTimer = null;
      void run();
    }, 45);
  }
}

async function syncHardwareSwitches(next: HardwareSwitchConfig, immediate = false) {
  if (store.value) {
    store.value = { ...store.value, hardware_switches: next };
  }
  const seq = ++hwSwSeq;
  const run = async () => {
    saveStatus.value = "saving";
    try {
      const snap = await invoke<ProfileStoreSnapshot>("update_hardware_switches", { config: next });
      if (seq === hwSwSeq && store.value) {
        store.value.hardware_switches = snap.hardware_switches ?? next;
        saveStatus.value = "saved";
      }
    } catch (err) {
      saveStatus.value = "saved";
      notifyApplied(`Switch Hardware Save Error: ${String(err)}`);
    }
  };
  if (hwSwThrottleTimer !== null) {
    window.clearTimeout(hwSwThrottleTimer);
    hwSwThrottleTimer = null;
  }
  if (immediate) {
    await run();
  } else {
    hwSwThrottleTimer = window.setTimeout(() => {
      hwSwThrottleTimer = null;
      void run();
    }, 45);
  }
}

async function resetHardwareSwitchStats() {
  await invoke("reset_hardware_switch_stats");
}

async function startModuleProbe(side: StickSide) {
  lastModuleProbeResult.value = null;
  await invoke("start_module_probe", { side });
  notifyApplied(`Module Auto-Detect Started (${side === "right" ? "Right" : "Left"})`);
}

async function advanceModuleProbe() {
  await invoke("advance_module_probe");
}

async function cancelModuleProbe() {
  await invoke("cancel_module_probe");
  notifyApplied("Module Auto-Detect Cancelled");
}

async function finishModuleProbe() {
  if (finishingModuleProbe) return;
  finishingModuleProbe = true;
  try {
    const res = await invoke<ModuleProbeResult>("finish_module_probe");
    lastModuleProbeResult.value = res;
    notifyApplied(`Detected: ${MODULE_SHORT_TAGS[res.recommended_kind]} (${res.confidence_pct}%)`, "hw-probe-done");
  } catch (err) {
    notifyApplied(`Probe Error: ${String(err)}`);
  } finally {
    finishingModuleProbe = false;
  }
}

async function onSimulateStick(rawX: number, rawY: number) {
  await invoke("set_simulated_stick", { side: activeSide.value, rawX, rawY });
}

async function onResetSim() {
  await invoke("set_simulated_stick", { side: activeSide.value, rawX: 128, rawY: 128 });
}

function resetRcFilter() {
  if (!activeStick.value) return;
  activeStick.value.rc_filter = {
    enabled: true,
    mode: activeStick.value.rc_filter.mode,
    filter_value: 0,
    idle_value: -400,
    p1_vel: 5,
    p1_value: -370,
    p2_vel: 10,
    p2_value: -350,
    max_speed_value: -320,
    time_constant_ms: 8.0,
    micro_threshold: 0.012,
  };
  void syncStickConfig(true);
  notifyApplied("RC Filter Reset to Default", "reset-rc");
}

function resetSnapbackFilter() {
  if (!activeStick.value) return;
  activeStick.value.snapback_filter = {
    enabled: false,
    mode: activeStick.value.snapback_filter.mode,
    strength: 16,
    sensitivity: 16,
    time_ticks: 5,
    rc_filter: 16,
  };
  void syncStickConfig(true);
  notifyApplied("Snapback Filter Reset", "reset-sb");
}

function resetAllStickFilters() {
  if (!activeStick.value) return;
  activeStick.value.rc_filter = {
    enabled: true,
    mode: "simple",
    filter_value: 0,
    idle_value: -400,
    p1_vel: 5,
    p1_value: -370,
    p2_vel: 10,
    p2_value: -350,
    max_speed_value: -320,
    time_constant_ms: 8.0,
    micro_threshold: 0.012,
  };
  activeStick.value.snapback_filter = {
    enabled: false,
    mode: "simple",
    strength: 16,
    sensitivity: 16,
    time_ticks: 5,
    rc_filter: 16,
  };
  void syncStickConfig(true);
  notifyApplied("All RC & Snapback Filters Reset", "reset-all-filters");
}

function pointAdj() {
  if (!activeStick.value) {
    return { enabled: false, x_offset: 0, y_offset: 0, mode: "always" as const };
  }
  if (!activeStick.value.point_adjustment) {
    activeStick.value.point_adjustment = {
      enabled: false,
      x_offset: 0,
      y_offset: 0,
      mode: "always",
    };
  }
  return activeStick.value.point_adjustment;
}

function nudgePointAdj(dx: number, dy: number) {
  const pa = pointAdj();
  pa.enabled = true;
  pa.x_offset = Math.round(Math.max(-0.20, Math.min(0.20, pa.x_offset + dx)) * 10000) / 10000;
  pa.y_offset = Math.round(Math.max(-0.20, Math.min(0.20, pa.y_offset + dy)) * 10000) / 10000;
  void syncStickConfig(true);
  notifyApplied(`Point Adj: X ${(pa.x_offset * 100).toFixed(2)}% · Y ${(pa.y_offset * 100).toFixed(2)}%`);
}

function resetPointAdj() {
  const pa = pointAdj();
  pa.x_offset = 0;
  pa.y_offset = 0;
  void syncStickConfig(true);
  notifyApplied("Point Adjustment Reset (0%)", "point-reset");
}

function formatPointPct(v: number, posLabel: string, negLabel: string) {
  const pct = (Math.abs(v) * 100).toFixed(2);
  if (Math.abs(v) < 1e-4) return "0.00%";
  return `${pct}% ${v > 0 ? posLabel : negLabel}`;
}

async function resetFilterStats() {
  await invoke("reset_stick_filter_stats");
}

function applyFilterPreset(presetId: string) {
  if (!activeStick.value) return;
  const preset = filterPresetOptions.value.find((p) => p.id === presetId);
  if (!preset) return;
  activeStick.value.rc_filter = { ...preset.rc_filter };
  activeStick.value.snapback_filter = { ...preset.snapback_filter };

  const kind = preset.builtin_kind ?? "";
  if (kind === "bypass") {
    activeStick.value.anti_jitter = 0;
  } else if (kind === "sharp_sticky_aa") {
    activeStick.value.shaping = "circular";
    activeStick.value.deadzone.mode = "radial";
    activeStick.value.deadzone.inner = 0.011;
    activeStick.value.deadzone.outer = 1.0;
    activeStick.value.deadzone.anti_inner = 0.010;
    activeStick.value.deadzone.anti_outer = 1.0;
    activeStick.value.quantization_bits = 12;
    activeStick.value.curve_mode = { type: "linear" };
    activeStick.value.anti_jitter = 0.08;
    activeStick.value.aa_boost = 0.78;
    activeStick.value.x_scale = 0.96;
    activeStick.value.y_scale = 1.12;
    activeStick.value.angle_correction.enabled = false;
    activeStick.value.point_adjustment = {
      enabled: true,
      x_offset: 0.0,
      y_offset: 0.018,
      mode: "while_firing",
    };
  } else if (kind === "revzenant_9bit") {
    activeStick.value.shaping = "circular";
    activeStick.value.deadzone.mode = "radial";
    activeStick.value.deadzone.inner = 0.004;
    activeStick.value.deadzone.outer = 1.0;
    activeStick.value.deadzone.anti_inner = 0.008;
    activeStick.value.deadzone.anti_outer = 1.0;
    activeStick.value.quantization_bits = 9;
    activeStick.value.curve_mode = { type: "custom", curvature: 0.75 };
    activeStick.value.control_points = [
      { x: 0.102, y: 0.161 },
      { x: 0.192, y: 0.282 },
      { x: 0.298, y: 0.420 },
      { x: 0.400, y: 0.549 },
      { x: 0.522, y: 0.616 },
      { x: 0.596, y: 0.694 },
      { x: 0.651, y: 0.773 },
      { x: 0.710, y: 0.871 },
    ];
    activeStick.value.anti_jitter = 0.10;
    activeStick.value.x_scale = 0.96;
    activeStick.value.y_scale = 1.12;
    activeStick.value.angle_correction.enabled = false;
    activeStick.value.point_adjustment = {
      enabled: true,
      x_offset: 0.0,
      y_offset: 0.048,
      mode: "while_firing",
    };
    if (profile.value && activeSide.value === "right") {
      // Keep Left Stick cleanly Linear Circle with 0% drift so strafe timing stays neutral.
      const ls = profile.value.left_stick;
      ls.shaping = "circular";
      ls.deadzone.mode = "radial";
      ls.deadzone.inner = 0.0;
      ls.deadzone.outer = 1.0;
      ls.deadzone.anti_inner = 0.0;
      ls.deadzone.anti_outer = 1.0;
      ls.curve_mode = { type: "linear" };
      ls.x_scale = 1.0;
      ls.y_scale = 1.0;
      ls.angle_correction.enabled = false;
      ls.point_adjustment = {
        enabled: false,
        x_offset: 0.0,
        y_offset: 0.0,
        mode: "always",
      };
      void invoke("update_stick_config", { side: "left", config: ls });
    }
  } else if (kind === "beam_t4") {
    activeStick.value.quantization_bits = 12;
    activeStick.value.deadzone.inner = 0.0080;
    activeStick.value.deadzone.anti_inner = 0.0122;
    activeStick.value.curve_mode = { type: "custom", curvature: 0.60 };
    activeStick.value.control_points = [
      { x: 0.16, y: 0.150 },
      { x: 0.36, y: 0.36 },
      { x: 0.68, y: 0.75 },
    ];
    activeStick.value.anti_jitter = 0.135;
    activeStick.value.x_scale = 0.985;
    activeStick.value.y_scale = 1.13;
    activeStick.value.point_adjustment = {
      enabled: true,
      x_offset: 0.0,
      y_offset: 0.030,
      mode: "always",
    };
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 1.20;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 1.20;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "beam_t6") {
    activeStick.value.quantization_bits = 12;
    activeStick.value.deadzone.inner = 0.0068;
    activeStick.value.deadzone.anti_inner = 0.0098;
    activeStick.value.curve_mode = { type: "linear" };
    activeStick.value.anti_jitter = 0.095;
    activeStick.value.x_scale = 0.985;
    activeStick.value.y_scale = 1.09;
    activeStick.value.point_adjustment = {
      enabled: true,
      x_offset: 0.0,
      y_offset: 0.026,
      mode: "always",
    };
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 0.72;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 0.72;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "beam_t5") {
    activeStick.value.quantization_bits = 12;
    activeStick.value.deadzone.inner = 0.0066;
    activeStick.value.deadzone.anti_inner = 0.0092;
    activeStick.value.curve_mode = { type: "linear" };
    activeStick.value.anti_jitter = 0.095;
    activeStick.value.x_scale = 0.98;
    activeStick.value.y_scale = 1.10;
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 0.65;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 0.65;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "koyful_43") {
    activeStick.value.quantization_bits = 8;
    activeStick.value.deadzone.inner = 0.008;
    activeStick.value.deadzone.anti_inner = 0.012;
    activeStick.value.curve_mode = { type: "linear" };
    activeStick.value.anti_jitter = 0.16;
    activeStick.value.x_scale = 0.95;
    activeStick.value.y_scale = 1.10;
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 1.0;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 1.2;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "tmr_midbeam") {
    activeStick.value.quantization_bits = 12;
    activeStick.value.deadzone.inner = 0.008;
    activeStick.value.deadzone.anti_inner = 0.008;
    activeStick.value.curve_mode = { type: "linear" };
    activeStick.value.anti_jitter = 0.22;
    activeStick.value.x_scale = 0.94;
    activeStick.value.y_scale = 1.12;
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 2.0;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 2.0;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "gulikit_tmr") {
    activeStick.value.deadzone.inner = 0.004;
    activeStick.value.deadzone.anti_inner = 0.0;
    activeStick.value.anti_jitter = 0.10;
    activeStick.value.x_scale = 0.96;
    activeStick.value.y_scale = 1.06;
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 1.5;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 1.5;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "idnhazel_steady") {
    activeStick.value.deadzone.inner = 0.008;
    activeStick.value.deadzone.anti_inner = 0.02;
    activeStick.value.anti_jitter = 0.14;
    activeStick.value.x_scale = 0.95;
    activeStick.value.y_scale = 1.10;
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 1.5;
      ang.basic_map[2].deadzone = 0.0;
      ang.basic_map[4].deadzone = 1.5;
      ang.basic_map[6].deadzone = 0.0;
    }
  } else if (kind === "arufa_r99") {
    activeStick.value.anti_jitter = 0.24;
    activeStick.value.x_scale = 1.0;
    activeStick.value.y_scale = 0.88;
  } else if (kind === "beam_track") {
    activeStick.value.anti_jitter = 0.22;
  } else if (kind === "mouse_linear_beam") {
    activeStick.value.shaping = "circular";
    activeStick.value.deadzone.mode = "radial";
    activeStick.value.deadzone.inner = 0.008;
    activeStick.value.deadzone.outer = 1.0;
    activeStick.value.deadzone.anti_inner = 0.008;
    activeStick.value.deadzone.anti_outer = 1.0;
    activeStick.value.quantization_bits = 12;
    activeStick.value.curve_mode = { type: "linear" };
    activeStick.value.anti_jitter = 0.14;
    activeStick.value.aa_boost = 0.35;
    activeStick.value.x_scale = 0.98;
    activeStick.value.y_scale = 1.08;
    activeStick.value.point_adjustment = {
      enabled: true,
      x_offset: 0.0,
      y_offset: 0.018,
      mode: "while_firing",
    };
    const ang = activeStick.value.angle_correction;
    ang.enabled = true;
    ang.angle_snap = "off";
    if (ang.basic_map?.length === 8) {
      ang.basic_map[0].deadzone = 1.2;
      ang.basic_map[2].deadzone = 1.0;
      ang.basic_map[4].deadzone = 1.2;
      ang.basic_map[6].deadzone = 1.0;
    }
  }

  void syncStickConfig(true);
  notifyApplied(`Filter Applied: ${preset.name}`, "filter-apply");
}

async function onCreateFilterPreset() {
  if (!activeStick.value) return;
  await flushDiskSave();
  const [createdId, updatedStore] = await invoke<[string, ProfileStoreSnapshot]>(
    "create_filter_preset",
    {
      name: "",
      rcFilter: activeStick.value.rc_filter,
      snapbackFilter: activeStick.value.snapback_filter,
    }
  );
  store.value = updatedStore;
  selectedFilterPreset.value = createdId;
  const created = filterPresetOptions.value.find((p) => p.id === createdId);
  notifyApplied(`Created RC Preset: ${created?.name ?? createdId}`, "filter-new");
}

function startFilterRename() {
  if (!selectedFilterPresetObj.value) return;
  draftFilterName.value = selectedFilterPresetObj.value.name;
  editingFilterName.value = true;
}

async function commitFilterRename() {
  if (!editingFilterName.value || !selectedFilterPreset.value) return;
  editingFilterName.value = false;
  const trimmed = draftFilterName.value.trim();
  if (!trimmed) return;
  store.value = await invoke<ProfileStoreSnapshot>("rename_filter_preset", {
    id: selectedFilterPreset.value,
    name: trimmed,
  });
  notifyApplied(`Renamed RC Preset: ${trimmed}`, "filter-rename");
}

async function onDeleteFilterPreset() {
  if (!selectedFilterPreset.value || filterPresetOptions.value.length <= 1) return;
  const deletingId = selectedFilterPreset.value;
  editingFilterName.value = false;
  store.value = await invoke<ProfileStoreSnapshot>("delete_filter_preset", {
    id: deletingId,
  });
  selectedFilterPreset.value = "";
  notifyApplied("RC Preset Deleted", "filter-del");
}

async function simulateSnapbackFlick() {
  const seq: Array<[number, number, number]> = [
    [250, 128, 12],
    [215, 128, 10],
    [135, 128, 8],
    [98, 128, 12], // ~ -23% spring overshoot
    [116, 128, 12],
    [128, 128, 0],
  ];
  for (const [rx, ry, delay] of seq) {
    await invoke("set_simulated_stick", { side: activeSide.value, rawX: rx, rawY: ry });
    if (delay > 0) {
      await new Promise((r) => window.setTimeout(r, delay));
    }
  }
}

function makeDefaultBasicMap() {
  return Array.from({ length: 8 }, (_, i) => ({
    input: i * 45,
    output: i * 45,
    deadzone: 0,
    enabled: true,
  }));
}

function resetAngleCorrection() {
  if (!activeStick.value) return;
  activeStick.value.angle_correction = {
    enabled: false,
    angle_offset: 0,
    angle_snap: "off",
    snap_width: 4,
    basic_map: makeDefaultBasicMap(),
    user_map_count: 0,
    user_map: Array.from({ length: 8 }, () => ({
      input: 0,
      output: 0,
      deadzone: 0,
      enabled: false,
    })),
  };
  void syncStickConfig(true);
  notifyApplied("Angle Correction Reset (1:1 Identity)", "angle-preset:off");
}

function applyAnglePreset(kind: "off" | "horiz_beam" | "cardinal_4" | "octagonal_8" | "thumb_tilt") {
  if (!activeStick.value) return;
  const ang = activeStick.value.angle_correction;
  if (kind === "off") {
    resetAngleCorrection();
    return;
  }
  ang.enabled = true;
  if (kind === "horiz_beam") {
    ang.angle_snap = "off";
    ang.angle_offset = 0;
    ang.basic_map = makeDefaultBasicMap().map((entry, idx) => ({
      ...entry,
      deadzone: idx === 2 || idx === 6 ? 4.5 : idx === 0 || idx === 4 ? 2.5 : 0,
    }));
  } else if (kind === "cardinal_4") {
    ang.angle_snap = "cardinal";
    ang.snap_width = 5.0;
    ang.angle_offset = 0;
  } else if (kind === "octagonal_8") {
    ang.angle_snap = "octagonal";
    ang.snap_width = 4.0;
    ang.angle_offset = 0;
  } else {
    ang.angle_snap = "cardinal";
    ang.snap_width = 3.5;
    ang.angle_offset = -3.0;
  }
  void syncStickConfig(true);
  const angleLabels = {
    horiz_beam: "Laser Horizontal (90°/270° ±4.5°)",
    cardinal_4: "Cardinal (4-Way ±5°)",
    octagonal_8: "Octagonal (8-Way ±4°)",
    thumb_tilt: "Ergonomic Thumb (-3°)",
  } as const;
  notifyApplied(`Angle Applied: ${angleLabels[kind]}`, `angle-preset:${kind}`);
}

function defaultBitZonesConfig(): StickBitZonesConfig {
  return {
    enabled: false,
    base: {
      radial_enabled: false,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.5, bits: 14 },
        { end_pct: 0.75, bits: 12 },
        { end_pct: 1.0, bits: 10 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.04,
      directional_enabled: false,
      directional_mode: "one_by_one",
      dir_bits: [null, null, null, null, null, null, null, null],
      straight_pct: 0.7,
    },
    combat_enabled: false,
    combat_activation: "ads_or_firing",
    combat_sources: { ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true },
    combat_blend_ms: 20,
    combat: {
      radial_enabled: true,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.6, bits: null },
        { end_pct: 0.82, bits: 14 },
        { end_pct: 1.0, bits: 12 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.04,
      directional_enabled: false,
      directional_mode: "one_by_one",
      dir_bits: [null, null, null, null, null, null, null, null],
      straight_pct: 0.7,
    },
  };
}

const activeBitZones = computed<StickBitZonesConfig>(
  () => activeStick.value?.bit_zones ?? defaultBitZonesConfig()
);

function updateBitZones(next: StickBitZonesConfig, immediate: boolean) {
  if (!activeStick.value) return;
  activeStick.value.bit_zones = next;
  void syncStickConfig(immediate);
}

async function copyBitZonesToOtherSide() {
  if (!profile.value || !activeStick.value) return;
  const targetSide: StickSide = activeSide.value === "right" ? "left" : "right";
  const targetStick = targetSide === "left" ? profile.value.left_stick : profile.value.right_stick;
  const copied = JSON.parse(JSON.stringify(activeBitZones.value)) as StickBitZonesConfig;
  targetStick.bit_zones = copied;
  await invoke("update_stick_config", { side: targetSide, config: targetStick });
  await flushDiskSave();
  notifyApplied(`Copied Bit Zones ${activeSide.value.toUpperCase()} → ${targetSide.toUpperCase()}`);
}

function resetBitZones() {
  if (!activeStick.value) return;
  activeStick.value.bit_zones = defaultBitZonesConfig();
  void syncStickConfig(true);
  notifyApplied(`${activeSide.value === "right" ? "Right" : "Left"} Stick Bit Zones Reset`);
}

const usbPollingTag = computed(() => {
  const s = usbStatus.value;
  if (!s) return "Probe...";
  if (!s.driver_file_exists || !s.service_installed) return "No Driver";
  const dev = s.devices.find((d) => d.instance_id === s.active_instance_id) ?? s.devices[0];
  if (!dev) return "No USB Port";
  if (!dev.filter_on) return "Native";
  const hz = dev.live_hz ?? dev.configured_hz;
  return hz ? `${hz} Hz` : "HIDUSBF";
});

async function onSimulateTrigger(rawTrig: number) {
  await invoke("set_simulated_trigger", { side: activeSide.value, rawTrigger: rawTrig });
}

async function onSimulateBumper(side: StickSide, pressed: boolean) {
  await invoke("set_simulated_bumper", { side, rawBumper: pressed });
}

onMounted(async () => {
  store.value = await invoke<ProfileStoreSnapshot>("get_profile_store");
  syncInitialSlotDeck();
  presets.value = await invoke<CurvePreset[]>("list_presets");
  try {
    gyroPresets.value = await invoke<GyroPreset[]>("list_gyro_presets");
  } catch {
    gyroPresets.value = [];
  }
  try {
    modulePresets.value = await invoke<ModulePresetInfo[]>("list_analog_modules");
  } catch {
    modulePresets.value = [];
  }
  try {
    triggerPresets.value = await invoke<TriggerPresetInfo[]>("list_trigger_modules");
  } catch {
    triggerPresets.value = [];
  }
  try {
    switchPresets.value = await invoke<SwitchPresetInfo[]>("list_switch_modules");
  } catch {
    switchPresets.value = [];
  }
  telemetry.value = await invoke<TelemetryFrame>("get_telemetry_snapshot");
  try {
    usbStatus.value = await invoke<UsbPollingStatus>("get_usb_polling_status");
  } catch {
    usbStatus.value = null;
  }
  await refreshCurveSamples();
  unlistenTelemetry = await listen<TelemetryFrame>("telemetry-frame", (ev) => {
    const payload = ev.payload;
    if (!isSameVisualTelemetry(telemetry.value, payload)) {
      telemetry.value = payload;
    }
    if (payload.gyro_calibration?.done) {
      void finishGyroCalibration();
    }
    if (payload.module_probe?.phase === "done") {
      void finishModuleProbe();
    }
  });
  const onVisibility = () => {
    syncUiTelemetryMode();
    if (!document.hidden) {
      void invoke<TelemetryFrame>("get_telemetry_snapshot")
        .then((snap) => { telemetry.value = snap; })
        .catch(() => {});
    }
  };
  document.addEventListener("visibilitychange", onVisibility);
  window.addEventListener("focus", syncUiTelemetryMode);
  window.addEventListener("blur", syncUiTelemetryMode);
  (window as unknown as { __ds5OnVis?: () => void }).__ds5OnVis = onVisibility;
  syncUiTelemetryMode();
  window.addEventListener("beforeunload", flushDiskSave);
});

onUnmounted(() => {
  window.removeEventListener("beforeunload", flushDiskSave);
  const vis = (window as unknown as { __ds5OnVis?: () => void }).__ds5OnVis;
  if (vis) document.removeEventListener("visibilitychange", vis);
  window.removeEventListener("focus", syncUiTelemetryMode);
  window.removeEventListener("blur", syncUiTelemetryMode);
  if (unlistenTelemetry) unlistenTelemetry();
  void flushDiskSave();
});
</script>

<template>
  <div class="console-frame">
    <!-- TOP-BAR WORKSPACE NAVIGATION -->
    <header class="topbar-shell">
      <div class="topbar-brand">
        <img class="brand-logo" src="/logo.png" alt="DS Connect" width="26" height="26" />
        <span class="brand-title">{{ t("app.title") }}</span>
        <button
          v-if="telemetry"
          type="button"
          class="topbar-chip topbar-brand-pill"
          style="height: 24px; padding: 0 8px; font-size: 11px"
          :title="`USB Host: ${telemetry.polling_hz} Hz · MCU: ${telemetry.mcu_hz ?? 0} Hz · Monitor: ${telemetry.monitor_hz ?? 60} Hz`"
          @click="openSettingsTarget('usb')"
        >
          <span class="status-dot" :class="telemetry.connected ? 'ok' : ''"></span>
          <span>{{ topbarBrandStatus() }}</span>
        </button>
      </div>

      <nav class="topbar-nav" v-if="profile" aria-label="Primary sections">
        <button
          v-for="item in PRIMARY_TOPBAR_ITEMS"
          :key="item.id"
          type="button"
          class="topbar-tab"
          :class="{ active: isTopbarItemActive(item) }"
          @click="selectTopbarItem(item)"
        >
          <NavIcon :name="item.icon" />
          <span>{{ t(item.labelKey) }}</span>
        </button>
      </nav>

      <div class="topbar-right">
        <button
          v-if="profile"
          type="button"
          class="topbar-chip topbar-profile-chip"
          :title="`${profile.name} · ${activeGameLabel} (${t('home.openProfileManager')})`"
          @click="openSettingsTarget('general')"
        >
          <span class="status-dot coral"></span>
          <span class="topbar-chip-trunc">{{ profile.name }}</span>
        </button>

        <button
          type="button"
          class="theme-quick-btn"
          :class="{ 'just-applied': appliedFlashKey === 'topbar-lang' }"
          :title="t('topbar.langTitle')"
          @click="cycleNextLocale()"
        >
          <NavIcon name="globe" />
          <span>{{ locale.toUpperCase() }}</span>
        </button>

        <button
          class="theme-quick-btn topbar-theme-chip"
          :class="{ 'just-applied': appliedFlashKey === 'theme-next' }"
          :title="t('topbar.themeTitle')"
          @click="activeTab === 'settings' && settingsTab === 'appearance' ? cycleNextConcept() : openSettingsTarget('appearance')"
        >
          <span class="theme-dot" style="background: var(--coral); flex-shrink: 0"></span>
          <span class="topbar-chip-trunc">{{ activeTab === 'settings' && settingsTab === 'appearance' ? t('topbar.nextTheme') : activeThemeConcept.name }}</span>
        </button>
      </div>
    </header>

    <!-- RIGHT MAIN BENCH -->
    <main class="bench" v-if="store && profile && activeStick && activeTrigger">
      <header class="bench-topbar" v-if="activeTab !== 'home'">
        <div
          v-if="activeTab === 'sticks'"
          class="topbar-stick-row"
        >
          <div class="seg-group" style="width: auto">
            <button
              type="button"
              class="seg-btn"
              :class="{ active: activeSide === 'right' }"
              @click="selectStickChannel('right')"
            >
              {{ t("nav.rightStick") }}
            </button>
            <button
              type="button"
              class="seg-btn"
              :class="{ active: activeSide === 'left' }"
              @click="selectStickChannel('left')"
            >
              {{ t("nav.leftStick") }}
            </button>
          </div>
          <div
            class="seg-group"
            style="grid-template-columns: repeat(5, auto)"
          >
            <button
              class="seg-btn"
              :class="{ active: stickSection === 'curve' }"
              @click="stickSection = 'curve'"
            >
              {{ t("stickTab.curve") }}
            </button>
            <button
              class="seg-btn"
              :class="{ active: stickSection === 'filters' }"
              @click="stickSection = 'filters'"
            >
              {{ t("stickTab.filters") }}
            </button>
            <button
              class="seg-btn"
              :class="{ active: stickSection === 'angle' }"
              @click="stickSection = 'angle'"
            >
              {{ t("stickTab.angle") }}
            </button>
            <button
              class="seg-btn"
              :class="{ active: stickSection === 'bitzones' }"
              @click="stickSection = 'bitzones'"
            >
              {{ t("stickTab.bitzones") }}
            </button>
            <button
              class="seg-btn"
              :class="{ active: stickSection === 'calibration' }"
              @click="stickSection = 'calibration'"
            >
              {{ t("stickTab.calibrate") }}
            </button>
          </div>
        </div>

        <div v-else-if="activeTab === 'triggers'" class="seg-group">
          <button
            class="seg-btn"
            :class="{ active: activeSide === 'left' }"
            @click="switchSide('left')"
          >
            {{ t("trigTab.left") }}
          </button>
          <button
            class="seg-btn"
            :class="{ active: activeSide === 'right' }"
            @click="switchSide('right')"
          >
            {{ t("trigTab.right") }}
          </button>
        </div>

        <div v-else-if="activeTab === 'settings'" class="seg-group" style="grid-template-columns: repeat(3, auto)">
          <button
            v-for="tabId in SETTINGS_TABS"
            :key="tabId"
            class="seg-btn"
            :class="{ active: settingsTab === tabId }"
            @click="settingsTab = tabId"
          >
            {{ tabId === 'general' ? t('settings.tabGeneral') : tabId === 'appearance' ? t('settings.tabAppearance') : t('settings.tabHardware') }}
          </button>
        </div>

        <div v-else-if="activeTab === 'bumpers'" class="card-title" style="font-size: 14px">
          {{ t("topbar.bumpersTitle") }}
        </div>

        <div v-else-if="activeTab === 'gyro'" class="card-title" style="font-size: 14px">
          {{ t("topbar.gyroTitle") }}
        </div>

        <div v-else class="card-title" style="font-size: 14px">
          {{ t("topbar.lightbarTitle") }}
        </div>

        <div class="bench-meta-group">
          <div class="bench-meta" v-if="activeTab === 'sticks'">
            <span>{{ t("topbar.rcLabel") }} <strong>{{ rcSummaryText }}</strong></span>
            <span>{{ t("topbar.snapLabel") }} <strong style="color: var(--ok)">{{ snapSummaryText }}</strong></span>
            <span>{{ t("topbar.angleLabel") }} <strong style="color: var(--ice)">{{ angleSummaryText }}</strong></span>
          </div>
          <div class="bench-meta" v-else-if="activeTab === 'triggers'">
            <span>{{ t("topbar.modeLabel") }} <strong>{{ activeTrigger.hair_mode }}</strong></span>
            <span>{{ t("topbar.feelLabel") }} <strong>{{ activeTrigger.physical_stop }}</strong></span>
          </div>
          <div class="bench-meta" v-else-if="activeTab === 'gyro'">
            <span>{{ t("topbar.routeLabel") }} <strong>{{ gyroNavTag }}</strong></span>
            <span>{{ t("topbar.stepLabel") }} <strong>{{ gyroOut.sample_dt_ms.toFixed(2) }} ms</strong></span>
          </div>
          <div class="bench-meta" v-else-if="activeTab === 'lightbar'">
            <span>{{ t("topbar.modeLabel") }} <strong>{{ lightbarNavTag }}</strong></span>
            <span>{{ t("topbar.brightLabel") }} <strong>{{ Math.round(activeLightbar.brightness_pct) }}%</strong></span>
          </div>
          <div class="bench-meta" v-else-if="activeTab === 'settings'">
            <span>R/L <strong>{{ moduleShortTagForSide('right') }} / {{ moduleShortTagForSide('left') }}</strong></span>
            <span>USB <strong>{{ usbPollingTag }}</strong></span>
          </div>

          <div class="bench-meta" v-if="telemetry" :title="`Display VBlank: ${telemetry.monitor_hz || 60} Hz · Host Poll: ${telemetry.polling_hz} Hz · MCU: ${telemetry.mcu_hz ?? 0} Hz`">
            <span>{{ t("topbar.monLabel") }} <strong>{{ telemetry.monitor_hz || 60 }} Hz</strong></span>
          </div>
        </div>
      </header>

      <!-- WORKSPACE: STICK LABS HOME & PER-GAME MODAL -->
      <ProfileSettingsModal
        :open="modalSlot !== null"
        :slot="modalSlot"
        :slots="slotDeck"
        :profiles="store.profiles"
        :active-slot-id="activeSlotId"
        :saving="isModalSaving"
        :import-result="modalImportResult"
        @close="modalSlotId = null"
        @switch-modal-slot="onSwitchModalSlot"
        @save-apply="onSaveModalDraft"
        @clone-profile="onModalCloneProfile"
        @open-full-curve="onModalOpenFullCurve"
        @import-profile="onImportShareCode"
        @notify="(msg: string, fk?: string) => notifyApplied(msg, fk ?? '')"
      />

      <HomeOverviewPanel
        v-if="activeTab === 'home'"
        key="home"
        :store="store"
        :profile="profile"
        :slots="slotDeck"
        :active-slot-id="activeSlotId"
        :telemetry="telemetry"
        @activate-slot="onActivateSlot"
        @open-slot-modal="onOpenSlotModal"
        @set-output-mode="setOutputMode"
        @navigate-tool="onNavigateFromHome"
      />

      <!-- WORKSPACE: STICKS -> CURVE & GEOMETRY -->
      <div class="bench-workspace" v-else-if="activeTab === 'sticks' && stickSection === 'curve'" key="sticks-curve">
        <section class="strip">
          <div class="ctrl-card">
            <div class="card-title">
              <span>{{ t("stick.deadzoneRange") }}</span>
              <span class="field-val">
                {{ Math.round(activeStick.deadzone.inner * 100) }}% — {{ Math.round(activeStick.deadzone.outer * 100) }}%
              </span>
            </div>
            <DualRangeSlider
              :min-val="activeStick.deadzone.inner"
              :max-val="activeStick.deadzone.outer"
              :min-label="t('stick.inner')"
              :max-label="t('stick.outer')"
              @update:min-val="(v) => { activeStick!.deadzone.inner = v; syncStickConfig(false); }"
              @update:max-val="(v) => { activeStick!.deadzone.outer = v; syncStickConfig(false); }"
              @commit="syncStickConfig(true)"
            />
            <div v-if="activeStick.deadzone.inner < 0.05" class="caution-note">
              {{ t("stick.innerWarn") }}
            </div>
          </div>

          <div class="ctrl-card">
            <div class="card-title">
              <span>{{ t("stick.antiDeadzone") }}</span>
              <span class="field-val">
                {{ Math.round(activeStick.deadzone.anti_inner * 100) }}% — {{ Math.round(activeStick.deadzone.anti_outer * 100) }}%
              </span>
            </div>
            <DualRangeSlider
              :min-val="activeStick.deadzone.anti_inner"
              :max-val="activeStick.deadzone.anti_outer"
              :min-label="t('stick.floor')"
              :max-label="t('stick.ceiling')"
              @update:min-val="(v) => { activeStick!.deadzone.anti_inner = v; syncStickConfig(false); }"
              @update:max-val="(v) => { activeStick!.deadzone.anti_outer = v; syncStickConfig(false); }"
              @commit="syncStickConfig(true)"
            />
          </div>

          <div class="ctrl-card">
            <div class="card-title">
              <span>{{ t("stick.responseCurve") }}</span>
              <span class="field-val">{{ activeStick.curve_mode.type }}</span>
            </div>
            <div class="curve-cards">
              <button
                class="curve-card"
                :class="{ active: activeStick.curve_mode.type === 'linear' }"
                @click="selectCurveKind('linear')"
              >
                <svg viewBox="0 0 28 28" width="18" height="18">
                  <line x1="4" y1="24" x2="24" y2="4" stroke="currentColor" stroke-width="2.2" />
                </svg>
                <span>{{ t("stick.curveLinear") }}</span>
              </button>
              <button
                class="curve-card"
                :class="{ active: activeStick.curve_mode.type === 'concave' }"
                @click="selectCurveKind('concave')"
              >
                <svg viewBox="0 0 28 28" width="18" height="18">
                  <path d="M4 24 Q 18 22, 24 4" fill="none" stroke="currentColor" stroke-width="2.2" />
                </svg>
                <span>{{ t("stick.curveConcave") }}</span>
              </button>
              <button
                class="curve-card"
                :class="{ active: activeStick.curve_mode.type === 'convex' }"
                @click="selectCurveKind('convex')"
              >
                <svg viewBox="0 0 28 28" width="18" height="18">
                  <path d="M4 24 Q 10 6, 24 4" fill="none" stroke="currentColor" stroke-width="2.2" />
                </svg>
                <span>{{ t("stick.curveConvex") }}</span>
              </button>
              <button
                class="curve-card"
                :class="{ active: activeStick.curve_mode.type === 'custom' }"
                @click="selectCurveKind('custom')"
              >
                <svg viewBox="0 0 28 28" width="18" height="18">
                  <path d="M4 24 C 10 22, 16 8, 24 4" fill="none" stroke="currentColor" stroke-width="2.2" />
                  <circle cx="10" cy="19" r="2" fill="currentColor" />
                  <circle cx="18" cy="9" r="2" fill="currentColor" />
                </svg>
                <span>{{ t("stick.curveCustom") }}</span>
              </button>
            </div>
            <div v-if="activeStick.curve_mode.type !== 'linear'" class="field">
              <div class="field-row">
                <span class="field-label">
                  {{ activeStick.curve_mode.type === "custom" ? t("stick.smoothness") : t("stick.curvature") }}
                </span>
                <ValStepper
                  :model-value="currentCurvaturePct"
                  :min="0"
                  :max="100"
                  :step="1"
                  :display="`${currentCurvaturePct}%`"
                  @update:model-value="updateCurvature"
                  @commit="syncStickConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="100"
                step="1"
                :value="currentCurvaturePct"
                @input="updateCurvature(Number(($event.target as HTMLInputElement).value))"
                @change="syncStickConfig(true)"
              />
            </div>
          </div>

          <div class="ctrl-card">
            <div class="card-title">
              <span>{{ t("stick.axisRatio") }}</span>
              <span class="field-val">
                X {{ Math.round(activeStick.x_scale * 100) }}% · Y {{ Math.round(activeStick.y_scale * 100) }}%
              </span>
            </div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("stick.antiJitter") }}</span>
                <ValStepper
                  :model-value="activeStick.anti_jitter"
                  :min="0"
                  :max="1"
                  :step="0.01"
                  :display="`${Math.round(activeStick.anti_jitter * 100)}%`"
                  @update:model-value="(v) => { activeStick!.anti_jitter = v; syncStickConfig(false); }"
                  @commit="syncStickConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="1"
                step="0.01"
                v-model.number="activeStick.anti_jitter"
                @input="syncStickConfig(false)"
                @change="syncStickConfig(true)"
              />
            </div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("stick.gainX") }}</span>
                <ValStepper
                  :model-value="activeStick.x_scale"
                  :min="0.5"
                  :max="1.5"
                  :step="0.01"
                  :display="`${Math.round(activeStick.x_scale * 100)}%`"
                  @update:model-value="(v) => { activeStick!.x_scale = v; syncStickConfig(false); }"
                  @commit="syncStickConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0.5"
                max="1.5"
                step="0.01"
                v-model.number="activeStick.x_scale"
                @input="syncStickConfig(false)"
                @change="syncStickConfig(true)"
              />
            </div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("stick.gainY") }}</span>
                <ValStepper
                  :model-value="activeStick.y_scale"
                  :min="0.5"
                  :max="1.5"
                  :step="0.01"
                  :display="`${Math.round(activeStick.y_scale * 100)}%`"
                  @update:model-value="(v) => { activeStick!.y_scale = v; syncStickConfig(false); }"
                  @commit="syncStickConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0.5"
                max="1.5"
                step="0.01"
                v-model.number="activeStick.y_scale"
                @input="syncStickConfig(false)"
                @change="syncStickConfig(true)"
              />
            </div>
            <div class="field" v-if="activeSide === 'right'">
              <div class="field-row">
                <span class="field-label" title="Rotational AA micro-engagement & sub-LSB continuous tracking while ADS/firing (0% = off)">
                  {{ t("stick.aaBoost") }}
                </span>
                <ValStepper
                  :model-value="activeStick.aa_boost ?? 0"
                  :min="0"
                  :max="1"
                  :step="0.05"
                  :display="`${Math.round((activeStick.aa_boost ?? 0) * 100)}%`"
                  @update:model-value="(v) => { activeStick!.aa_boost = v; syncStickConfig(false); }"
                  @commit="syncStickConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="1"
                step="0.05"
                :value="activeStick.aa_boost ?? 0"
                @input="activeStick!.aa_boost = Number(($event.target as HTMLInputElement).value); syncStickConfig(false)"
                @change="syncStickConfig(true)"
              />
            </div>
          </div>

          <div class="ctrl-card">
            <div class="card-title">
              <span>{{ t("stick.geometryCentering") }}</span>
              <button
                class="btn"
                :class="{ 'just-applied': appliedFlashKey === 'zero-center' }"
                @click="calibrateCenter"
              >
                {{ appliedFlashKey === "zero-center" ? `✓ ${t('stick.zeroCenter')}` : t("stick.zeroCenter") }}
              </button>
            </div>
            <div class="seg-group">
              <button
                class="seg-btn"
                :class="{ active: activeStick.shaping === 'circular' }"
                @click="activeStick.shaping = 'circular'; syncStickConfig(true); notifyApplied('Geometry: Circle Boundary')"
              >
                {{ t("stick.circleBoundary") }}
              </button>
              <button
                class="seg-btn"
                :class="{ active: activeStick.shaping === 'raw_square' }"
                @click="activeStick.shaping = 'raw_square'; syncStickConfig(true); notifyApplied('Geometry: Raw Square')"
              >
                {{ t("stick.rawSquare") }}
              </button>
            </div>
            <div class="seg-group">
              <button
                class="seg-btn"
                :class="{ active: activeStick.deadzone.mode === 'radial' }"
                @click="activeStick.deadzone.mode = 'radial'; syncStickConfig(true); notifyApplied('Deadzone Mode: Radial')"
              >
                {{ t("stick.radialDz") }}
              </button>
              <button
                class="seg-btn"
                :class="{ active: activeStick.deadzone.mode === 'axial' }"
                @click="activeStick.deadzone.mode = 'axial'; syncStickConfig(true); notifyApplied('Deadzone Mode: Axial')"
              >
                {{ t("stick.axialDz") }}
              </button>
            </div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">
                  {{ t("stick.resolutionBit") }}
                  <button
                    v-if="activeStick.bit_zones?.enabled"
                    type="button"
                    class="pill ok"
                    style="margin-left: 6px; cursor: pointer"
                    :title="t('stick.bzActiveTip')"
                    @click="stickSection = 'bitzones'"
                  >
                    {{ t("stick.bitZonesOn") }} →
                  </button>
                  <button
                    v-else-if="activeHardwareModules.low_latency_8k_16bit"
                    type="button"
                    class="pill ok"
                    style="margin-left: 6px; cursor: pointer"
                    :title="t('stick.virtual16Tip')"
                    @click="openSettingsTarget('sticks')"
                  >
                    Virtual 16-Bit (8K)
                  </button>
                  <button
                    v-if="!activeStick.bit_zones?.enabled"
                    type="button"
                    class="pill info"
                    style="margin-left: 6px; cursor: pointer"
                    :title="t('stick.bzOpenTip')"
                    @click="stickSection = 'bitzones'"
                  >
                    {{ t("stickTab.bitzones") }} →
                  </button>
                </span>
                <ValStepper
                  :model-value="activeStick.quantization_bits ?? 12"
                  :min="8"
                  :max="12"
                  :step="1"
                  :display="activeStick.bit_zones?.enabled ? 'Bit Zones' : activeHardwareModules.low_latency_8k_16bit ? '16-bit (8K)' : `${activeStick.quantization_bits ?? 12}-bit`"
                  @update:model-value="(v) => { activeStick!.quantization_bits = v; syncStickConfig(false); }"
                  @commit="syncStickConfig(true)"
                />
              </div>
              <input
                type="range"
                min="8"
                max="12"
                step="1"
                :value="activeStick.quantization_bits ?? 12"
                @input="
                  activeStick.quantization_bits = Number(($event.target as HTMLInputElement).value);
                  syncStickConfig(false);
                "
                @change="syncStickConfig(true)"
              />
            </div>
            <div class="field-row" style="font-size: 12px">
              <span class="field-label">
                Center ({{ (activeStick.calibration.center_x + (activeStick.calibration.neutral_trim_x ?? 0)).toFixed(2) }}, {{ (activeStick.calibration.center_y + (activeStick.calibration.neutral_trim_y ?? 0)).toFixed(2) }})
                <span v-if="activeStick.calibration.rim_cal_enabled" style="color: var(--ok); margin-left: 6px">· 360° Rim</span>
              </span>
              <div style="display: flex; gap: 12px">
                <label class="checkbox-row">
                  <input type="checkbox" v-model="activeStick.invert_x" @change="syncStickConfig(true)" />
                  <span>{{ t("stick.invX") }}</span>
                </label>
                <label class="checkbox-row">
                  <input type="checkbox" v-model="activeStick.invert_y" @change="syncStickConfig(true)" />
                  <span>{{ t("stick.invY") }}</span>
                </label>
              </div>
            </div>
          </div>

          <!-- GAMESIR-STYLE POINT ADJUSTMENT (NO-RECOIL & PERMANENT AA LOCK) -->
          <div class="ctrl-card">
            <div class="card-title" style="flex-wrap: nowrap">
              <span style="white-space: nowrap">{{ t("stick.pointAdj") }}</span>
              <div style="display: flex; gap: 8px; align-items: center; flex-shrink: 0">
                <label class="checkbox-row" style="font-size: 11px">
                  <input
                    type="checkbox"
                    :checked="pointAdj().enabled"
                    @change="pointAdj().enabled = ($event.target as HTMLInputElement).checked; syncStickConfig(true)"
                  />
                  <span>{{ t("stick.active") }}</span>
                </label>
                <button
                  class="btn"
                  :class="{ 'just-applied': appliedFlashKey === 'point-reset' }"
                  style="padding: 3px 8px; font-size: 11px"
                  @click="resetPointAdj"
                >
                  {{ appliedFlashKey === "point-reset" ? `✓ ${t('stick.reset0')}` : t("stick.reset0") }}
                </button>
              </div>
            </div>

            <div class="pa-workspace">
              <div class="pa-dpad">
                <div aria-hidden="true" />
                <button type="button" class="btn pa-nudge-btn" title="Nudge Up 0.25%" @click="nudgePointAdj(0, -0.0025)">▲</button>
                <div aria-hidden="true" />
                <button type="button" class="btn pa-nudge-btn" title="Nudge Left 0.25%" @click="nudgePointAdj(-0.0025, 0)">◀</button>
                <svg class="pa-radar-svg" viewBox="-16 -16 32 32" width="64" height="64">
                  <circle cx="0" cy="0" r="13.5" fill="none" stroke="var(--scope-grid)" stroke-width="0.6" />
                  <circle cx="0" cy="0" r="6.75" fill="none" stroke="var(--scope-grid)" stroke-dasharray="1.2,1.2" stroke-width="0.6" />
                  <circle cx="0" cy="0" r="3.375" fill="none" stroke="var(--scope-grid)" stroke-dasharray="0.9,1.2" stroke-width="0.45" />
                  <line x1="-15" y1="0" x2="15" y2="0" stroke="var(--scope-dash)" stroke-width="0.5" />
                  <line x1="0" y1="-15" x2="0" y2="15" stroke="var(--scope-dash)" stroke-width="0.5" />
                  <circle
                    :cx="(pointAdj().x_offset * 67.5)"
                    :cy="(pointAdj().y_offset * 67.5)"
                    r="2.1"
                    :fill="pointAdj().enabled ? 'var(--coral)' : 'var(--muted)'"
                  />
                </svg>
                <button type="button" class="btn pa-nudge-btn" title="Nudge Right 0.25%" @click="nudgePointAdj(0.0025, 0)">▶</button>
                <div aria-hidden="true" />
                <button type="button" class="btn pa-nudge-btn" title="Nudge Down 0.25% (Anti-Recoil)" @click="nudgePointAdj(0, 0.0025)">▼</button>
                <div aria-hidden="true" />
              </div>

              <div class="pa-sliders">
                <div class="field-row" style="font-size: 11px; flex-wrap: nowrap">
                  <span class="field-label" style="white-space: nowrap">
                    {{ t("stick.rawBias") }}
                    <span
                      v-if="pointAdj().enabled && !pointAdjEngagedNow"
                      style="color: var(--muted); margin-left: 3px"
                    >
                      ({{ t("stick.standby") }})
                    </span>
                    <span
                      v-else-if="pointAdjEngagedNow"
                      style="color: var(--ok); margin-left: 3px"
                    >
                      ({{ t("stick.liveTag") }})
                    </span>
                  </span>
                  <span class="field-val" style="white-space: nowrap">
                    {{ formatPointPct(pointAdj().x_offset, "R", "L") }} · {{ formatPointPct(pointAdj().y_offset, "Down", "Up") }}
                  </span>
                </div>
                <div class="field">
                  <div class="field-row" style="font-size: 11px">
                    <span class="field-label">{{ t("stick.yPull") }}</span>
                    <ValStepper
                      :model-value="pointAdj().y_offset"
                      :min="-0.2"
                      :max="0.2"
                      :step="0.0025"
                      :display="`${(pointAdj().y_offset * 100).toFixed(2)}%`"
                      @update:model-value="(v) => { pointAdj().y_offset = v; pointAdj().enabled = true; syncStickConfig(false); }"
                      @commit="syncStickConfig(true)"
                    />
                  </div>
                  <input
                    type="range"
                    min="-0.20"
                    max="0.20"
                    step="0.0005"
                    :value="pointAdj().y_offset"
                    @input="pointAdj().y_offset = Number(($event.target as HTMLInputElement).value); pointAdj().enabled = true; syncStickConfig(false)"
                    @change="syncStickConfig(true)"
                  />
                </div>
                <div class="field">
                  <div class="field-row" style="font-size: 11px">
                    <span class="field-label">{{ t("stick.xOffset") }}</span>
                    <ValStepper
                      :model-value="pointAdj().x_offset"
                      :min="-0.2"
                      :max="0.2"
                      :step="0.0025"
                      :display="`${(pointAdj().x_offset * 100).toFixed(2)}%`"
                      @update:model-value="(v) => { pointAdj().x_offset = v; pointAdj().enabled = true; syncStickConfig(false); }"
                      @commit="syncStickConfig(true)"
                    />
                  </div>
                  <input
                    type="range"
                    min="-0.20"
                    max="0.20"
                    step="0.0005"
                    :value="pointAdj().x_offset"
                    @input="pointAdj().x_offset = Number(($event.target as HTMLInputElement).value); pointAdj().enabled = true; syncStickConfig(false)"
                    @change="syncStickConfig(true)"
                  />
                </div>
              </div>
            </div>

            <div class="seg-group pa-mode-row">
              <button
                type="button"
                class="seg-btn"
                :class="{ active: pointAdj().mode === 'always' }"
                @click="pointAdj().mode = 'always'; syncStickConfig(true); notifyApplied(`${t('stick.pointAdj')}: ${t('stick.modeAlways')}`)"
              >
                {{ t("stick.modeAlways") }}
              </button>
              <button
                type="button"
                class="seg-btn"
                :class="{ active: pointAdj().mode === 'while_ads' }"
                @click="pointAdj().mode = 'while_ads'; syncStickConfig(true); notifyApplied(`${t('stick.pointAdj')}: ${t('stick.modeAds')}`)"
              >
                {{ t("stick.modeAds") }}
              </button>
              <button
                type="button"
                class="seg-btn"
                :class="{ active: pointAdj().mode === 'while_firing' }"
                @click="pointAdj().mode = 'while_firing'; syncStickConfig(true); notifyApplied(`${t('stick.pointAdj')}: ${t('stick.modeFiring')}`)"
              >
                {{ t("stick.modeFiring") }}
              </button>
              <button
                type="button"
                class="seg-btn"
                :class="{ active: pointAdj().mode === 'ads_and_firing' }"
                @click="pointAdj().mode = 'ads_and_firing'; syncStickConfig(true); notifyApplied(`${t('stick.pointAdj')}: ${t('stick.modeAdsFire')}`)"
              >
                {{ t("stick.modeAdsFire") }}
              </button>
            </div>

            <div class="pa-presets-row">
              <button
                type="button"
                class="btn btn-sm pa-preset-btn"
                title="0.8% AA Drift Lock (Always)"
                :class="{
                  'btn-selected': pointAdj().enabled && Math.abs(pointAdj().y_offset - 0.008) < 0.001 && pointAdj().mode === 'always',
                  'just-applied': appliedFlashKey === 'pa:aa',
                }"
                @click="pointAdj().enabled = true; pointAdj().x_offset = 0; pointAdj().y_offset = 0.008; pointAdj().mode = 'always'; syncStickConfig(true); notifyApplied('Point Adj Applied: 0.8% AA Drift', 'pa:aa')"
              >
                0.8% AA
              </button>
              <button
                type="button"
                class="btn btn-sm pa-preset-btn"
                title="2.5% Light Anti-Recoil (While Firing)"
                :class="{
                  'btn-selected': pointAdj().enabled && Math.abs(pointAdj().y_offset - 0.025) < 0.001 && pointAdj().mode === 'while_firing',
                  'just-applied': appliedFlashKey === 'pa:light',
                }"
                @click="pointAdj().enabled = true; pointAdj().x_offset = 0; pointAdj().y_offset = 0.025; pointAdj().mode = 'while_firing'; syncStickConfig(true); notifyApplied('Point Adj Applied: 2.5% Light', 'pa:light')"
              >
                2.5% Light
              </button>
              <button
                type="button"
                class="btn btn-sm pa-preset-btn"
                title="4.8% SMG Beam (While Firing)"
                :class="{
                  'btn-selected': pointAdj().enabled && Math.abs(pointAdj().y_offset - 0.048) < 0.001 && pointAdj().mode === 'while_firing',
                  'just-applied': appliedFlashKey === 'pa:smg',
                }"
                @click="pointAdj().enabled = true; pointAdj().x_offset = 0; pointAdj().y_offset = 0.048; pointAdj().mode = 'while_firing'; syncStickConfig(true); notifyApplied('Point Adj Applied: 4.8% SMG Beam', 'pa:smg')"
              >
                4.8% SMG
              </button>
              <button
                type="button"
                class="btn btn-sm pa-preset-btn"
                title="6.5% Zero-Recoil (While Firing)"
                :class="{
                  'btn-selected': pointAdj().enabled && Math.abs(pointAdj().y_offset - 0.065) < 0.001 && pointAdj().mode === 'while_firing',
                  'just-applied': appliedFlashKey === 'pa:zero',
                }"
                @click="pointAdj().enabled = true; pointAdj().x_offset = 0; pointAdj().y_offset = 0.065; pointAdj().mode = 'while_firing'; syncStickConfig(true); notifyApplied('Point Adj Applied: 6.5% Zero-Recoil', 'pa:zero')"
              >
                6.5% Zero
              </button>
            </div>
          </div>
        </section>

        <!-- RECESSED OLED SCOPE WELL -->
        <section class="oled-stage">
          <div class="card-title">
            <span style="white-space: nowrap">{{ activeSide === "left" ? "Left Stick" : "Right Stick" }} calibration scope</span>
            <span class="brand-sub" v-if="activeStick.curve_mode.type === 'custom'" style="white-space: nowrap">
              {{ activeStick.control_points.length + 2 }}/10 points (drag or edit X/Y)
            </span>
          </div>

          <div class="dual-scopes">
            <StickCurveEditor
              :samples="curveSamples"
              :control-points="activeStick.control_points"
              :curve-mode="activeStick.curve_mode"
              :deadzone="activeStick.deadzone"
              :live-input-r="activeOutput.r_normalized"
              :live-curved-r="activeOutput.r_curved"
              @update:controlPoints="(pts) => { activeStick!.control_points = pts; syncStickConfig(false); }"
            />

            <StickVisualizer
              :title="activeSide === 'left' ? 'Left Stick' : 'Right Stick'"
              :deadzone="activeStick.deadzone"
              :shaping="activeStick.shaping"
              :output="activeOutput"
              :raw-u8-x="activeRaw.x"
              :raw-u8-y="activeRaw.y"
              :interactive="!telemetry?.connected"
              @simulate="onSimulateStick"
              @reset-sim="onResetSim"
            />
          </div>

          <div class="telemetry-strip">
            <div class="tel-cell">
              <span class="tel-k">{{ t("stick.outputXy") }}</span>
              <span class="tel-v">
                {{ (activeOutput.out_norm_x * 100).toFixed(1) }}%, {{ (activeOutput.out_norm_y * 100).toFixed(1) }}%
              </span>
            </div>
            <div class="tel-cell">
              <span class="tel-k">{{ t("stick.rawToDs4") }}</span>
              <span class="tel-v">
                ({{ activeRaw.x }},{{ activeRaw.y }}) → ({{ activeOutput.out_u8_x }},{{ activeOutput.out_u8_y }})
              </span>
            </div>
            <div class="tel-cell">
              <span class="tel-k">{{ t("stick.velocity") }}</span>
              <span class="tel-v" style="color: var(--ice)">
                {{ activeOutput.stick_velocity.toFixed(1) }} / 128
              </span>
            </div>
            <div class="tel-cell">
              <span class="tel-k">{{ t("stick.rcSnap") }}</span>
              <span class="tel-v" style="color: var(--coral)">
                {{ activeOutput.effective_rc_value }} ({{ activeOutput.snapbacks_blocked }} blocked)
              </span>
            </div>
          </div>

          <div class="signal-summary">
            <div class="sig-card">
              <span class="tel-k">{{ t("stick.rcFilter") }}</span>
              <span class="tel-v" style="font-size: 12px">{{ rcSummaryText }}</span>
            </div>
            <div class="sig-card">
              <span class="tel-k">{{ t("stick.snapGuard") }}</span>
              <span class="tel-v" style="font-size: 12px">{{ snapSummaryText }}</span>
            </div>
            <div class="sig-card">
              <span class="tel-k">{{ t("stick.angleCorr") }}</span>
              <span class="tel-v" style="font-size: 12px">{{ angleSummaryText }}</span>
            </div>
          </div>

          <div class="preset-bar">
            <span class="field-label" style="font-weight: 600">{{ t("stick.curvePresets") }}</span>
            <div class="preset-chips">
              <button
                v-for="p in presets"
                :key="p.id"
                class="btn"
                :class="{
                  'btn-primary': isCurvePresetActive(p),
                  'just-applied': appliedFlashKey === `curve-preset:${p.id}`,
                }"
                @click="applyPreset(p)"
              >
                {{ appliedFlashKey === `curve-preset:${p.id}` ? `✓ ${p.name}` : p.name }}
              </button>
            </div>
          </div>
        </section>
      </div>

      <!-- WORKSPACE: STICKS -> RC & SNAPBACK FILTER -->
      <div class="bench-workspace wide" v-else-if="activeTab === 'sticks' && stickSection === 'filters'" key="sticks-filters">
        <section class="oled-stage">
          <div class="preset-bar" style="padding-top: 0; border-top: none; padding-bottom: 8px; border-bottom: 1px solid var(--line)">
            <span class="field-label" style="font-weight: 600">{{ t("filter.rcPresets") }}</span>
            <div v-if="!editingFilterName" style="display: flex; align-items: center; gap: 6px; flex-wrap: wrap; max-width: 720px; min-width: 240px">
              <select
                v-model="selectedFilterPreset"
                aria-label="RC and Snapback preset"
                style="flex: 1; min-width: 200px"
                @change="selectedFilterPreset && applyFilterPreset(selectedFilterPreset)"
              >
                <option value="" disabled>Select filter preset...</option>
                <option v-for="opt in filterPresetOptions" :key="opt.id" :value="opt.id">
                  {{ opt.name }}
                </option>
              </select>
              <button
                class="btn btn-primary"
                :class="{ 'just-applied': appliedFlashKey === 'filter-apply' }"
                :disabled="!selectedFilterPreset"
                @click="selectedFilterPreset && applyFilterPreset(selectedFilterPreset)"
              >
                {{ appliedFlashKey === "filter-apply" ? "✓" : t("home.activate") }}
              </button>
              <button
                class="btn"
                :class="{ 'just-applied': appliedFlashKey === 'filter-new' }"
                @click="onCreateFilterPreset"
              >
                {{ t("profile.new") }}
              </button>
              <button
                class="btn"
                :class="{ 'just-applied': appliedFlashKey === 'filter-rename' }"
                :disabled="!selectedFilterPresetObj"
                @click="startFilterRename"
              >
                {{ t("profile.rename") }}
              </button>
              <button
                class="btn"
                :class="{ 'just-applied': appliedFlashKey === 'filter-del' }"
                :disabled="!selectedFilterPresetObj || filterPresetOptions.length <= 1"
                @click="onDeleteFilterPreset"
              >
                {{ t("profile.delete") }}
              </button>
            </div>
            <div v-else style="display: flex; align-items: center; gap: 6px; flex: 1; max-width: 520px; min-width: 240px">
              <input
                v-model="draftFilterName"
                aria-label="RC preset name"
                style="flex: 1; min-width: 0; background: var(--panel); border: 1px solid var(--coral); border-radius: var(--radius-ctrl); padding: 5px 8px"
                @keyup.enter="commitFilterRename"
                @keyup.esc="editingFilterName = false"
              />
              <button class="btn btn-primary" @click="commitFilterRename">{{ t("profile.confirmOk") }}</button>
              <button class="btn" @click="editingFilterName = false">{{ t("profile.cancel") }}</button>
            </div>
          </div>

          <StickFilterPanel
            :side-label="activeSide === 'left' ? 'Left Stick' : 'Right Stick'"
            :rc-filter="activeStick.rc_filter"
            :snapback-filter="activeStick.snapback_filter"
            :output="activeOutput"
            :wave-samples="activeWaveSamples"
            :interactive="!telemetry?.connected"
            @sync="(imm) => syncStickConfig(imm)"
            @reset-rc="resetRcFilter"
            @reset-snapback="resetSnapbackFilter"
            @reset-all-filters="resetAllStickFilters"
            @reset-stats="resetFilterStats"
            @simulate-flick="simulateSnapbackFlick"
          />
        </section>
      </div>

      <!-- WORKSPACE: STICKS -> ANGLE CORRECTION -->
      <div class="bench-workspace wide" v-else-if="activeTab === 'sticks' && stickSection === 'angle'" key="sticks-angle">
        <section class="oled-stage">
          <div class="preset-bar" style="padding-top: 0; border-top: none; padding-bottom: 8px; border-bottom: 1px solid var(--line)">
            <span class="field-label" style="font-weight: 600">Quick Angle Presets</span>
            <div class="preset-chips">
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'angle-preset:off' }" @click="applyAnglePreset('off')">
                Off (1:1 Identity)
              </button>
              <button class="btn btn-primary" :class="{ 'just-applied': appliedFlashKey === 'angle-preset:horiz_beam' }" @click="applyAnglePreset('horiz_beam')">
                Laser Horizontal (90°/270° ±4.5°)
              </button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'angle-preset:cardinal_4' }" @click="applyAnglePreset('cardinal_4')">
                Cardinal (4-Way ±5°)
              </button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'angle-preset:octagonal_8' }" @click="applyAnglePreset('octagonal_8')">
                Octagonal (8-Way ±4°)
              </button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'angle-preset:thumb_tilt' }" @click="applyAnglePreset('thumb_tilt')">
                Ergonomic Thumb (-3°)
              </button>
            </div>
          </div>

          <StickAnglePanel
            :side-label="activeSide === 'left' ? 'Left Stick' : 'Right Stick'"
            :angle-config="activeStick.angle_correction"
            :output="activeOutput"
            :interactive="!telemetry?.connected"
            @sync="(imm) => syncStickConfig(imm)"
            @reset="resetAngleCorrection"
            @simulate="onSimulateStick"
            @reset-sim="onResetSim"
          />
        </section>
      </div>

      <!-- WORKSPACE: STICKS -> BIT ZONES -->
      <div class="bench-workspace wide" v-else-if="activeTab === 'sticks' && stickSection === 'bitzones'" key="sticks-bitzones">
        <section class="oled-stage" style="overflow-y: auto">
          <StickBitZonesPanel
            :side="activeSide"
            :side-label="activeSide === 'left' ? 'Left Stick' : 'Right Stick'"
            :bit-zones="activeBitZones"
            :output="activeOutput"
            :low-latency-enabled="activeHardwareModules.low_latency_8k_16bit"
            @update-bit-zones="updateBitZones"
            @copy-to-other="copyBitZonesToOtherSide"
            @reset="resetBitZones"
            @notify="notifyApplied"
          />
        </section>
      </div>

      <!-- WORKSPACE: STICKS -> FIREBIRD CALIBRATION -->
      <div class="bench-workspace wide" v-else-if="activeTab === 'sticks' && stickSection === 'calibration'" key="sticks-cal">
        <section class="oled-stage" style="display: flex; flex-direction: column; gap: 12px; overflow-y: auto">
          <div style="display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; border-bottom: 1px solid var(--line); padding-bottom: 10px">
            <span class="field-label">{{ t("stick.activeSensorLayer") }}: <strong style="color: var(--text)">{{ moduleShortTagForSide('right') }} (R) · {{ moduleShortTagForSide('left') }} (L)</strong></span>
            <button
              type="button"
              class="pill info"
              style="cursor: pointer"
              @click="openSettingsTarget('sticks')"
            >
              {{ t("stick.configModule") }} ({{ modulesNavTag }}) →
            </button>
          </div>
          <StickCalibrationPanel
            v-if="telemetry"
            :side="activeSide"
            :left-cal="profile.left_stick.calibration"
            :right-cal="profile.right_stick.calibration"
            :left-raw="{ x: telemetry.raw_lx, y: telemetry.raw_ly }"
            :right-raw="{ x: telemetry.raw_rx, y: telemetry.raw_ry }"
            :left-out="telemetry.left_out"
            :right-out="telemetry.right_out"
            :cal-snap="telemetry.calibration ?? null"
            :connected="telemetry.connected"
            @start="startCalibration"
            @advance="advanceCalibration"
            @finish="finishCalibration"
            @cancel="cancelCalibration"
            @reset="resetCalibration"
            @sync-side="syncStickSide"
            @applied="(msg) => notifyApplied(msg)"
          />
        </section>
      </div>

      <!-- WORKSPACE: TRIGGERS (L2 / R2) -->
      <div class="bench-workspace" v-else-if="activeTab === 'triggers'" key="triggers">
        <section class="strip">
          <div class="ctrl-card">
            <div class="card-title">
              <span>{{ t("trig.deadzone") }}</span>
              <span class="field-val">
                {{ Math.round(activeTrigger.deadzone.inner * 100) }}% — {{ Math.round(activeTrigger.deadzone.outer * 100) }}%
              </span>
            </div>
            <DualRangeSlider
              :min-val="activeTrigger.deadzone.inner"
              :max-val="activeTrigger.deadzone.outer"
              :min-label="t('range.initial')"
              :max-label="t('range.max')"
              @update:min-val="(v) => { activeTrigger!.deadzone.inner = v; syncTriggerConfig(false); }"
              @update:max-val="(v) => { activeTrigger!.deadzone.outer = v; syncTriggerConfig(false); }"
              @commit="syncTriggerConfig(true)"
            />
          </div>

          <div class="ctrl-card">
            <div class="card-title">{{ t("trig.antiDeadzone") }}</div>
            <DualRangeSlider
              :min-val="activeTrigger.deadzone.anti_inner"
              :max-val="activeTrigger.deadzone.anti_outer"
              :min-label="t('stick.floor')"
              :max-label="t('stick.ceiling')"
              @update:min-val="(v) => { activeTrigger!.deadzone.anti_inner = v; syncTriggerConfig(false); }"
              @update:max-val="(v) => { activeTrigger!.deadzone.anti_outer = v; syncTriggerConfig(false); }"
              @commit="syncTriggerConfig(true)"
            />
          </div>

          <div class="ctrl-card">
            <div class="card-title">{{ t("trig.curveTitle") }}</div>
            <div class="curve-cards">
              <button
                class="curve-card"
                :class="{ active: activeTrigger.curve_mode.type === 'linear' }"
                @click="selectTriggerCurveKind('linear')"
              >
                <svg viewBox="0 0 28 28" width="20" height="20">
                  <line x1="4" y1="24" x2="24" y2="4" stroke="currentColor" stroke-width="2.2" />
                </svg>
                <span>{{ t("stick.curveLinear") }}</span>
              </button>
              <button
                class="curve-card"
                :class="{ active: activeTrigger.curve_mode.type === 'concave' }"
                @click="selectTriggerCurveKind('concave')"
              >
                <svg viewBox="0 0 28 28" width="20" height="20">
                  <path d="M4 24 Q 18 22, 24 4" fill="none" stroke="currentColor" stroke-width="2.2" />
                </svg>
                <span>{{ t("trig.curveSmooth") }}</span>
              </button>
              <button
                class="curve-card"
                :class="{ active: activeTrigger.curve_mode.type === 'convex' }"
                @click="selectTriggerCurveKind('convex')"
              >
                <svg viewBox="0 0 28 28" width="20" height="20">
                  <path d="M4 24 Q 10 6, 24 4" fill="none" stroke="currentColor" stroke-width="2.2" />
                </svg>
                <span>{{ t("stick.curveConvex") }}</span>
              </button>
              <button
                class="curve-card"
                :class="{ active: activeTrigger.curve_mode.type === 'custom' }"
                @click="selectTriggerCurveKind('custom')"
              >
                <svg viewBox="0 0 28 28" width="20" height="20">
                  <path d="M4 24 C 10 22, 16 8, 24 4" fill="none" stroke="currentColor" stroke-width="2.2" />
                  <circle cx="10" cy="19" r="2" fill="currentColor" />
                  <circle cx="18" cy="9" r="2" fill="currentColor" />
                </svg>
                <span>{{ t("stick.curveCustom") }}</span>
              </button>
            </div>
            <div v-if="activeTrigger.curve_mode.type !== 'linear'" class="field">
              <div class="field-row">
                <span class="field-label">{{ t("stick.curvature") }}</span>
                <ValStepper
                  :model-value="currentTriggerCurvaturePct"
                  :min="0"
                  :max="100"
                  :step="1"
                  :display="`${currentTriggerCurvaturePct}%`"
                  @update:model-value="updateTriggerCurvature"
                  @commit="syncTriggerConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="100"
                step="1"
                :value="currentTriggerCurvaturePct"
                @input="updateTriggerCurvature(Number(($event.target as HTMLInputElement).value))"
                @change="syncTriggerConfig(true)"
              />
            </div>
          </div>

          <div class="ctrl-card">
            <div class="card-title">{{ t("trig.hairModeTitle") }}</div>
            <div class="seg-group" style="grid-template-columns: repeat(3, 1fr)">
              <button
                class="seg-btn"
                :class="{ active: activeTrigger.hair_mode === 'off' }"
                @click="activeTrigger.hair_mode = 'off'; syncTriggerConfig(true); notifyApplied('Hair Trigger: Off')"
              >
                {{ t("trig.modeOff") }}
              </button>
              <button
                class="seg-btn"
                :class="{ active: activeTrigger.hair_mode === 'adaptive' }"
                @click="activeTrigger.hair_mode = 'adaptive'; syncTriggerConfig(true); notifyApplied('Hair Trigger: Adaptive')"
              >
                {{ t("trig.hairAdaptive") }}
              </button>
              <button
                class="seg-btn"
                :class="{ active: activeTrigger.hair_mode === 'fixed' }"
                @click="activeTrigger.hair_mode = 'fixed'; syncTriggerConfig(true); notifyApplied('Hair Trigger: Fixed')"
              >
                {{ t("trig.hairFixed") }}
              </button>
            </div>

            <template v-if="activeTrigger.hair_mode !== 'off'">
              <div class="field">
                <div class="field-row">
                  <span class="field-label">
                    {{ activeTrigger.hair_mode === "fixed" ? t("trig.startActuation") : t("trig.actuation") }}
                  </span>
                  <ValStepper
                    :model-value="activeTrigger.actuation_point"
                    :min="0.005"
                    :max="0.5"
                    :step="activeTrigger.actuation_point < 0.02 ? 0.001 : 0.01"
                    :display="formatTrigPct(activeTrigger.actuation_point)"
                    @update:model-value="onTriggerInitialChange"
                    @commit="syncTriggerConfig(true)"
                  />
                </div>
                <input
                  type="range"
                  min="0.005"
                  max="0.50"
                  step="0.001"
                  :value="activeTrigger.actuation_point"
                  @input="onTriggerInitialChange(Number(($event.target as HTMLInputElement).value))"
                  @change="syncTriggerConfig(true)"
                />
              </div>

              <div v-if="activeTrigger.hair_mode === 'fixed'" class="field">
                <div class="field-row">
                  <span class="field-label">{{ t("trig.maxStroke") }}</span>
                  <ValStepper
                    :model-value="activeTrigger.fixed_max ?? activeTrigger.actuation_point"
                    :min="0.005"
                    :max="1"
                    :step="(activeTrigger.fixed_max ?? activeTrigger.actuation_point) < 0.02 ? 0.001 : 0.01"
                    :display="`${formatTrigPct(activeTrigger.fixed_max ?? activeTrigger.actuation_point)} ${(activeTrigger.fixed_max ?? activeTrigger.actuation_point) <= activeTrigger.actuation_point + 0.004 ? '(Snap)' : '(Ramp)'}`"
                    @update:model-value="onTriggerMaxChange"
                    @commit="syncTriggerConfig(true)"
                  />
                </div>
                <input
                  type="range"
                  min="0.005"
                  max="1.00"
                  step="0.001"
                  :value="activeTrigger.fixed_max ?? activeTrigger.actuation_point"
                  @input="onTriggerMaxChange(Number(($event.target as HTMLInputElement).value))"
                  @change="syncTriggerConfig(true)"
                />
              </div>
            </template>

            <template v-if="activeTrigger.hair_mode === 'adaptive'">
              <div class="field">
                <div class="field-row">
                  <span class="field-label">{{ t("trig.rapidPressField") }}</span>
                  <ValStepper
                    :model-value="activeTrigger.rapid_press_delta"
                    :min="0.01"
                    :max="0.2"
                    :step="0.01"
                    :display="`${Math.round(activeTrigger.rapid_press_delta * 100)}%`"
                    @update:model-value="(v) => { activeTrigger!.rapid_press_delta = v; syncTriggerConfig(false); }"
                    @commit="syncTriggerConfig(true)"
                  />
                </div>
                <input
                  type="range"
                  min="0.01"
                  max="0.20"
                  step="0.01"
                  v-model.number="activeTrigger.rapid_press_delta"
                  @input="syncTriggerConfig(false)"
                  @change="syncTriggerConfig(true)"
                />
              </div>
              <div class="field">
                <div class="field-row">
                  <span class="field-label">{{ t("trig.rapidReleaseField") }}</span>
                  <ValStepper
                    :model-value="activeTrigger.rapid_release_delta"
                    :min="0.03"
                    :max="0.25"
                    :step="0.01"
                    :display="`${Math.round(activeTrigger.rapid_release_delta * 100)}%`"
                    @update:model-value="(v) => { activeTrigger!.rapid_release_delta = v; syncTriggerConfig(false); }"
                    @commit="syncTriggerConfig(true)"
                  />
                </div>
                <input
                  type="range"
                  min="0.03"
                  max="0.25"
                  step="0.01"
                  v-model.number="activeTrigger.rapid_release_delta"
                  @input="syncTriggerConfig(false)"
                  @change="syncTriggerConfig(true)"
                />
              </div>
            </template>
          </div>

          <div class="ctrl-card">
            <div class="card-title">{{ t("trig.stabilizerTitle") }}</div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("trig.minPulseField") }}</span>
                <ValStepper
                  :model-value="Math.round(activeTrigger.min_pulse_ms ?? 0)"
                  :min="0"
                  :max="30"
                  :step="1"
                  :display="`${Math.round(activeTrigger.min_pulse_ms ?? 0)} ms`"
                  @update:model-value="(v) => { activeTrigger!.min_pulse_ms = v; syncTriggerConfig(false); }"
                  @commit="syncTriggerConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="30"
                step="1"
                v-model.number="activeTrigger.min_pulse_ms"
                @input="syncTriggerConfig(false)"
                @change="syncTriggerConfig(true)"
              />
            </div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("trig.sprayHoldField") }}</span>
                <ValStepper
                  :model-value="Math.round(activeTrigger.release_hold_ms ?? 0)"
                  :min="0"
                  :max="30"
                  :step="1"
                  :display="`${Math.round(activeTrigger.release_hold_ms ?? 0)} ms`"
                  @update:model-value="(v) => { activeTrigger!.release_hold_ms = v; syncTriggerConfig(false); }"
                  @commit="syncTriggerConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="30"
                step="1"
                v-model.number="activeTrigger.release_hold_ms"
                @input="syncTriggerConfig(false)"
                @change="syncTriggerConfig(true)"
              />
            </div>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("trig.hysteresisField") }}</span>
                <ValStepper
                  :model-value="activeTrigger.hysteresis ?? 0.005"
                  :min="0"
                  :max="0.03"
                  :step="0.001"
                  :display="`${((activeTrigger.hysteresis ?? 0.005) * 100).toFixed(1)}%`"
                  @update:model-value="(v) => { activeTrigger!.hysteresis = v; syncTriggerConfig(false); }"
                  @commit="syncTriggerConfig(true)"
                />
              </div>
              <input
                type="range"
                min="0"
                max="0.03"
                step="0.001"
                v-model.number="activeTrigger.hysteresis"
                @input="syncTriggerConfig(false)"
                @change="syncTriggerConfig(true)"
              />
            </div>
          </div>

          <div class="ctrl-card">
            <div class="card-title">{{ t("trig.feelTitle") }}</div>
            <select v-model="activeTrigger.physical_stop" @change="syncTriggerConfig(true); notifyApplied(`Trigger Feel: ${activeTrigger.physical_stop}`)">
              <option value="off">{{ t("trig.feelOff") }}</option>
              <option value="clicky_snap">{{ t("trig.feelClicky") }}</option>
              <option value="light_wall">{{ t("trig.feelLight") }}</option>
              <option value="firm_wall">{{ t("trig.feelFirm") }}</option>
            </select>
          </div>

          <div class="ctrl-card">
            <TurboControlBlock
              :cfg="activeTrigger"
              embedded
              @sync="syncTriggerConfig"
            />
          </div>
        </section>

        <section class="oled-stage">
          <div class="card-title">
            <span>{{ activeSide === "left" ? "L2 Trigger" : "R2 Trigger" }} Firing Analyzer</span>
            <div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap">
              <button
                type="button"
                class="pill info"
                style="cursor: pointer"
                title="Open upstream Trigger hardware sensor & phase lead settings"
                @click="openSettingsTarget('triggers')"
              >
                HW: {{ trigShortTagForSide(activeSide) }}{{ activeHardwareModules.low_latency_8k_16bit && activeHardwareTriggers[activeSide].kind !== 'raw_bypass' ? ' · 16b/8K' : '' }} →
              </button>
              <span class="brand-sub" v-if="activeTrigger.turbo_enabled">
                {{ t("trig.turboActiveBadge", { hz: String(Math.round(activeTrigger.turbo_rate_hz ?? 20)) }) }}{{ activeTrigger.continuous_trigger ? ` · ${t("trig.continuousTag")}` : "" }}
              </span>
              <span class="brand-sub" v-else-if="activeTrigger.hair_mode !== 'off'">
                {{ activeTrigger.hair_mode === "fixed" ? t("trig.hairFixedBadge") : t("trig.hairAdaptiveBadge") }}
              </span>
            </div>
          </div>

          <div class="dual-scopes">
            <StickCurveEditor
              :samples="triggerCurveSamples"
              :control-points="activeTrigger.control_points"
              :curve-mode="activeTrigger.curve_mode"
              :deadzone="activeTrigger.deadzone"
              :live-input-r="activeTriggerOut.raw_norm"
              :live-curved-r="activeTriggerOut.out_norm"
              @update:controlPoints="(pts) => { activeTrigger!.control_points = pts; syncTriggerConfig(false); }"
            />

            <TriggerVisualizer
              :side-label="activeSide === 'left' ? 'L2 Trigger' : 'R2 Trigger'"
              :raw-trigger-u8="activeTriggerRaw"
              :trigger-out="activeTriggerOut"
              :hair-mode="activeTrigger.hair_mode"
              :turbo-enabled="activeTrigger.turbo_enabled"
              :turbo-rate-hz="activeTrigger.turbo_rate_hz"
              :interactive="!telemetry?.connected"
              @simulate="onSimulateTrigger"
            />
          </div>

          <div class="preset-bar">
            <span class="field-label" style="font-weight: 600">{{ t("trig.presetsTitle") }}</span>
            <div class="preset-chips">
              <button class="btn" :class="{ 'btn-primary': !profile.right_trigger.turbo_enabled, 'just-applied': appliedFlashKey === 'trigger-preset:feather_stock' }" @click="applyTriggerPreset('feather_stock')">Feather Stock DS5 (0.8%)</button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'trigger-preset:feather_short' }" @click="applyTriggerPreset('feather_short')">Short-Stroke (1–12%)</button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'trigger-preset:fast_analog' }" @click="applyTriggerPreset('fast_analog')">Zero-Delay Analog</button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'trigger-preset:rapid_trigger' }" @click="applyTriggerPreset('rapid_trigger')">Rapid Trigger (R2)</button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'trigger-preset:clicky_hair' }" @click="applyTriggerPreset('clicky_hair')">Clicky Hair (2%)</button>
              <button class="btn" :class="{ 'just-applied': appliedFlashKey === 'trigger-preset:stock' }" @click="applyTriggerPreset('stock')">Stock Raw</button>
              <button
                class="btn"
                :class="{
                  'btn-primary': !!profile.right_trigger.turbo_enabled && Math.round(profile.right_trigger.turbo_rate_hz ?? 0) === 30,
                  'just-applied': appliedFlashKey === 'trigger-preset:turbo_r2_30hz',
                }"
                @click="applyTriggerPreset('turbo_r2_30hz')"
              >
                {{ appliedFlashKey === 'trigger-preset:turbo_r2_30hz' ? '✓ R2 Turbo 30 Hz' : 'R2 Turbo 30 Hz (Semi → Auto)' }}
              </button>
            </div>
          </div>
        </section>
      </div>

      <!-- WORKSPACE: BUMPERS (L1 / R1) -->
      <div class="bench-workspace wide" v-else-if="activeTab === 'bumpers'" key="bumpers">
        <section class="oled-stage">
          <div class="preset-bar" style="padding-top: 0; border-top: none; padding-bottom: 8px; border-bottom: 1px solid var(--line)">
            <span class="field-label" style="font-weight: 600">{{ t("bump.presetsTitle") }}</span>
            <button
              type="button"
              class="pill info"
              style="cursor: pointer; margin-left: auto"
              title="Open upstream Switch & 4-Way D-Pad hardware settings"
              @click="openSettingsTarget('switches')"
            >
              HW Switch: {{ switchGroupTag('bumpers') }}{{ activeHardwareSwitches.dpad_strict_4way ? ' · 4-Way D-Pad' : '' }} →
            </button>
            <div class="preset-chips">
              <button
                class="btn"
                :class="{
                  'btn-primary': !profile.right_bumper.stabilizer_enabled && !profile.right_bumper.turbo_enabled,
                  'just-applied': appliedFlashKey === 'bumper-preset:raw_0ms',
                }"
                @click="applyBumperPreset('raw_0ms')"
              >
                Pure Raw (0 ms)
              </button>
              <button
                class="btn"
                :class="{
                  'btn-primary':
                    !profile.right_bumper.turbo_enabled &&
                    profile.left_bumper.stabilizer_enabled &&
                    profile.left_bumper.anti_deadzone_ms === 8 &&
                    profile.right_bumper.stabilizer_enabled &&
                    profile.right_bumper.anti_deadzone_ms === 14,
                  'just-applied': appliedFlashKey === 'bumper-preset:l1_r1_shooter',
                }"
                @click="applyBumperPreset('l1_r1_shooter')"
              >
                L1 Aim + R1 Shoot (Split)
              </button>
              <button
                class="btn"
                :class="{
                  'btn-primary':
                    !profile.right_bumper.turbo_enabled &&
                    profile.right_bumper.stabilizer_enabled &&
                    profile.right_bumper.anti_deadzone_ms === 12 &&
                    profile.right_bumper.release_hold_ms === 6,
                  'just-applied': appliedFlashKey === 'bumper-preset:antidrop_light',
                }"
                @click="applyBumperPreset('antidrop_light')"
              >
                Responsive Firing (DZ 0 · Anti-DZ 12 · Hold 6 ms)
              </button>
              <button
                class="btn"
                :class="{
                  'btn-primary':
                    !profile.right_bumper.turbo_enabled &&
                    profile.right_bumper.stabilizer_enabled &&
                    profile.right_bumper.release_hold_ms >= 16,
                  'just-applied': appliedFlashKey === 'bumper-preset:antidrop_strong',
                }"
                @click="applyBumperPreset('antidrop_strong')"
              >
                Heavy Anti-Drop (DZ 0 · Anti-DZ 20 · Hold 16 ms)
              </button>
              <button
                class="btn"
                :class="{
                  'btn-primary': !!profile.right_bumper.turbo_enabled && Math.round(profile.right_bumper.turbo_rate_hz ?? 0) === 30,
                  'just-applied': appliedFlashKey === 'bumper-preset:turbo_r1_30hz',
                }"
                @click="applyBumperPreset('turbo_r1_30hz')"
              >
                {{ appliedFlashKey === 'bumper-preset:turbo_r1_30hz' ? '✓ R1 Turbo 30 Hz' : 'R1 Turbo 30 Hz (Semi → Auto)' }}
              </button>
            </div>
          </div>

          <BumperPanel
            :side="activeSide"
            :left-bumper="profile.left_bumper"
            :right-bumper="profile.right_bumper"
            :left-out="leftBumperOut"
            :right-out="rightBumperOut"
            :interactive="!telemetry?.connected"
            @update:side="(s) => { activeSide = s; }"
            @sync="syncBumperSide"
            @simulate="onSimulateBumper"
          />
        </section>
      </div>

      <!-- WORKSPACE: GYRO & IMU DSP -->
      <GyroPanel
        v-else-if="activeTab === 'gyro'"
        key="gyro"
        :gyro-config="activeGyro"
        :gyro-out="gyroOut"
        :gyro-cal="gyroCal"
        :presets="gyroPresets"
        :connected="!!telemetry?.connected"
        :applied-flash-key="appliedFlashKey"
        :game-map="profileGameMap"
        :save-status="saveStatus"
        @sync="syncGyroConfig"
        @apply-preset="applyGyroPreset"
        @start-cal="startGyroCalibration"
        @cancel-cal="cancelGyroCalibration"
        @reset-cal="resetGyroCalibration"
        @simulate="onSimulateGyro"
        @notify="(msg, fk) => notifyApplied(msg, fk ?? '')"
      />

      <!-- WORKSPACE: LIGHTBAR & PLAYER LEDS -->
      <LightbarPanel
        v-else-if="activeTab === 'lightbar'"
        key="lightbar"
        :config="activeLightbar"
        :telemetry="telemetry"
        :applied-flash-key="appliedFlashKey"
        :game-map="profileGameMap"
        :save-status="saveStatus"
        @sync="syncLightbarConfig"
        @notify="(msg, fk) => notifyApplied(msg, fk ?? '')"
        @inspect-zone="onInspectHairlineZone"
      />

      <!-- WORKSPACE: UNIFIED SETTINGS HUB -->
      <SettingsHubPanel
        v-else
        key="settings"
        :sub-tab="settingsTab"
        :hardware-sub-tab="hardwareSubTab"
        :prefs="designPrefs"
        :store="store"
        :telemetry="telemetry"
        :usb-status="usbStatus"
        :module-presets="modulePresets"
        :trigger-presets="triggerPresets"
        :switch-presets="switchPresets"
        :hardware-modules="activeHardwareModules"
        :hardware-triggers="activeHardwareTriggers"
        :hardware-switches="activeHardwareSwitches"
        :last-probe-result="lastModuleProbeResult"
        :applied-flash-key="appliedFlashKey"
        :game-map="profileGameMap"
        :save-status="saveStatus"
        @update:subTab="(tb: SettingsTabId) => { settingsTab = tb; }"
        @update:hardwareSubTab="(hb: HardwareSubTabId) => { hardwareSubTab = hb; }"
        @update:prefs="onUpdateDesignPrefs"
        @switch-profile="onSwitchProfile"
        @quick-profile="applyQuickProfileKind"
        @create-profile="onCreateProfile"
        @rename-profile="renameActiveProfileDirect"
        @delete-profile="onDeleteProfile"
        @import-profile="onImportShareCode"
        @set-output-mode="setOutputMode"
        @update-game="onUpdateProfileGame"
        @update-hardware-modules="syncHardwareModules"
        @update-hardware-triggers="syncHardwareTriggers"
        @update-hardware-switches="syncHardwareSwitches"
        @reset-switch-stats="resetHardwareSwitchStats"
        @start-probe="startModuleProbe"
        @advance-probe="advanceModuleProbe"
        @finish-probe="finishModuleProbe"
        @cancel-probe="cancelModuleProbe"
        @usb-status-updated="(s: UsbPollingStatus) => { usbStatus = s; }"
        @inspect-zone="onInspectHairlineZone"
        @notify="(msg: string, fk?: string) => notifyApplied(msg, fk ?? '')"
      />
    </main>

    <Transition name="toast-pop">
      <div v-if="actionToast" :key="actionToast.id" class="apply-toast" role="status" aria-live="polite">
        <NavIcon name="check" />
        <span>{{ actionToast.text }}</span>
      </div>
    </Transition>
  </div>
</template>
