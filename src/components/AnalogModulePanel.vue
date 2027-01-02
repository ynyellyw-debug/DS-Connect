<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";
import { t, tPresetDesc } from "../i18n";
import { decodeDs5Buttons } from "../ds5Buttons";
import {
  buildAreaFillPath,
  buildDeviationBandPath,
  buildSmoothSplinePath,
  evaluateCurveHoverAt,
} from "../utils/diagramGeometry";
import ValStepper from "./ValStepper.vue";

const stickChartGradId = useId();
const trigChartGradId = useId();
import type {
  AnalogModuleConfig,
  AnalogModuleKind,
  DualStickModuleConfig,
  DualTriggerHardwareConfig,
  HardwareSwitchConfig,
  HardwareSwitchStats,
  ModulePresetInfo,
  ModuleProbeResult,
  StickSide,
  SwitchGroupConfig,
  SwitchModuleKind,
  SwitchPresetInfo,
  TelemetryFrame,
  TriggerHardwareConfig,
  TriggerModuleKind,
  TriggerPresetInfo,
} from "../types";

const props = withDefaults(
  defineProps<{
    config: DualStickModuleConfig;
    triggerConfig?: DualTriggerHardwareConfig;
    switchConfig?: HardwareSwitchConfig;
    presets: ModulePresetInfo[];
    triggerPresets?: TriggerPresetInfo[];
    switchPresets?: SwitchPresetInfo[];
    telemetry: TelemetryFrame | null;
    lastProbeResult: ModuleProbeResult | null;
    appliedFlashKey: string;
    initialSubTab?: "sticks" | "triggers" | "switches";
    hideSubTabNav?: boolean;
  }>(),
  {
    triggerConfig: () => ({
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
    }),
    switchConfig: () => ({
      bumpers: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
      face: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
      dpad: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
      stick_clicks: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
      dpad_strict_4way: false,
      l3_press_guard_ms: 0,
      r3_press_guard_ms: 0,
    }),
    triggerPresets: () => [],
    switchPresets: () => [],
    initialSubTab: "sticks",
    hideSubTabNav: false,
  }
);

const emit = defineEmits<{
  "update-config": [config: DualStickModuleConfig, immediate: boolean];
  "update-triggers": [config: DualTriggerHardwareConfig, immediate: boolean];
  "update-switches": [config: HardwareSwitchConfig, immediate: boolean];
  "reset-switch-stats": [];
  "start-probe": [side: StickSide];
  "advance-probe": [];
  "finish-probe": [];
  "cancel-probe": [];
  notify: [message: string, flashKey?: string];
}>();

type HwSubTab = "sticks" | "triggers" | "switches";
type SwitchGroupKey = "bumpers" | "face" | "dpad" | "stick_clicks";

const subTab = ref<HwSubTab>(props.initialSubTab ?? "sticks");
watch(
  () => props.initialSubTab,
  (next) => {
    if (next) subTab.value = next;
  }
);

const selectedSide = ref<StickSide>("right");
const selectedTrigSide = ref<StickSide>("right");
const selectedSwitchGroup = ref<SwitchGroupKey>("face");

const SHORT_SUBS: Record<AnalogModuleKind, string> = {
  gulikit_linear_tmr: "Stock (~70gf)",
  alps_pot_ori: "OEM Pot (~70gf)",
  ksilver_js13pro_plus: "Balanced (~68gf)",
  aknes_hallpi_v7: "Crisp (~65gf)",
  ginfull_rs13_tmr: "Light Spring (~52gf)",
  standard_hall: "Hall (~62gf)",
  custom: "Manual / Probe",
};

function moduleTensionMeta(p: ModulePresetInfo): string {
  const txt = typeof p.tension === "string" ? p.tension.trim() : "";
  return txt || SHORT_SUBS[p.kind] || "Calibrated";
}

const SHORT_LABELS: Record<AnalogModuleKind, string> = {
  gulikit_linear_tmr: "GuliKit TMR",
  alps_pot_ori: "DS5 Pot Ori",
  ksilver_js13pro_plus: "K-Silver JS13Pro+",
  aknes_hallpi_v7: "Aknes HallPi V7",
  ginfull_rs13_tmr: "Ginfull RS13 TMR",
  standard_hall: "Standard Hall",
  custom: "Custom",
};

const activeMod = computed<AnalogModuleConfig>(() =>
  selectedSide.value === "left" ? localConfig.value.left : localConfig.value.right
);

const activePresetInfo = computed<ModulePresetInfo | null>(
  () => props.presets.find((p) => p.kind === activeMod.value.kind) ?? null
);

const probeSnap = computed(() => props.telemetry?.module_probe ?? null);
const probeRunning = computed(
  () =>
    probeSnap.value !== null &&
    probeSnap.value.phase !== "idle" &&
    probeSnap.value.phase !== "done"
);

const probePhaseLabel = computed(() => {
  const phase = probeSnap.value?.phase ?? "idle";
  if (phase === "idle_noise") return "Step 1/3 · Idle Noise & Drift";
  if (phase === "diagonal_sweep") return "Step 2/3 · 45° Diagonal Sweep";
  if (phase === "release_snapback") return "Step 3/3 · Release Snapback";
  if (phase === "done") return "Probe Complete";
  return "Ready";
});

const sideOut = computed(() => {
  if (!props.telemetry) return null;
  return selectedSide.value === "left" ? props.telemetry.left_out : props.telemetry.right_out;
});

const activeDrift = computed<[number, number]>(() => {
  if (!props.telemetry) return [0, 0];
  const d =
    selectedSide.value === "left"
      ? props.telemetry.left_hw_drift_lsb
      : props.telemetry.right_hw_drift_lsb;
  return d ?? [0, 0];
});

const rawSideXY = computed<[number, number]>(() => {
  if (!props.telemetry) return [128, 128];
  return selectedSide.value === "left"
    ? [props.telemetry.raw_lx, props.telemetry.raw_ly]
    : [props.telemetry.raw_rx, props.telemetry.raw_ry];
});

function to16Bit(norm: number): number {
  return Math.round(Math.max(0, Math.min(65535, 32768 + norm * 32767)));
}

function cloneDual(src: DualStickModuleConfig): DualStickModuleConfig {
  return {
    left: { ...src.left },
    right: { ...src.right },
    low_latency_8k_16bit: src.low_latency_8k_16bit,
  };
}

const localConfig = ref<DualStickModuleConfig>(cloneDual(props.config));

watch(
  () => props.config,
  (nextCfg) => {
    localConfig.value = cloneDual(nextCfg);
  },
  { deep: true }
);

function toggleLowLatency(enabled: boolean) {
  const next = cloneDual(localConfig.value);
  next.low_latency_8k_16bit = enabled;
  localConfig.value = next;
  emit("update-config", cloneDual(next), true);
  emit(
    "notify",
    enabled
      ? `${t("module.virtual8kBtn")} (125 us)`
      : t("module.standardTiming"),
    "hw-lowlat"
  );
}

function applyPreset(preset: ModulePresetInfo) {
  const next = cloneDual(localConfig.value);
  if (selectedSide.value === "left") {
    next.left = { ...preset.config };
  } else {
    next.right = { ...preset.config };
  }
  localConfig.value = next;
  emit("update-config", cloneDual(next), true);
  emit(
    "notify",
    `${selectedSide.value === "right" ? "Right" : "Left"} Module: ${preset.name}`,
    `hw-preset:${preset.kind}`
  );
}

function selectCustomKind() {
  const next = cloneDual(localConfig.value);
  const target = selectedSide.value === "left" ? next.left : next.right;
  target.kind = "custom";
  localConfig.value = next;
  emit("update-config", cloneDual(next), true);
  emit("notify", `${t("module.compensationTitle")}: ${t("stick.curveCustom")}`, "hw-preset:custom");
}

function copyRightToLeft() {
  const next = cloneDual(localConfig.value);
  next.left = { ...next.right };
  localConfig.value = next;
  emit("update-config", cloneDual(next), true);
  emit("notify", "Copied Right Stick Module Config to Left Stick", "hw-copy-rl");
}

function resetActiveStick() {
  const fallback =
    props.presets.find((p) => p.kind === "gulikit_linear_tmr")?.config ?? {
      kind: "gulikit_linear_tmr" as AnalogModuleKind,
      linearity_bias: 0,
      diagonal_balance: 0,
      micro_stiction_comp: 0,
      idle_noise_lsb: 0,
      spring_recoil_damping: 1,
      phase_lag_comp_ms: 0,
      drift_track_lsb: 0,
    };
  const next = cloneDual(localConfig.value);
  if (selectedSide.value === "left") next.left = { ...fallback };
  else next.right = { ...fallback };
  localConfig.value = next;
  emit("update-config", cloneDual(next), true);
  emit(
    "notify",
    `Reset ${selectedSide.value === "right" ? "Right" : "Left"} Stick to GuliKit Linear TMR`,
    "hw-mod-reset"
  );
}

function updateParam<K extends keyof Omit<AnalogModuleConfig, "kind">>(
  key: K,
  value: number,
  immediate: boolean
) {
  const next = cloneDual(localConfig.value);
  const target = selectedSide.value === "left" ? next.left : next.right;
  target[key] = value;
  target.kind = "custom";
  localConfig.value = next;
  emit("update-config", cloneDual(next), immediate);
}

function commitCurrentConfig() {
  emit("update-config", cloneDual(localConfig.value), true);
}

function applyMeasuredResult(mode: "preset" | "custom") {
  const res = props.lastProbeResult;
  if (!res) return;
  const next = cloneDual(localConfig.value);
  const presetMatch = props.presets.find((p) => p.kind === res.recommended_kind);
  const chosen =
    mode === "preset" && presetMatch ? { ...presetMatch.config } : { ...res.custom_config };
  if (res.side === "left") next.left = chosen;
  else next.right = chosen;
  selectedSide.value = res.side;
  localConfig.value = next;
  emit("update-config", cloneDual(next), true);
  emit(
    "notify",
    mode === "preset" && presetMatch
      ? `Applied Detected Module: ${presetMatch.name}`
      : `Applied Measured Custom Hardware Curve (${res.side})`,
    `hw-apply-probe:${mode}`
  );
}

// SVG Transfer & Stiction Chart Geometry
const W = 680;
const H = 205;
const PAD_L = 42;
const PAD_R = 20;
const PAD_T = 16;
const PAD_B = 26;
const GW = W - PAD_L - PAD_R;
const GH = H - PAD_T - PAD_B;

function smoothstep(a: number, b: number, x: number): number {
  const t = Math.max(0, Math.min(1, (x - a) / Math.max(1e-9, b - a)));
  return t * t * (3 - 2 * t);
}

function evalCompensatedR(r: number, m: AnalogModuleConfig, include45Diag = false): number {
  const rU = Math.max(0, Math.min(1, r));
  if (rU <= 1e-12) return 0;
  const kLin = Math.max(-0.3, Math.min(0.3, m.linearity_bias));
  const phi = Math.max(0, Math.min(1, rU + kLin * rU * (1 - rU * rU)));
  const scalePhi = Math.abs(kLin) > 1e-6 ? phi / rU : 1.0;

  const sStic = Math.max(0, Math.min(0.25, m.micro_stiction_comp));
  const tauN = Math.max(0.004, Math.max(0, Math.min(2, m.idle_noise_lsb)) / 128);
  let gStic = 1.0;
  if (sStic > 1e-6 && rU > tauN && rU < 0.16) {
    const m1 = smoothstep(tauN, tauN + 0.025, rU);
    const u = Math.max(0, Math.min(1, (rU - tauN) / Math.max(1e-6, 0.16 - tauN)));
    gStic = 1.0 + sStic * m1 * (1 - u) * (1 - u);
  }

  let gDiag = 1.0;
  if (include45Diag) {
    const diagD = Math.max(-0.12, Math.min(0.12, m.diagonal_balance));
    if (Math.abs(diagD) > 1e-6) {
      gDiag = 1.0 + diagD * smoothstep(0.35, 0.78, rU);
    }
  }
  return Math.max(0, Math.min(1, rU * scalePhi * gStic * gDiag));
}

function evalPhysicalRawEst(r: number, m: AnalogModuleConfig): number {
  const rU = Math.max(0, Math.min(1, r));
  if (rU <= 1e-12) return 0;
  const kLin = Math.max(-0.3, Math.min(0.3, m.linearity_bias));
  const invPhi = Math.max(0, Math.min(1, rU - kLin * rU * (1 - rU * rU)));
  const sStic = Math.max(0, Math.min(0.25, m.micro_stiction_comp));
  const tauN = Math.max(0.004, Math.max(0, Math.min(2, m.idle_noise_lsb)) / 128);
  let loss = 1.0;
  if (sStic > 1e-6 && rU > 0 && rU < 0.16) {
    const u = Math.max(0, Math.min(1, (rU - tauN) / Math.max(1e-6, 0.16 - tauN)));
    loss = 1.0 / (1.0 + sStic * (1 - u) * (1 - u));
  }
  return Math.max(0, Math.min(1, invPhi * loss));
}

function toStickChartX(r: number): number {
  return PAD_L + r * GW;
}

function toStickChartY(y: number): number {
  return PAD_T + (1 - y) * GH;
}

function mapPtCoords(r: number, y: number): { x: number; y: number } {
  return {
    x: toStickChartX(r),
    y: toStickChartY(y),
  };
}

const stickHoverX = ref<number | null>(null);
const trigHoverX = ref<number | null>(null);

function handleChartPointerMove(evt: PointerEvent, kind: "stick" | "trig") {
  const svg = evt.currentTarget as SVGSVGElement | null;
  if (!svg) return;
  const rect = svg.getBoundingClientRect();
  if (rect.width <= 0) return;
  const px = ((evt.clientX - rect.left) * W) / rect.width;
  if (px < PAD_L - 6 || px > PAD_L + GW + 6) {
    if (kind === "stick") stickHoverX.value = null;
    else trigHoverX.value = null;
    return;
  }
  const nx = Math.max(0, Math.min(1, (px - PAD_L) / GW));
  if (kind === "stick") stickHoverX.value = nx;
  else trigHoverX.value = nx;
}

const compSamples = computed(() => {
  const pts: { x: number; y: number }[] = [];
  for (let i = 0; i <= 40; i++) {
    const r = i / 40;
    pts.push({ x: r, y: evalCompensatedR(r, activeMod.value, false) });
  }
  return pts;
});

const compPath = computed(() =>
  buildSmoothSplinePath(compSamples.value, toStickChartX, toStickChartY)
);

const compHoverReadout = computed(() =>
  stickHoverX.value !== null ? evaluateCurveHoverAt(compSamples.value, stickHoverX.value) : null
);

const compAreaPath = computed(() =>
  buildAreaFillPath(compSamples.value, PAD_L, GW, PAD_T, GH)
);

const compDeviationBandPath = computed(() => {
  const refPts = compSamples.value.map((pt) => mapPtCoords(pt.x, pt.x));
  const compPx = compSamples.value.map((pt) => mapPtCoords(pt.x, pt.y));
  return buildDeviationBandPath(refPts, compPx);
});

const diagCompPath = computed(() => {
  if (Math.abs(activeMod.value.diagonal_balance) <= 0.001) return "";
  const pts: { x: number; y: number }[] = [];
  for (let i = 0; i <= 40; i++) {
    const r = i / 40;
    pts.push({ x: r, y: evalCompensatedR(r, activeMod.value, true) });
  }
  return buildSmoothSplinePath(pts, toStickChartX, toStickChartY);
});

const rawEstPath = computed(() => {
  const pts: { x: number; y: number }[] = [];
  for (let i = 0; i <= 40; i++) {
    const r = i / 40;
    pts.push({ x: r, y: evalPhysicalRawEst(r, activeMod.value) });
  }
  return buildSmoothSplinePath(pts, toStickChartX, toStickChartY);
});

const liveDotPos = computed(() => {
  const rIn = Math.max(0, Math.min(1, sideOut.value?.r_raw ?? 0));
  const rComp = evalCompensatedR(rIn, activeMod.value);
  return {
    cx: PAD_L + rIn * GW,
    cy: PAD_T + (1 - rComp) * GH,
    active: rIn > 0.015,
  };
});

const effPhaseLeadMs = computed(() => {
  if (!localConfig.value.low_latency_8k_16bit) return 0;
  return props.telemetry?.effective_phase_lead_ms ?? activeMod.value.phase_lag_comp_ms;
});

const RECOMMENDED_STICK_LABELS = SHORT_LABELS;

const TRIGGER_SHORT_LABELS: Record<TriggerModuleKind, string> = {
  oem_pot_trigger: "DS5 OEM Pot",
  hall_trigger: "Hall Trigger",
  mouse_click_trigger: "Mouse-Click",
  raw_bypass: "Raw Bypass",
  custom: "Custom",
};

const SWITCH_SHORT_LABELS: Record<SwitchModuleKind, string> = {
  oem_silicone_membrane: "OEM Silicone",
  microswitch_clicky: "Clicky Mod",
  worn_chatter_guard: "Worn Fix",
  raw_bypass: "Raw Bypass",
  custom: "Custom",
};

const SWITCH_GROUP_LABELS: Record<SwitchGroupKey, string> = {
  bumpers: "Bumpers (L1/R1)",
  face: "Face (△○✕□)",
  dpad: "D-Pad (↑↓←→)",
  stick_clicks: "Clicks (L3/R3)",
};

function cloneTriggers(src: DualTriggerHardwareConfig): DualTriggerHardwareConfig {
  return { left: { ...src.left }, right: { ...src.right } };
}

function cloneSwitches(src: HardwareSwitchConfig): HardwareSwitchConfig {
  return {
    bumpers: { ...src.bumpers },
    face: { ...src.face },
    dpad: { ...src.dpad },
    stick_clicks: { ...src.stick_clicks },
    dpad_strict_4way: src.dpad_strict_4way,
    l3_press_guard_ms: src.l3_press_guard_ms,
    r3_press_guard_ms: src.r3_press_guard_ms,
  };
}

const localTriggers = ref<DualTriggerHardwareConfig>(cloneTriggers(props.triggerConfig));
watch(
  () => props.triggerConfig,
  (nextCfg) => {
    localTriggers.value = cloneTriggers(nextCfg);
  },
  { deep: true }
);

const localSwitches = ref<HardwareSwitchConfig>(cloneSwitches(props.switchConfig));
watch(
  () => props.switchConfig,
  (nextCfg) => {
    localSwitches.value = cloneSwitches(nextCfg);
  },
  { deep: true }
);

const activeTrigHw = computed<TriggerHardwareConfig>(() =>
  selectedTrigSide.value === "left" ? localTriggers.value.left : localTriggers.value.right
);

const activeTrigPresetInfo = computed<TriggerPresetInfo | null>(
  () => props.triggerPresets.find((p) => p.kind === activeTrigHw.value.kind) ?? null
);

const activeTrigRaw = computed(() =>
  props.telemetry
    ? selectedTrigSide.value === "left"
      ? props.telemetry.raw_l2
      : props.telemetry.raw_r2
    : 0
);

const activeTrigOut = computed(() =>
  props.telemetry
    ? selectedTrigSide.value === "left"
      ? props.telemetry.left_trigger_out
      : props.telemetry.right_trigger_out
    : null
);

const activeTrigPhaseLeadMs = computed(() => {
  if (activeTrigHw.value.kind === "raw_bypass" || activeTrigHw.value.snap_binary) return 0;
  if (!localConfig.value.low_latency_8k_16bit) return 0;
  return selectedTrigSide.value === "left"
    ? props.telemetry?.left_trigger_phase_lead_ms ?? activeTrigHw.value.phase_lag_comp_ms
    : props.telemetry?.right_trigger_phase_lead_ms ?? activeTrigHw.value.phase_lag_comp_ms;
});

function applyTriggerPreset(preset: TriggerPresetInfo) {
  const next = cloneTriggers(localTriggers.value);
  if (selectedTrigSide.value === "left") next.left = { ...preset.config };
  else next.right = { ...preset.config };
  localTriggers.value = next;
  emit("update-triggers", cloneTriggers(next), true);
  emit(
    "notify",
    `${selectedTrigSide.value === "right" ? "R2 Trigger" : "L2 Trigger"}: ${preset.name}`,
    `trig-hw:${preset.kind}`
  );
}

function copyTriggerRightToLeft() {
  const next = cloneTriggers(localTriggers.value);
  next.left = { ...next.right };
  localTriggers.value = next;
  emit("update-triggers", cloneTriggers(next), true);
  emit("notify", "Copied R2 Trigger Hardware Config to L2", "trig-hw-copy");
}

function selectTriggerCustomKind() {
  const next = cloneTriggers(localTriggers.value);
  const t = selectedTrigSide.value === "left" ? next.left : next.right;
  t.kind = "custom";
  localTriggers.value = next;
  emit("update-triggers", cloneTriggers(next), true);
  emit("notify", "Switched Trigger Hardware to Custom", "trig-hw:custom");
}

function toggleTriggerBinarySnap(snap: boolean) {
  const next = cloneTriggers(localTriggers.value);
  const t = selectedTrigSide.value === "left" ? next.left : next.right;
  t.snap_binary = snap;
  if (t.kind === "raw_bypass") t.kind = "custom";
  else t.kind = "custom";
  localTriggers.value = next;
  emit("update-triggers", cloneTriggers(next), true);
  emit("notify", `Trigger Microswitch Snap: ${snap ? "Binary (50%)" : "Analog"}`, "trig-snap");
}

function updateTriggerParam<
  K extends keyof Omit<TriggerHardwareConfig, "kind" | "snap_binary">
>(key: K, value: number, immediate: boolean) {
  const next = cloneTriggers(localTriggers.value);
  const target = selectedTrigSide.value === "left" ? next.left : next.right;
  target[key] = value;
  target.kind = "custom";
  localTriggers.value = next;
  emit("update-triggers", cloneTriggers(next), immediate);
}

function commitCurrentTriggers() {
  emit("update-triggers", cloneTriggers(localTriggers.value), true);
}

function evalTriggerCondR(p: number, t: TriggerHardwareConfig): number {
  const u = Math.max(0, Math.min(1, p));
  if (t.kind === "raw_bypass") return u;
  if (t.snap_binary) return u >= 0.5 ? 1 : 0;
  if (u <= 0) return 0;
  const kLin = Math.max(-0.25, Math.min(0.25, t.linearity_bias));
  let res = Math.max(0, Math.min(1, u + kLin * u * (1 - u * u)));
  const sStic = Math.max(0, Math.min(0.25, t.micro_stiction_comp));
  const tauN = Math.max(0.004, Math.max(0, Math.min(3, t.idle_noise_lsb)) / 255);
  if (sStic > 1e-6 && res > tauN && res < 0.14) {
    const m1 = smoothstep(tauN, tauN + 0.02, res);
    const v = Math.max(0, Math.min(1, (res - tauN) / Math.max(1e-6, 0.14 - tauN)));
    res = Math.min(1, res * (1 + sStic * m1 * (1 - v) * (1 - v)));
  }
  return Math.max(0, Math.min(1, res));
}

const triggerSamples = computed(() => {
  const pts: { x: number; y: number }[] = [];
  for (let i = 0; i <= 50; i++) {
    const r = i / 50;
    pts.push({ x: r, y: evalTriggerCondR(r, activeTrigHw.value) });
  }
  return pts;
});

const triggerCompPath = computed(() =>
  buildSmoothSplinePath(triggerSamples.value, toStickChartX, toStickChartY, {
    linearSegmentsOnly: activeTrigHw.value.snap_binary,
  })
);

const triggerHoverReadout = computed(() =>
  trigHoverX.value !== null ? evaluateCurveHoverAt(triggerSamples.value, trigHoverX.value) : null
);

const triggerAreaPath = computed(() =>
  buildAreaFillPath(triggerSamples.value, PAD_L, GW, PAD_T, GH)
);

const triggerDeviationBandPath = computed(() => {
  const refPts = triggerSamples.value.map((pt) => mapPtCoords(pt.x, pt.x));
  const compPx = triggerSamples.value.map((pt) => mapPtCoords(pt.x, pt.y));
  return buildDeviationBandPath(refPts, compPx);
});

const triggerLiveDot = computed(() => {
  const rIn = activeTrigOut.value?.raw_norm ?? 0;
  const rCond = evalTriggerCondR(rIn, activeTrigHw.value);
  return { cx: PAD_L + rIn * GW, cy: PAD_T + (1 - rCond) * GH, active: rIn > 0.005 };
});

// SWITCHES & D-PAD STATE HELPERS
const activeSwitchGroupCfg = computed<SwitchGroupConfig>(() => localSwitches.value[selectedSwitchGroup.value]);

const activeSwitchPresetInfo = computed<SwitchPresetInfo | null>(
  () => props.switchPresets.find((p) => p.kind === activeSwitchGroupCfg.value.kind) ?? null
);

function applySwitchPreset(preset: SwitchPresetInfo) {
  const next = cloneSwitches(localSwitches.value);
  next[selectedSwitchGroup.value] = { ...preset.config };
  localSwitches.value = next;
  emit("update-switches", cloneSwitches(next), true);
  emit(
    "notify",
    `${SWITCH_GROUP_LABELS[selectedSwitchGroup.value]}: ${preset.name}`,
    `sw-hw:${preset.kind}`
  );
}

function applySwitchGroupToAll() {
  const next = cloneSwitches(localSwitches.value);
  const src = { ...next[selectedSwitchGroup.value] };
  next.bumpers = { ...src };
  next.face = { ...src };
  next.dpad = { ...src };
  next.stick_clicks = { ...src };
  localSwitches.value = next;
  emit("update-switches", cloneSwitches(next), true);
  emit("notify", `Applied ${SWITCH_SHORT_LABELS[src.kind]} Across All 12 Switch Channels`, "sw-copy-all");
}

function selectSwitchCustomKind() {
  const next = cloneSwitches(localSwitches.value);
  next[selectedSwitchGroup.value].kind = "custom";
  localSwitches.value = next;
  emit("update-switches", cloneSwitches(next), true);
  emit("notify", "Switched Group to Custom", "sw-hw:custom");
}

function updateSwitchGroupParam(
  key: keyof Omit<SwitchGroupConfig, "kind">,
  value: number,
  immediate: boolean
) {
  const next = cloneSwitches(localSwitches.value);
  next[selectedSwitchGroup.value][key] = value;
  next[selectedSwitchGroup.value].kind = "custom";
  localSwitches.value = next;
  emit("update-switches", cloneSwitches(next), immediate);
}

function toggleDpadStrict4Way(enabled: boolean) {
  const next = cloneSwitches(localSwitches.value);
  next.dpad_strict_4way = enabled;
  localSwitches.value = next;
  emit("update-switches", cloneSwitches(next), true);
  emit(
    "notify",
    `Strict 4-Way D-Pad Lock: ${enabled ? "Enabled (Cardinal Only)" : "8-Way Standard"}`,
    "sw-4way"
  );
}

function updateClickGuard(key: "l3_press_guard_ms" | "r3_press_guard_ms", ms: number, immediate: boolean) {
  const next = cloneSwitches(localSwitches.value);
  next[key] = ms;
  localSwitches.value = next;
  emit("update-switches", cloneSwitches(next), immediate);
}

function commitCurrentSwitches() {
  emit("update-switches", cloneSwitches(localSwitches.value), true);
}

const hwStats = computed<HardwareSwitchStats>(
  () =>
    props.telemetry?.hardware_switch_stats ?? {
      dropouts_bridged: 0,
      chatter_blocked: 0,
      dpad_diagonals_blocked: 0,
      stick_clicks_blocked: 0,
      conditioned_buttons: props.telemetry?.raw_buttons ?? 0x0008,
    }
);

const rawDecodedBtns = computed(() =>
  decodeDs5Buttons(props.telemetry?.raw_buttons ?? 0x0008, props.telemetry?.raw_special ?? 0)
);

const condDecodedBtns = computed(() =>
  decodeDs5Buttons(
    hwStats.value.conditioned_buttons ?? props.telemetry?.raw_buttons ?? 0x0008,
    props.telemetry?.raw_special ?? 0
  )
);

const recommendedPresetLabel = computed(() => {
  const res = props.lastProbeResult;
  if (!res) return "Custom";
  return (
    props.presets.find((p) => p.kind === res.recommended_kind)?.name ??
    RECOMMENDED_STICK_LABELS[res.recommended_kind]
  );
});
</script>

<template>
  <div class="bench-workspace">
    <!-- LEFT CONTROL STRIP -->
    <section class="strip">
      <!-- HARDWARE CHANNEL SELECTOR -->
      <div class="ctrl-card" v-if="!hideSubTabNav">
        <div class="card-title">
          <span>{{ t("module.layerTarget") }}</span>
          <span class="pill">
            <span class="status-dot info"></span>
            {{ t("module.nonDestructive") }}
          </span>
        </div>
        <div class="seg-group" style="grid-template-columns: repeat(3, minmax(0, 1fr))">
          <button
            type="button"
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: subTab === 'sticks' }"
            @click="subTab = 'sticks'"
          >
            Sticks (L/R)
          </button>
          <button
            type="button"
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: subTab === 'triggers' }"
            @click="subTab = 'triggers'"
          >
            Triggers (L2/R2)
          </button>
          <button
            type="button"
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: subTab === 'switches' }"
            @click="subTab = 'switches'"
          >
            Switches
          </button>
        </div>
      </div>

      <div class="strip-block" v-if="subTab !== 'switches'">
        <div class="card-title">
          <span>{{ t("module.virtual8k") }}</span>
          <span
            class="pill"
            :class="localConfig.low_latency_8k_16bit ? 'ok' : ''"
          >
            {{ localConfig.low_latency_8k_16bit ? "8K · 16-Bit" : t("module.standardTiming") }}
          </span>
        </div>
        <div class="seg-group">
          <button
            type="button"
            class="seg-btn"
            :class="{ active: !localConfig.low_latency_8k_16bit }"
            @click="toggleLowLatency(false)"
          >
            {{ t("module.standardTiming") }}
          </button>
          <button
            type="button"
            class="seg-btn"
            :class="{
              active: localConfig.low_latency_8k_16bit,
              'just-applied': appliedFlashKey === 'hw-lowlat',
            }"
            @click="toggleLowLatency(true)"
          >
            {{ t("module.virtual8kBtn") }}
          </button>
        </div>
        <p class="mod-hint">
          {{ t("hw.timingDesc") }}
        </p>
      </div>

      <template v-if="subTab === 'sticks'">
        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.channelLabel") }}</span>
          <button
            type="button"
            class="btn"
            style="padding: 2px 8px; font-size: 11px"
            :class="{ 'just-applied': appliedFlashKey === 'hw-copy-rl' }"
            :title="t('hw.copyRlTip')"
            @click="copyRightToLeft"
          >
            {{ t("module.copyRtoL") }}
          </button>
        </div>
        <div class="seg-group">
          <button
            type="button"
            class="seg-btn"
            :class="{ active: selectedSide === 'right' }"
            @click="selectedSide = 'right'"
          >
            {{ t("module.rightAim") }}
          </button>
          <button
            type="button"
            class="seg-btn"
            :class="{ active: selectedSide === 'left' }"
            @click="selectedSide = 'left'"
          >
            {{ t("module.leftMove") }}
          </button>
        </div>
      </div>

      <div class="strip-block">
        <div class="card-title">
          <span>{{ t("module.profileListTitle") }}</span>
          <span class="field-val">{{ SHORT_LABELS[activeMod.kind] }}</span>
        </div>
        <div class="mod-preset-grid">
          <button
            v-for="p in presets"
            :key="p.kind"
            type="button"
            class="mod-preset-card"
            :class="{
              active: activeMod.kind === p.kind,
              'just-applied': appliedFlashKey === `hw-preset:${p.kind}`,
            }"
            :title="`${p.architecture} · ${tPresetDesc(p.kind, p.summary)}`"
            @click="applyPreset(p)"
          >
            <span class="mod-preset-name">{{ SHORT_LABELS[p.kind] }}</span>
            <span class="mod-preset-meta">{{ moduleTensionMeta(p) }}</span>
          </button>
          <button
            type="button"
            class="mod-preset-card mod-preset-wide"
            :class="{
              active: activeMod.kind === 'custom',
              'just-applied': appliedFlashKey === 'hw-preset:custom',
            }"
            :title="activeMod.kind"
            @click="selectCustomKind"
          >
            <span class="mod-preset-name">{{ t("stick.curveCustom") }}</span>
            <span class="mod-preset-meta">{{ SHORT_SUBS.custom }}</span>
          </button>
        </div>
        <div v-if="activePresetInfo" class="mod-arch-note">
          <strong>{{ activePresetInfo.architecture }}:</strong> {{ tPresetDesc(activePresetInfo.kind, activePresetInfo.summary) }}
        </div>
      </div>

      <div class="strip-block">
        <div class="card-title">
          <span>{{ t("module.compensationTitle") }}</span>
          <button
            type="button"
            class="btn"
            style="padding: 2px 8px; font-size: 11px"
            :class="{ 'just-applied': appliedFlashKey === 'hw-mod-reset' }"
            @click="resetActiveStick"
          >
            {{ t("module.reset1to1") }}
          </button>
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.linearityBias") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.linearity_bias * 100)"
              :min="-30"
              :max="30"
              :step="1"
              :display="`${Math.round(activeMod.linearity_bias * 100) > 0 ? '+' : ''}${Math.round(activeMod.linearity_bias * 100)}%`"
              @update:model-value="(v) => updateParam('linearity_bias', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="-30"
            max="30"
            step="1"
            :value="Math.round(activeMod.linearity_bias * 100)"
            @input="updateParam('linearity_bias', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('linearity_bias', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.diagBalance") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.diagonal_balance * 100)"
              :min="-12"
              :max="12"
              :step="1"
              :display="`${Math.round(activeMod.diagonal_balance * 100) > 0 ? '+' : ''}${Math.round(activeMod.diagonal_balance * 100)}%`"
              @update:model-value="(v) => updateParam('diagonal_balance', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="-12"
            max="12"
            step="1"
            :value="Math.round(activeMod.diagonal_balance * 100)"
            @input="updateParam('diagonal_balance', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('diagonal_balance', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.stictionLift") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.micro_stiction_comp * 100)"
              :min="0"
              :max="25"
              :step="1"
              :display="`+${Math.round(activeMod.micro_stiction_comp * 100)}%`"
              @update:model-value="(v) => updateParam('micro_stiction_comp', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="0"
            max="25"
            step="1"
            :value="Math.round(activeMod.micro_stiction_comp * 100)"
            @input="updateParam('micro_stiction_comp', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('micro_stiction_comp', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.zohLead") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.phase_lag_comp_ms * 100)"
              :min="0"
              :max="200"
              :step="1"
              :display="`${activeMod.phase_lag_comp_ms.toFixed(2)} ms`"
              @update:model-value="(v) => updateParam('phase_lag_comp_ms', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="0"
            max="200"
            step="1"
            :value="Math.round(activeMod.phase_lag_comp_ms * 100)"
            @input="updateParam('phase_lag_comp_ms', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('phase_lag_comp_ms', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.noiseGuard") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.idle_noise_lsb * 100)"
              :min="0"
              :max="200"
              :step="1"
              :display="`±${activeMod.idle_noise_lsb.toFixed(2)} LSB`"
              @update:model-value="(v) => updateParam('idle_noise_lsb', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="0"
            max="200"
            step="1"
            :value="Math.round(activeMod.idle_noise_lsb * 100)"
            @input="updateParam('idle_noise_lsb', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('idle_noise_lsb', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.recoilDamp") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.spring_recoil_damping * 100)"
              :min="70"
              :max="150"
              :step="1"
              :display="`${Math.round(activeMod.spring_recoil_damping * 100)}%`"
              @update:model-value="(v) => updateParam('spring_recoil_damping', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="70"
            max="150"
            step="1"
            :value="Math.round(activeMod.spring_recoil_damping * 100)"
            @input="updateParam('spring_recoil_damping', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('spring_recoil_damping', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("module.thermalDrift") }}</span>
            <ValStepper
              :model-value="Math.round(activeMod.drift_track_lsb * 100)"
              :min="0"
              :max="250"
              :step="1"
              :display="`±${activeMod.drift_track_lsb.toFixed(2)} LSB`"
              @update:model-value="(v) => updateParam('drift_track_lsb', v / 100, false)"
              @commit="commitCurrentConfig"
            />
          </div>
          <input
            type="range"
            min="0"
            max="250"
            step="1"
            :value="Math.round(activeMod.drift_track_lsb * 100)"
            @input="updateParam('drift_track_lsb', Number(($event.target as HTMLInputElement).value) / 100, false)"
            @change="updateParam('drift_track_lsb', Number(($event.target as HTMLInputElement).value) / 100, true)"
          />
        </div>
        </div>
      </template>

      <!-- TRIGGERS HARDWARE CONTROLS -->
      <template v-else-if="subTab === 'triggers'">
        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.targetTrigger") }}</span>
            <button
              type="button"
              class="btn"
              style="padding: 2px 8px; font-size: 11px"
              :class="{ 'just-applied': appliedFlashKey === 'trig-hw-copy' }"
              @click="copyTriggerRightToLeft"
            >
              {{ t("module.copyR2toL2") }}
            </button>
          </div>
          <div class="seg-group">
            <button
              type="button"
              class="seg-btn"
              :class="{ active: selectedTrigSide === 'right' }"
              @click="selectedTrigSide = 'right'"
            >
              {{ t("module.r2Fire") }}
            </button>
            <button
              type="button"
              class="seg-btn"
              :class="{ active: selectedTrigSide === 'left' }"
              @click="selectedTrigSide = 'left'"
            >
              {{ t("module.l2Ads") }}
            </button>
          </div>
        </div>

        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.trigPresetTitle") }}</span>
            <span class="field-val">{{ TRIGGER_SHORT_LABELS[activeTrigHw.kind] }}</span>
          </div>
          <div class="mod-preset-grid">
            <button
              v-for="tp in triggerPresets"
              :key="tp.kind"
              type="button"
              class="mod-preset-card"
              :class="{
                active: activeTrigHw.kind === tp.kind,
                'just-applied': appliedFlashKey === `trig-hw:${tp.kind}`,
              }"
              :title="`${tp.architecture} · ${tPresetDesc(tp.kind, tp.summary)}`"
              @click="applyTriggerPreset(tp)"
            >
              <span class="mod-preset-name">{{ TRIGGER_SHORT_LABELS[tp.kind] }}</span>
              <span class="mod-preset-meta">{{ tp.kind === "mouse_click_trigger" ? "Binary Snap" : tp.kind === "raw_bypass" ? "0 ms Raw" : "Analog Sensor" }}</span>
            </button>
            <button
              type="button"
              class="mod-preset-card mod-preset-wide"
              :class="{ active: activeTrigHw.kind === 'custom', 'just-applied': appliedFlashKey === 'trig-hw:custom' }"
              @click="selectTriggerCustomKind"
            >
              <span class="mod-preset-name">{{ t("stick.curveCustom") }}</span>
              <span class="mod-preset-meta">{{ activeTrigHw.snap_binary ? "Binary Snap" : "Manual Analog" }}</span>
            </button>
          </div>
          <div v-if="activeTrigPresetInfo" class="mod-arch-note">
            <strong>{{ activeTrigPresetInfo.architecture }}:</strong> {{ tPresetDesc(activeTrigPresetInfo.kind, activeTrigPresetInfo.summary) }}
          </div>
        </div>

        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.trigCompTitle") }}</span>
            <button
              type="button"
              class="btn"
              style="padding: 2px 8px; font-size: 11px"
              :disabled="activeTrigHw.kind === 'raw_bypass'"
              :class="{ active: activeTrigHw.snap_binary, 'just-applied': appliedFlashKey === 'trig-snap' }"
              @click="toggleTriggerBinarySnap(!activeTrigHw.snap_binary)"
            >
              {{ activeTrigHw.snap_binary ? "Snap Binary ON" : "Analog Mode" }}
            </button>
          </div>

          <div class="field" v-if="!activeTrigHw.snap_binary && activeTrigHw.kind !== 'raw_bypass'">
            <div class="field-row">
              <span class="field-label">{{ t("module.linearityBias") }}</span>
              <ValStepper
                :model-value="Math.round(activeTrigHw.linearity_bias * 100)"
                :min="-25"
                :max="25"
                :step="1"
                :display="`${Math.round(activeTrigHw.linearity_bias * 100) > 0 ? '+' : ''}${Math.round(activeTrigHw.linearity_bias * 100)}%`"
                @update:model-value="(v) => updateTriggerParam('linearity_bias', v / 100, false)"
                @commit="commitCurrentTriggers"
              />
            </div>
            <input
              type="range"
              min="-25"
              max="25"
              step="1"
              :value="Math.round(activeTrigHw.linearity_bias * 100)"
              @input="updateTriggerParam('linearity_bias', Number(($event.target as HTMLInputElement).value) / 100, false)"
              @change="updateTriggerParam('linearity_bias', Number(($event.target as HTMLInputElement).value) / 100, true)"
            />
          </div>

          <div class="field" v-if="!activeTrigHw.snap_binary && activeTrigHw.kind !== 'raw_bypass'">
            <div class="field-row">
              <span class="field-label">{{ t("module.trigStiction") }}</span>
              <ValStepper
                :model-value="Math.round(activeTrigHw.micro_stiction_comp * 100)"
                :min="0"
                :max="25"
                :step="1"
                :display="`+${Math.round(activeTrigHw.micro_stiction_comp * 100)}%`"
                @update:model-value="(v) => updateTriggerParam('micro_stiction_comp', v / 100, false)"
                @commit="commitCurrentTriggers"
              />
            </div>
            <input
              type="range"
              min="0"
              max="25"
              step="1"
              :value="Math.round(activeTrigHw.micro_stiction_comp * 100)"
              @input="updateTriggerParam('micro_stiction_comp', Number(($event.target as HTMLInputElement).value) / 100, false)"
              @change="updateTriggerParam('micro_stiction_comp', Number(($event.target as HTMLInputElement).value) / 100, true)"
            />
          </div>

          <div class="field" v-if="activeTrigHw.kind !== 'raw_bypass'">
            <div class="field-row">
              <span class="field-label">{{ t("module.trigNoise") }}</span>
              <ValStepper
                :model-value="Math.round(activeTrigHw.idle_noise_lsb * 100)"
                :min="0"
                :max="300"
                :step="1"
                :display="`±${activeTrigHw.idle_noise_lsb.toFixed(2)} LSB`"
                @update:model-value="(v) => updateTriggerParam('idle_noise_lsb', v / 100, false)"
                @commit="commitCurrentTriggers"
              />
            </div>
            <input
              type="range"
              min="0"
              max="300"
              step="1"
              :value="Math.round(activeTrigHw.idle_noise_lsb * 100)"
              @input="updateTriggerParam('idle_noise_lsb', Number(($event.target as HTMLInputElement).value) / 100, false)"
              @change="updateTriggerParam('idle_noise_lsb', Number(($event.target as HTMLInputElement).value) / 100, true)"
            />
          </div>

          <div class="field" v-if="!activeTrigHw.snap_binary && activeTrigHw.kind !== 'raw_bypass'">
            <div class="field-row">
              <span class="field-label">{{ t("module.trigLead") }}</span>
              <ValStepper
                :model-value="Math.round(activeTrigHw.phase_lag_comp_ms * 100)"
                :min="0"
                :max="200"
                :step="1"
                :display="`${activeTrigHw.phase_lag_comp_ms.toFixed(2)} ms`"
                @update:model-value="(v) => updateTriggerParam('phase_lag_comp_ms', v / 100, false)"
                @commit="commitCurrentTriggers"
              />
            </div>
            <input
              type="range"
              min="0"
              max="200"
              step="1"
              :value="Math.round(activeTrigHw.phase_lag_comp_ms * 100)"
              @input="updateTriggerParam('phase_lag_comp_ms', Number(($event.target as HTMLInputElement).value) / 100, false)"
              @change="updateTriggerParam('phase_lag_comp_ms', Number(($event.target as HTMLInputElement).value) / 100, true)"
            />
          </div>

          <div class="field" v-if="activeTrigHw.kind !== 'raw_bypass'">
            <div class="field-row">
              <span class="field-label">{{ t("module.trigHold") }}</span>
              <ValStepper
                :model-value="Math.round(activeTrigHw.spray_hold_ms * 10)"
                :min="0"
                :max="150"
                :step="1"
                :display="`${activeTrigHw.spray_hold_ms.toFixed(1)} ms`"
                @update:model-value="(v) => updateTriggerParam('spray_hold_ms', v / 10, false)"
                @commit="commitCurrentTriggers"
              />
            </div>
            <input
              type="range"
              min="0"
              max="150"
              step="1"
              :value="Math.round(activeTrigHw.spray_hold_ms * 10)"
              @input="updateTriggerParam('spray_hold_ms', Number(($event.target as HTMLInputElement).value) / 10, false)"
              @change="updateTriggerParam('spray_hold_ms', Number(($event.target as HTMLInputElement).value) / 10, true)"
            />
          </div>

          <div class="field" v-if="activeTrigHw.kind !== 'raw_bypass'">
            <div class="field-row">
              <span class="field-label">{{ t("module.trigBounce") }}</span>
              <ValStepper
                :model-value="Math.round(activeTrigHw.post_release_chatter_ms * 10)"
                :min="0"
                :max="200"
                :step="1"
                :display="`${activeTrigHw.post_release_chatter_ms.toFixed(1)} ms`"
                @update:model-value="(v) => updateTriggerParam('post_release_chatter_ms', v / 10, false)"
                @commit="commitCurrentTriggers"
              />
            </div>
            <input
              type="range"
              min="0"
              max="200"
              step="1"
              :value="Math.round(activeTrigHw.post_release_chatter_ms * 10)"
              @input="updateTriggerParam('post_release_chatter_ms', Number(($event.target as HTMLInputElement).value) / 10, false)"
              @change="updateTriggerParam('post_release_chatter_ms', Number(($event.target as HTMLInputElement).value) / 10, true)"
            />
          </div>
        </div>
      </template>

      <!-- DIGITAL SWITCHES & D-PAD CONTROLS -->
      <template v-else>
        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.dpadLockTitle") }}</span>
            <span class="pill" :class="localSwitches.dpad_strict_4way ? 'ok' : ''">
              {{ localSwitches.dpad_strict_4way ? t("module.strict4WayOn") : t("module.eightWayStd") }}
            </span>
          </div>
          <div class="seg-group">
            <button
              type="button"
              class="seg-btn"
              :class="{ active: !localSwitches.dpad_strict_4way }"
              @click="toggleDpadStrict4Way(false)"
            >
              {{ t("module.eightWayDiag") }}
            </button>
            <button
              type="button"
              class="seg-btn"
              :class="{
                active: localSwitches.dpad_strict_4way,
                'just-applied': appliedFlashKey === 'sw-4way',
              }"
              @click="toggleDpadStrict4Way(true)"
            >
              {{ t("module.strict4WayBtn") }}
            </button>
          </div>
          <p class="mod-hint">
            {{ t("hw.strict4WayDesc") }}
          </p>
        </div>

        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.clickGuardTitle") }}</span>
            <span class="pill info">{{ t("module.l3r3Only") }}</span>
          </div>
          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("module.r3Guard") }}</span>
              <ValStepper
                :model-value="Math.round(localSwitches.r3_press_guard_ms)"
                :min="0"
                :max="30"
                :step="1"
                :display="`${Math.round(localSwitches.r3_press_guard_ms)} ms`"
                @update:model-value="(v) => updateClickGuard('r3_press_guard_ms', v, false)"
                @commit="commitCurrentSwitches"
              />
            </div>
            <input
              type="range"
              min="0"
              max="30"
              step="1"
              :value="Math.round(localSwitches.r3_press_guard_ms)"
              @input="updateClickGuard('r3_press_guard_ms', Number(($event.target as HTMLInputElement).value), false)"
              @change="updateClickGuard('r3_press_guard_ms', Number(($event.target as HTMLInputElement).value), true)"
            />
          </div>
          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("module.l3Guard") }}</span>
              <ValStepper
                :model-value="Math.round(localSwitches.l3_press_guard_ms)"
                :min="0"
                :max="30"
                :step="1"
                :display="`${Math.round(localSwitches.l3_press_guard_ms)} ms`"
                @update:model-value="(v) => updateClickGuard('l3_press_guard_ms', v, false)"
                @commit="commitCurrentSwitches"
              />
            </div>
            <input
              type="range"
              min="0"
              max="30"
              step="1"
              :value="Math.round(localSwitches.l3_press_guard_ms)"
              @input="updateClickGuard('l3_press_guard_ms', Number(($event.target as HTMLInputElement).value), false)"
              @change="updateClickGuard('l3_press_guard_ms', Number(($event.target as HTMLInputElement).value), true)"
            />
          </div>
        </div>

        <div class="strip-block">
          <div class="card-title">
            <span>{{ t("module.switchChannelTitle") }}</span>
            <button
              type="button"
              class="btn"
              style="padding: 2px 8px; font-size: 11px"
              :class="{ 'just-applied': appliedFlashKey === 'sw-copy-all' }"
              @click="applySwitchGroupToAll"
            >
              {{ t("module.applyAll") }}
            </button>
          </div>
          <div class="seg-group" style="grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 3px">
            <button
              v-for="k in (['bumpers', 'face', 'dpad', 'stick_clicks'] as SwitchGroupKey[])"
              :key="k"
              type="button"
              class="seg-btn"
              style="padding: 5px 4px; font-size: 11px"
              :class="{ active: selectedSwitchGroup === k }"
              @click="selectedSwitchGroup = k"
            >
              {{ SWITCH_GROUP_LABELS[k] }}
            </button>
          </div>

          <div class="mod-preset-grid" style="margin-top: 6px">
            <button
              v-for="sp in switchPresets"
              :key="sp.kind"
              type="button"
              class="mod-preset-card"
              :class="{
                active: activeSwitchGroupCfg.kind === sp.kind,
                'just-applied': appliedFlashKey === `sw-hw:${sp.kind}`,
              }"
              :title="`${sp.architecture} · ${tPresetDesc(sp.kind, sp.summary)}`"
              @click="applySwitchPreset(sp)"
            >
              <span class="mod-preset-name">{{ SWITCH_SHORT_LABELS[sp.kind] }}</span>
              <span class="mod-preset-meta">Hold {{ sp.config.release_hold_ms }} / Ch {{ sp.config.chatter_guard_ms }}ms</span>
            </button>
            <button
              type="button"
              class="mod-preset-card mod-preset-wide"
              :class="{ active: activeSwitchGroupCfg.kind === 'custom', 'just-applied': appliedFlashKey === 'sw-hw:custom' }"
              @click="selectSwitchCustomKind"
            >
              <span class="mod-preset-name">{{ t("stick.curveCustom") }}</span>
              <span class="mod-preset-meta">0 ms Press Edge</span>
            </button>
          </div>
          <div v-if="activeSwitchPresetInfo" class="mod-arch-note">
            <strong>{{ activeSwitchPresetInfo.architecture }}:</strong> {{ tPresetDesc(activeSwitchPresetInfo.kind, activeSwitchPresetInfo.summary) }}
          </div>

          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("module.swHold") }}</span>
              <ValStepper
                :model-value="Math.round(activeSwitchGroupCfg.release_hold_ms * 10)"
                :min="0"
                :max="200"
                :step="1"
                :display="`${activeSwitchGroupCfg.release_hold_ms.toFixed(1)} ms`"
                @update:model-value="(v) => updateSwitchGroupParam('release_hold_ms', v / 10, false)"
                @commit="commitCurrentSwitches"
              />
            </div>
            <input
              type="range"
              min="0"
              max="200"
              step="1"
              :value="Math.round(activeSwitchGroupCfg.release_hold_ms * 10)"
              @input="updateSwitchGroupParam('release_hold_ms', Number(($event.target as HTMLInputElement).value) / 10, false)"
              @change="updateSwitchGroupParam('release_hold_ms', Number(($event.target as HTMLInputElement).value) / 10, true)"
            />
          </div>

          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("module.swChatter") }}</span>
              <ValStepper
                :model-value="Math.round(activeSwitchGroupCfg.chatter_guard_ms * 10)"
                :min="0"
                :max="250"
                :step="1"
                :display="`${activeSwitchGroupCfg.chatter_guard_ms.toFixed(1)} ms`"
                @update:model-value="(v) => updateSwitchGroupParam('chatter_guard_ms', v / 10, false)"
                @commit="commitCurrentSwitches"
              />
            </div>
            <input
              type="range"
              min="0"
              max="250"
              step="1"
              :value="Math.round(activeSwitchGroupCfg.chatter_guard_ms * 10)"
              @input="updateSwitchGroupParam('chatter_guard_ms', Number(($event.target as HTMLInputElement).value) / 10, false)"
              @change="updateSwitchGroupParam('chatter_guard_ms', Number(($event.target as HTMLInputElement).value) / 10, true)"
            />
          </div>
        </div>
      </template>
    </section>

    <!-- RIGHT TELEMETRY & PROBE STAGE -->
    <section class="oled-stage mod-stage">
      <!-- STICKS STAGE -->
      <template v-if="subTab === 'sticks'">
      <div class="telemetry-strip">
        <div class="tel-cell">
          <span class="tel-k">Active Module ({{ selectedSide === "right" ? "R" : "L" }})</span>
          <span class="tel-v">{{ SHORT_LABELS[activeMod.kind] }}</span>
        </div>
        <div class="tel-cell">
          <span class="tel-k">ADC 8-Bit → Virtual 16-Bit</span>
          <span class="tel-v">
            {{ rawSideXY[0] }},{{ rawSideXY[1] }} → {{ to16Bit(sideOut?.out_norm_x ?? 0) }}
          </span>
        </div>
        <div class="tel-cell">
          <span class="tel-k">Idle Drift Trim (X / Y)</span>
          <span class="tel-v">
            {{ activeDrift[0] >= 0 ? "+" : "" }}{{ activeDrift[0].toFixed(2) }}/{{ activeDrift[1] >= 0 ? "+" : "" }}{{ activeDrift[1].toFixed(2) }} LSB
          </span>
        </div>
        <div class="tel-cell">
          <span class="tel-k">Phase Lead · ViGEm</span>
          <span class="tel-v" style="display: inline-flex; align-items: center; gap: 6px">
            <span class="status-dot" :class="localConfig.low_latency_8k_16bit ? 'ok' : ''"></span>
            +{{ effPhaseLeadMs.toFixed(2) }}ms · {{ localConfig.low_latency_8k_16bit ? "8K" : "Std" }}
          </span>
        </div>
      </div>

      <!-- SENSOR LINEARITY & STICTION RESPONSE SCOPE -->
      <div class="mod-scope-card">
        <div class="mod-scope-head">
          <div>
            <div class="card-title">{{ t("module.transferTitle") }}</div>
            <div class="mod-sub">
              Pre-curve hardware equalization before your game curve &amp; RC filters run
            </div>
          </div>
          <div class="mod-legend mono">
            <span class="leg-item"><i class="leg-dot ref" /> {{ t("module.refTarget") }}</span>
            <span class="leg-item"><i class="leg-dot raw" /> {{ t("module.rawEst") }}</span>
            <span class="leg-item"><i class="leg-dot comp" /> {{ t("module.eqOut") }}</span>
            <span v-if="diagCompPath" class="leg-item"><i class="leg-dot diag" /> {{ t("module.diagEq") }}</span>
          </div>
        </div>

        <svg
          :viewBox="`0 0 ${W} ${H}`"
          class="mod-chart"
          aria-label="Sensor linearity transfer graph"
          @pointermove="handleChartPointerMove($event, 'stick')"
          @pointerleave="stickHoverX = null"
        >
          <defs>
            <linearGradient :id="stickChartGradId" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="var(--ice)" stop-opacity="0.16" />
              <stop offset="100%" stop-color="var(--ice)" stop-opacity="0.01" />
            </linearGradient>
          </defs>
          <rect
            :x="PAD_L"
            :y="PAD_T"
            :width="GW"
            :height="GH"
            rx="4"
            fill="var(--scope-dish)"
            stroke="var(--scope-grid)"
          />
          <line
            v-for="m in [0.1, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9]"
            :key="'hm' + m"
            :x1="PAD_L"
            :y1="PAD_T + GH * m"
            :x2="PAD_L + GW"
            :y2="PAD_T + GH * m"
            stroke="var(--scope-grid)"
            stroke-opacity="0.35"
            stroke-width="0.6"
          />
          <line
            v-for="m in [0.1, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9]"
            :key="'vm' + m"
            :x1="PAD_L + GW * m"
            :y1="PAD_T"
            :x2="PAD_L + GW * m"
            :y2="PAD_T + GH"
            stroke="var(--scope-grid)"
            stroke-opacity="0.35"
            stroke-width="0.6"
          />
          <line
            v-for="frac in [0.25, 0.5, 0.75]"
            :key="'h' + frac"
            :x1="PAD_L"
            :y1="PAD_T + GH * frac"
            :x2="PAD_L + GW"
            :y2="PAD_T + GH * frac"
            stroke="var(--scope-grid)"
          />
          <line
            v-for="frac in [0.25, 0.5, 0.75]"
            :key="'v' + frac"
            :x1="PAD_L + GW * frac"
            :y1="PAD_T"
            :x2="PAD_L + GW * frac"
            :y2="PAD_T + GH"
            stroke="var(--scope-grid)"
          />
          <!-- Area & Compensation Deviation Band -->
          <path v-if="compAreaPath" :d="compAreaPath" :fill="`url(#${stickChartGradId})`" />
          <path v-if="compDeviationBandPath" :d="compDeviationBandPath" fill="var(--ice)" fill-opacity="0.14" />
          <!-- Left Y Scale Ticks -->
          <text :x="PAD_L - 6" :y="PAD_T + 5" text-anchor="end" class="mod-axis">100%</text>
          <text :x="PAD_L - 6" :y="PAD_T + GH * 0.5 + 3" text-anchor="end" class="mod-axis">50%</text>
          <text :x="PAD_L - 6" :y="PAD_T + GH" text-anchor="end" class="mod-axis">0%</text>
          <!-- 1:1 Ideal Reference -->
          <line
            :x1="PAD_L"
            :y1="PAD_T + GH"
            :x2="PAD_L + GW"
            :y2="PAD_T"
            stroke="var(--scope-dash)"
            stroke-width="1.2"
            stroke-dasharray="4 3"
          />
          <!-- Estimated Uncompensated Sensor Curve -->
          <path
            :d="rawEstPath"
            fill="none"
            stroke="var(--warn)"
            stroke-width="1.5"
            stroke-dasharray="3 3"
            opacity="0.85"
          />
          <!-- Hardware Equalizer Output Curve -->
          <path
            :d="compPath"
            fill="none"
            stroke="var(--ice)"
            stroke-width="2.2"
            stroke-linecap="round"
          />
          <!-- 45-Degree Diagonal Harmonic Curve -->
          <path
            v-if="diagCompPath"
            :d="diagCompPath"
            fill="none"
            stroke="var(--ok)"
            stroke-width="1.5"
            stroke-dasharray="5 3"
            opacity="0.9"
          />
          <!-- Live Stick Marker -->
          <circle
            v-if="liveDotPos.active"
            :cx="liveDotPos.cx"
            :cy="liveDotPos.cy"
            r="4.5"
            fill="var(--coral)"
            stroke="var(--scope-ink)"
            stroke-width="1.2"
          />
          <!-- Interactive Hover Crosshair & Telemetry HUD -->
          <g v-if="compHoverReadout">
            <line
              :x1="toStickChartX(compHoverReadout.x)"
              :y1="PAD_T"
              :x2="toStickChartX(compHoverReadout.x)"
              :y2="PAD_T + GH"
              stroke="var(--coral)"
              stroke-opacity="0.45"
              stroke-dasharray="2.5 2.5"
            />
            <line
              :x1="PAD_L"
              :y1="toStickChartY(compHoverReadout.y)"
              :x2="PAD_L + GW"
              :y2="toStickChartY(compHoverReadout.y)"
              stroke="var(--coral)"
              stroke-opacity="0.45"
              stroke-dasharray="2.5 2.5"
            />
            <circle
              :cx="toStickChartX(compHoverReadout.x)"
              :cy="toStickChartY(compHoverReadout.y)"
              r="3.8"
              fill="var(--coral)"
              stroke="var(--scope-bg)"
              stroke-width="1.2"
            />
            <rect :x="PAD_L + 8" :y="PAD_T + 8" width="194" height="18" rx="4" fill="var(--scope-dish)" fill-opacity="0.94" stroke="var(--scope-grid)" />
            <text :x="PAD_L + 15" :y="PAD_T + 20" fill="var(--scope-ink)" font-size="9" class="mono">
              {{ Math.round(compHoverReadout.x * 100) }}% → {{ Math.round(compHoverReadout.y * 100) }}% · ×{{ compHoverReadout.slope.toFixed(2) }} · {{ t("curveEd.rawByte", { val: compHoverReadout.rawByte }) }}
            </text>
          </g>
          <text :x="PAD_L" :y="H - 7" class="mod-axis">{{ t("module.rest0") }}</text>
          <text :x="PAD_L + GW * 0.5" :y="H - 7" text-anchor="middle" class="mod-axis">
            {{ t("module.mid50") }}
          </text>
          <text :x="PAD_L + GW" :y="H - 7" text-anchor="end" class="mod-axis">{{ t("module.rim100") }}</text>
        </svg>

        <div class="mod-metrics-row mono">
          <span class="pill" :class="localConfig.low_latency_8k_16bit ? 'ok' : ''">
            {{ localConfig.low_latency_8k_16bit ? "16-Bit Sub-LSB Interp Active" : "Quantized Profile Mode" }}
          </span>
          <span class="pill">
            Diag 45° {{ Math.round(activeMod.diagonal_balance * 100) >= 0 ? "+" : "" }}{{ Math.round(activeMod.diagonal_balance * 100) }}%
          </span>
          <span class="pill">
            Stiction +{{ Math.round(activeMod.micro_stiction_comp * 100) }}%
          </span>
          <span class="pill">
            Snap Damp {{ Math.round(activeMod.spring_recoil_damping * 100) }}%
          </span>
        </div>
      </div>

      <!-- 3-STEP MODULE AUTO-DETECTOR -->
      <div class="mod-probe-card" :class="{ 'is-running': probeRunning }">
        <div class="mod-probe-head">
          <div>
            <div class="card-title">{{ t("module.probeTitle") }}</div>
            <div class="mod-sub">
              {{ t("hw.probeDesc") }}
            </div>
          </div>
          <span class="pill" :class="probeRunning ? 'info' : lastProbeResult ? 'ok' : ''">
            {{ probePhaseLabel }}
          </span>
        </div>

        <div v-if="!probeRunning" class="mod-probe-idle">
          <div class="mod-probe-steps">
            <span>{{ t("hw.probeStep1") }}</span>
            <span>{{ t("hw.probeStep2") }}</span>
            <span>{{ t("hw.probeStep3") }}</span>
          </div>
          <div style="display: flex; gap: 8px; flex-wrap: wrap; align-items: center">
            <button
              type="button"
              class="btn btn-primary"
              :disabled="!telemetry?.connected"
              @click="emit('start-probe', selectedSide)"
            >
              {{ t("module.startProbe") }} ({{ selectedSide === "right" ? t("nav.rightStick") : t("nav.leftStick") }})
            </button>
            <span v-if="!telemetry?.connected" class="mod-sub">
              {{ t("hw.probeConnectHint") }}
            </span>
          </div>
        </div>

        <div v-else-if="probeSnap" class="mod-probe-active">
          <div class="wiz-head mono">
            <span>Target: {{ probeSnap.active_side === "left" ? "Left Stick" : "Right Stick" }}</span>
            <span style="color: var(--ice)">
              <template v-if="probeSnap.phase === 'idle_noise'">
                {{ Math.round(probeSnap.idle_progress * 100) }}% sampled
              </template>
              <template v-else-if="probeSnap.phase === 'diagonal_sweep'">
                {{ Math.round(probeSnap.sweep_coverage_pct) }}% sectors
              </template>
              <template v-else-if="probeSnap.phase === 'release_snapback'">
                {{ probeSnap.release_count }} / {{ probeSnap.release_target }} flicks
              </template>
            </span>
          </div>

          <p class="wiz-desc">
            <template v-if="probeSnap.phase === 'idle_noise'">
              {{ t("hw.probeIdle") }}
            </template>
            <template v-else-if="probeSnap.phase === 'diagonal_sweep'">
              {{ t("hw.probeSweep") }}
            </template>
            <template v-else-if="probeSnap.phase === 'release_snapback'">
              {{ t("hw.probeFlick", { count: String(probeSnap.release_target) }) }}
            </template>
          </p>

          <div class="wiz-progress" v-if="probeSnap.phase === 'idle_noise'">
            <div class="wiz-fill" :style="{ width: `${Math.round(probeSnap.idle_progress * 100)}%` }" />
          </div>
          <div class="wiz-progress" v-else-if="probeSnap.phase === 'diagonal_sweep'">
            <div class="wiz-fill ok" :style="{ width: `${Math.round(probeSnap.sweep_coverage_pct)}%` }" />
          </div>
          <div class="wiz-progress" v-else-if="probeSnap.phase === 'release_snapback'">
            <div
              class="wiz-fill ok"
              :style="{
                width: `${Math.min(100, Math.round((probeSnap.release_count / Math.max(1, probeSnap.release_target)) * 100))}%`,
              }"
            />
          </div>

          <div class="mod-metrics-row mono">
            <span class="pill">RMS {{ probeSnap.idle_rms_lsb.toFixed(2) }} LSB</span>
            <span class="pill">Drift {{ probeSnap.drift_span_lsb.toFixed(2) }} LSB</span>
            <span class="pill">Diag Err {{ probeSnap.diag_err_pct.toFixed(1) }}%</span>
            <span class="pill">Rebound {{ probeSnap.rebound_pct.toFixed(1) }}%</span>
          </div>

          <div style="display: flex; gap: 8px; flex-wrap: wrap">
            <button
              v-if="probeSnap.phase === 'idle_noise' || probeSnap.phase === 'diagonal_sweep'"
              type="button"
              class="btn"
              @click="emit('advance-probe')"
            >
              {{ t("cal.advance") }}
            </button>
            <button
              v-if="probeSnap.phase === 'release_snapback' || probeSnap.phase === 'diagonal_sweep'"
              type="button"
              class="btn btn-primary"
              @click="emit('finish-probe')"
            >
              {{ t("module.finishClassify") }}
            </button>
            <button type="button" class="btn" @click="emit('cancel-probe')">
              {{ t("cal.cancel") }}
            </button>
          </div>
        </div>

        <!-- READ-ONLY PROBE ANALYSIS RESULT -->
        <div v-if="lastProbeResult && !probeRunning" class="mod-result-box">
          <div class="mod-result-head">
            <span class="mono" style="font-weight: 600; color: var(--text)">
              {{ lastProbeResult.side === "right" ? t("nav.rightStick") : t("nav.leftStick") }}: {{ recommendedPresetLabel }}
            </span>
            <span class="pill ok">{{ lastProbeResult.confidence_pct }}%</span>
          </div>
          <p class="mod-result-reason">{{ lastProbeResult.reason }}</p>
          <div class="mod-metrics-row mono">
            <span class="pill">RMS {{ lastProbeResult.idle_rms_lsb.toFixed(2) }} LSB</span>
            <span class="pill">Drift {{ lastProbeResult.drift_span_lsb.toFixed(2) }} LSB</span>
            <span class="pill">Diag {{ lastProbeResult.diag_err_pct.toFixed(1) }}%</span>
            <span class="pill">Rebound {{ lastProbeResult.rebound_pct.toFixed(1) }}%</span>
            <span class="pill">VelMax {{ lastProbeResult.return_vel_max.toFixed(1) }}/s</span>
          </div>
          <div style="display: flex; gap: 8px; flex-wrap: wrap; margin-top: 6px">
            <button
              type="button"
              class="btn btn-primary"
              :class="{ 'just-applied': appliedFlashKey === 'hw-apply-probe:preset' }"
              @click="applyMeasuredResult('preset')"
            >
              {{ t("module.applyPreset") }} ({{ recommendedPresetLabel }})
            </button>
            <button
              type="button"
              class="btn"
              :class="{ 'just-applied': appliedFlashKey === 'hw-apply-probe:custom' }"
              @click="applyMeasuredResult('custom')"
            >
              {{ t("module.applyCustom") }}
            </button>
          </div>
        </div>
      </div>
      </template>

      <!-- TRIGGERS HARDWARE STAGE -->
      <template v-else-if="subTab === 'triggers'">
        <div class="telemetry-strip">
          <div class="tel-cell">
            <span class="tel-k">Active Trigger ({{ selectedTrigSide === "right" ? "R2" : "L2" }})</span>
            <span class="tel-v">{{ TRIGGER_SHORT_LABELS[activeTrigHw.kind] }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">ADC 8-Bit → Virtual 16-Bit</span>
            <span class="tel-v">
              {{ activeTrigRaw }} → {{ Math.round((activeTrigOut?.out_norm ?? 0) * 65535) }}
            </span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">Spray Hold / Bounce</span>
            <span class="tel-v" style="color: var(--ice)">
              {{ activeTrigHw.spray_hold_ms.toFixed(1) }}ms / {{ activeTrigHw.post_release_chatter_ms.toFixed(1) }}ms
            </span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">Pull Lead · ViGEm</span>
            <span class="tel-v" :style="{ color: activeTrigHw.kind === 'raw_bypass' ? 'var(--muted)' : 'var(--ok)' }">
              +{{ activeTrigPhaseLeadMs.toFixed(2) }}ms · {{ activeTrigHw.kind === "raw_bypass" ? "Bypassed" : "0µs Edge" }}
            </span>
          </div>
        </div>

        <div class="mod-scope-card">
          <div class="mod-scope-head">
            <div>
              <div class="card-title">{{ t("module.trigTransferTitle") }}</div>
              <div class="mod-sub">
                Upstream potentiometer / Hall / mouse-click equalization preserving profile Hair Trigger curves
              </div>
            </div>
            <div class="mod-legend mono">
              <span class="leg-item"><i class="leg-dot ref" /> {{ t("module.refTarget") }}</span>
              <span class="leg-item"><i class="leg-dot comp" /> {{ t("module.eqOut") }}</span>
            </div>
          </div>

          <svg
            :viewBox="`0 0 ${W} ${H}`"
            class="mod-chart"
            aria-label="Trigger sensor transfer curve"
            @pointermove="handleChartPointerMove($event, 'trig')"
            @pointerleave="trigHoverX = null"
          >
            <defs>
              <linearGradient :id="trigChartGradId" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color="var(--ice)" stop-opacity="0.16" />
                <stop offset="100%" stop-color="var(--ice)" stop-opacity="0.01" />
              </linearGradient>
            </defs>
            <rect :x="PAD_L" :y="PAD_T" :width="GW" :height="GH" rx="4" fill="var(--scope-dish)" stroke="var(--scope-grid)" />
            <line v-for="m in [0.1, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9]" :key="'thm' + m" :x1="PAD_L" :y1="PAD_T + GH * m" :x2="PAD_L + GW" :y2="PAD_T + GH * m" stroke="var(--scope-grid)" stroke-opacity="0.35" stroke-width="0.6" />
            <line v-for="m in [0.1, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9]" :key="'tvm' + m" :x1="PAD_L + GW * m" :y1="PAD_T" :x2="PAD_L + GW * m" :y2="PAD_T + GH" stroke="var(--scope-grid)" stroke-opacity="0.35" stroke-width="0.6" />
            <line v-for="frac in [0.25, 0.5, 0.75]" :key="'th' + frac" :x1="PAD_L" :y1="PAD_T + GH * frac" :x2="PAD_L + GW" :y2="PAD_T + GH * frac" stroke="var(--scope-grid)" />
            <line v-for="frac in [0.25, 0.5, 0.75]" :key="'tv' + frac" :x1="PAD_L + GW * frac" :y1="PAD_T" :x2="PAD_L + GW * frac" :y2="PAD_T + GH" stroke="var(--scope-grid)" />
            <path v-if="triggerAreaPath" :d="triggerAreaPath" :fill="`url(#${trigChartGradId})`" />
            <path v-if="triggerDeviationBandPath" :d="triggerDeviationBandPath" fill="var(--ice)" fill-opacity="0.14" />
            <text :x="PAD_L - 6" :y="PAD_T + 5" text-anchor="end" class="mod-axis">100%</text>
            <text :x="PAD_L - 6" :y="PAD_T + GH * 0.5 + 3" text-anchor="end" class="mod-axis">50%</text>
            <text :x="PAD_L - 6" :y="PAD_T + GH" text-anchor="end" class="mod-axis">0%</text>
            <line :x1="PAD_L" :y1="PAD_T + GH" :x2="PAD_L + GW" :y2="PAD_T" stroke="var(--scope-dash)" stroke-width="1.2" stroke-dasharray="4 3" />
            <path :d="triggerCompPath" fill="none" stroke="var(--ice)" stroke-width="2.2" stroke-linecap="round" />
            <circle v-if="triggerLiveDot.active" :cx="triggerLiveDot.cx" :cy="triggerLiveDot.cy" r="7.5" fill="var(--coral)" fill-opacity="0.22" />
            <circle v-if="triggerLiveDot.active" :cx="triggerLiveDot.cx" :cy="triggerLiveDot.cy" r="4.5" fill="var(--coral)" stroke="var(--scope-ink)" stroke-width="1.2" />
            <g v-if="triggerHoverReadout">
              <line
                :x1="toStickChartX(triggerHoverReadout.x)"
                :y1="PAD_T"
                :x2="toStickChartX(triggerHoverReadout.x)"
                :y2="PAD_T + GH"
                stroke="var(--coral)"
                stroke-opacity="0.45"
                stroke-dasharray="2.5 2.5"
              />
              <line
                :x1="PAD_L"
                :y1="toStickChartY(triggerHoverReadout.y)"
                :x2="PAD_L + GW"
                :y2="toStickChartY(triggerHoverReadout.y)"
                stroke="var(--coral)"
                stroke-opacity="0.45"
                stroke-dasharray="2.5 2.5"
              />
              <circle
                :cx="toStickChartX(triggerHoverReadout.x)"
                :cy="toStickChartY(triggerHoverReadout.y)"
                r="3.8"
                fill="var(--coral)"
                stroke="var(--scope-bg)"
                stroke-width="1.2"
              />
              <rect :x="PAD_L + 8" :y="PAD_T + 8" width="194" height="18" rx="4" fill="var(--scope-dish)" fill-opacity="0.94" stroke="var(--scope-grid)" />
              <text :x="PAD_L + 15" :y="PAD_T + 20" fill="var(--scope-ink)" font-size="9" class="mono">
                {{ Math.round(triggerHoverReadout.x * 100) }}% → {{ Math.round(triggerHoverReadout.y * 100) }}% · ×{{ triggerHoverReadout.slope.toFixed(2) }} · {{ t("curveEd.rawByte", { val: triggerHoverReadout.rawByte }) }}
              </text>
            </g>
            <text :x="PAD_L" :y="H - 7" class="mod-axis">{{ t("module.rest0") }}</text>
            <text :x="PAD_L + GW * 0.5" :y="H - 7" text-anchor="middle" class="mod-axis">{{ t("module.stroke50") }}</text>
            <text :x="PAD_L + GW" :y="H - 7" text-anchor="end" class="mod-axis">{{ t("module.bottom100") }}</text>
          </svg>

          <div class="mod-metrics-row mono">
            <span class="pill" :class="activeTrigHw.kind !== 'raw_bypass' && !activeTrigHw.snap_binary && localConfig.low_latency_8k_16bit ? 'ok' : ''">
              {{ activeTrigHw.kind === "raw_bypass" ? "Raw 1:1 Passthrough" : activeTrigHw.snap_binary ? "Binary Microswitch Snap" : localConfig.low_latency_8k_16bit ? "16-Bit Pull ZOH & Sub-LSB Active" : "Linear Trigger Conditioned" }}
            </span>
            <span class="pill">Noise ±{{ activeTrigHw.idle_noise_lsb.toFixed(2) }} LSB</span>
            <span class="pill">Out Raw Norm {{ ((activeTrigOut?.out_norm ?? 0) * 100).toFixed(1) }}%</span>
          </div>
        </div>
      </template>

      <!-- DIGITAL SWITCHES & D-PAD STAGE -->
      <template v-else>
        <div class="telemetry-strip">
          <div class="tel-cell">
            <span class="tel-k">Dropouts Bridged</span>
            <span class="tel-v" style="color: var(--ok)">{{ hwStats.dropouts_bridged }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">Bounce Blocked</span>
            <span class="tel-v" style="color: var(--ice)">{{ hwStats.chatter_blocked }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">D-Pad Diagonals Blocked</span>
            <span class="tel-v" style="color: var(--coral)">{{ hwStats.dpad_diagonals_blocked }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">L3/R3 Slips Blocked</span>
            <span class="tel-v" style="color: var(--warn)">{{ hwStats.stick_clicks_blocked }}</span>
          </div>
        </div>

        <div class="mod-scope-card">
          <div class="mod-scope-head">
            <div>
              <div class="card-title">{{ t("module.switchMonitorTitle") }}</div>
              <div class="mod-sub">
                Live comparison between Raw USB HID switches and Clean Virtual DS4 Output (0 ms rising edge on all action buttons)
              </div>
            </div>
            <button type="button" class="btn" @click="emit('reset-switch-stats'); emit('notify', 'Switch Protection Counters Reset', 'sw-reset-stats')">
              {{ t("module.resetStats") }}
            </button>
          </div>

          <div class="sw-matrix-grid mono">
            <div class="sw-group-card">
              <div class="sw-group-head">
                <span>Right Face (△ ○ ✕ □)</span>
                <span class="pill">{{ SWITCH_SHORT_LABELS[localSwitches.face.kind] }}</span>
              </div>
              <div class="sw-pills">
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.triangle, out: condDecodedBtns.triangle }">△</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.circle, out: condDecodedBtns.circle }">○</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.cross, out: condDecodedBtns.cross }">✕</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.square, out: condDecodedBtns.square }">□</span>
              </div>
            </div>

            <div class="sw-group-card">
              <div class="sw-group-head">
                <span>Left D-Pad (↑ → ↓ ←)</span>
                <span class="pill" :class="localSwitches.dpad_strict_4way ? 'ok' : ''">
                  {{ localSwitches.dpad_strict_4way ? "4-Way Lock" : "8-Way" }}
                </span>
              </div>
              <div class="sw-pills">
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.up, out: condDecodedBtns.up }">↑</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.right, out: condDecodedBtns.right }">→</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.down, out: condDecodedBtns.down }">↓</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.left, out: condDecodedBtns.left }">←</span>
              </div>
            </div>

            <div class="sw-group-card">
              <div class="sw-group-head">
                <span>Bumpers (L1 / R1)</span>
                <span class="pill">{{ SWITCH_SHORT_LABELS[localSwitches.bumpers.kind] }}</span>
              </div>
              <div class="sw-pills">
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.l1, out: condDecodedBtns.l1 }">L1</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.r1, out: condDecodedBtns.r1 }">R1</span>
              </div>
            </div>

            <div class="sw-group-card">
              <div class="sw-group-head">
                <span>Stick Clicks (L3 / R3)</span>
                <span class="pill">{{ Math.round(localSwitches.l3_press_guard_ms) }} / {{ Math.round(localSwitches.r3_press_guard_ms) }}ms</span>
              </div>
              <div class="sw-pills">
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.l3, out: condDecodedBtns.l3 }">L3</span>
                <span class="sw-pill" :class="{ raw: rawDecodedBtns.r3, out: condDecodedBtns.r3 }">R3</span>
              </div>
            </div>
          </div>

          <div class="mod-metrics-row mono">
            <span class="pill ok">Action Press Lag: 0.00 ms</span>
            <span class="pill">System Bits (Create/Options/PS/TP): Pass-Through</span>
            <span class="pill">Raw Mask: 0x{{ (telemetry?.raw_buttons ?? 0x0008).toString(16).padStart(4, "0").toUpperCase() }} → 0x{{ hwStats.conditioned_buttons.toString(16).padStart(4, "0").toUpperCase() }}</span>
          </div>
        </div>
      </template>
    </section>
  </div>
</template>

<style scoped>
.mod-stage {
  display: flex;
  flex-direction: column;
  gap: 14px;
  overflow-y: auto;
}

.mod-hint,
.mod-arch-note,
.mod-sub {
  font-size: 11px;
  color: var(--muted);
  line-height: 1.4;
  margin: 0;
}

.mod-arch-note {
  padding: 6px 8px;
  border-radius: var(--radius-ctrl);
  background: var(--well);
  border: 1px solid var(--line);
}

.mod-arch-note strong {
  color: var(--text);
  font-weight: 600;
}

.mod-preset-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px;
}

.mod-preset-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  justify-content: center;
  gap: 2px;
  min-height: 46px;
  padding: 7px 10px;
  border-radius: var(--radius-ctrl);
  background: var(--well);
  border: 1px solid var(--line);
  color: var(--muted);
  cursor: pointer;
  text-align: left;
  transition:
    border-color var(--dur-fast) var(--ease-ui),
    color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui),
    transform var(--dur-fast) var(--ease-ui);
}

.mod-preset-card.mod-preset-wide {
  grid-column: 1 / -1;
  flex-direction: row;
  align-items: center;
  justify-content: space-between;
  min-height: 36px;
}

.mod-preset-card:hover {
  border-color: var(--line-hi);
  color: var(--text);
}

.mod-preset-card:active {
  transform: scale(0.985);
}

.mod-preset-card.active {
  background: var(--panel-2);
  border-color: var(--line-hi);
  box-shadow: inset 0 1px 0 var(--bevel-hi), inset 3px 0 0 var(--coral);
  color: var(--text);
}

.mod-preset-name {
  font-size: 12px;
  font-weight: 600;
  line-height: 1.25;
}

.mod-preset-meta {
  font-family: var(--ui-font);
  font-variant-numeric: tabular-nums;
  font-size: 11px;
  opacity: 0.78;
}

.mod-scope-card,
.mod-probe-card {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.mod-probe-card.is-running {
  border-color: var(--ice-border);
}

.mod-scope-head,
.mod-probe-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  flex-wrap: wrap;
}

.mod-legend {
  display: flex;
  gap: 10px;
  align-items: center;
  font-size: 10.5px;
  color: var(--muted);
  flex-wrap: wrap;
}

.leg-item {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.leg-dot {
  width: 8px;
  height: 2px;
  display: inline-block;
  border-radius: 1px;
}

.leg-dot.ref {
  background: var(--scope-dash);
}

.leg-dot.raw {
  background: var(--warn);
}

.leg-dot.comp {
  background: var(--ice);
}

.leg-dot.diag {
  background: var(--ok);
}

.mod-chart {
  width: 100%;
  height: auto;
  display: block;
}

.mod-axis {
  fill: var(--muted);
  font-family: var(--mono);
  font-size: 9.5px;
}

.mod-metrics-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.mod-probe-idle,
.mod-probe-active {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.mod-probe-steps {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  font-size: 11px;
  color: var(--muted);
}

.mod-probe-steps span {
  padding: 7px 9px;
  border-radius: var(--radius-ctrl);
  background: var(--panel);
  border: 1px solid var(--line);
}

.mod-probe-steps strong {
  color: var(--text);
}

.wiz-head {
  display: flex;
  justify-content: space-between;
  font-size: 11.5px;
  color: var(--text);
}

.wiz-desc {
  margin: 0;
  font-size: 11.5px;
  color: var(--muted);
}

.wiz-progress {
  height: 5px;
  border-radius: 99px;
  background: var(--panel-2);
  overflow: hidden;
}

.wiz-fill {
  height: 100%;
  background: var(--ice);
  transition: width 120ms linear;
}

.wiz-fill.ok {
  background: var(--ok);
}

.mod-result-box {
  margin-top: 2px;
  padding: 12px;
  border-radius: var(--radius-ctrl);
  background: var(--panel);
  border: 1px solid var(--line-hi);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.mod-result-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.mod-result-reason {
  margin: 0;
  font-size: 11.5px;
  color: var(--muted);
  line-height: 1.45;
}

.sw-matrix-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.sw-group-card {
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.sw-group-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  color: var(--muted);
}

.sw-pills {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.sw-pill {
  min-width: 34px;
  padding: 5px 8px;
  text-align: center;
  border-radius: var(--radius-ctrl);
  background: var(--well);
  border: 1px solid var(--line);
  color: var(--muted);
  font-size: 12px;
  font-weight: 600;
}

.sw-pill.raw:not(.out) {
  border-color: var(--warn-border);
  color: var(--warn);
}

.sw-pill.out {
  background: var(--coral-soft);
  border-color: var(--coral);
  color: var(--text);
}

@media (max-width: 900px) {
  .mod-probe-steps,
  .sw-matrix-grid {
    grid-template-columns: 1fr;
  }
}
</style>
