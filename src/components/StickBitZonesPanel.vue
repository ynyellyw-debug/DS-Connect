<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { t } from "../i18n";
import { appendTrailPoint, computeTickArcMarks, type Point2D } from "../utils/diagramGeometry";
import ValStepper from "./ValStepper.vue";
import type {
  BitZoneActivationMode,
  RadialBitZone,
  StickBitZoneLayer,
  StickBitZonesConfig,
  StickOutput,
  StickSide,
} from "../types";

const props = defineProps<{
  side: StickSide;
  sideLabel: string;
  bitZones: StickBitZonesConfig;
  output: StickOutput;
  lowLatencyEnabled: boolean;
}>();

const emit = defineEmits<{
  "update-bit-zones": [config: StickBitZonesConfig, immediate: boolean];
  "copy-to-other": [];
  reset: [];
  notify: [text: string, flashKey?: string];
}>();

function cloneBz(bz: StickBitZonesConfig): StickBitZonesConfig {
  return JSON.parse(JSON.stringify(bz)) as StickBitZonesConfig;
}

const localBz = ref<StickBitZonesConfig>(cloneBz(props.bitZones));
const editingLayer = ref<"base" | "combat">("base");
const activeFlash = ref("");

watch(
  () => props.bitZones,
  (val) => {
    localBz.value = cloneBz(val);
  },
  { deep: true }
);

function flash(key: string) {
  activeFlash.value = key;
  window.setTimeout(() => {
    if (activeFlash.value === key) activeFlash.value = "";
  }, 650);
}

function commitBz(next: StickBitZonesConfig, immediate = true) {
  const cloned = cloneBz(next);
  localBz.value = cloned;
  emit("update-bit-zones", cloneBz(cloned), immediate);
}

const activeLayer = computed<StickBitZoneLayer>(() =>
  editingLayer.value === "combat" ? localBz.value.combat : localBz.value.base
);

function mutateActiveLayer(mutator: (layer: StickBitZoneLayer) => void, immediate = true) {
  const next = cloneBz(localBz.value);
  const target = editingLayer.value === "combat" ? next.combat : next.base;
  mutator(target);
  commitBz(next, immediate);
}

const DIRS = [
  { idx: 0, pair: 4, label: "Up", short: "Up 0°", deg: 0 },
  { idx: 1, pair: 7, label: "Up-Right", short: "UR 45°", deg: 45 },
  { idx: 2, pair: 6, label: "Right", short: "R 90°", deg: 90 },
  { idx: 3, pair: 5, label: "Down-Right", short: "DR 135°", deg: 135 },
  { idx: 4, pair: 0, label: "Down", short: "Down 180°", deg: 180 },
  { idx: 5, pair: 3, label: "Down-Left", short: "DL 225°", deg: 225 },
  { idx: 6, pair: 2, label: "Left", short: "L 270°", deg: 270 },
  { idx: 7, pair: 1, label: "Up-Left", short: "UL 315°", deg: 315 },
] as const;

const RING_NAMES = ["Centre", "Middle", "Edge", "Outer"] as const;

function bitStepperNum(bits: number | null): number {
  return bits === null ? 15 : Math.max(2, Math.min(14, bits));
}

function formatRingBits(bits: number | null): string {
  return bits === null ? "FULL (16b)" : `${bits}-bit`;
}

function dirStepperNum(bits: number | null): number {
  return bits === null ? 1 : Math.max(2, Math.min(14, bits));
}

function formatDirBits(bits: number | null): string {
  return bits === null ? "Off" : `${bits}-bit`;
}

function setRadialCount(cnt: number) {
  mutateActiveLayer((l) => {
    l.radial_enabled = true;
    l.radial_count = cnt;
    const step = 1 / cnt;
    for (let i = 0; i < cnt; i++) {
      if (i === cnt - 1) l.radial_zones[i].end_pct = 1.0;
      else if (l.radial_zones[i].end_pct >= 0.99 || l.radial_zones[i].end_pct < 0.08) {
        l.radial_zones[i].end_pct = Number(((i + 1) * step).toFixed(2));
      }
    }
    normalizeRadialOrder(l);
  }, true);
}

function normalizeRadialOrder(l: StickBitZoneLayer) {
  const cnt = Math.max(1, Math.min(4, l.radial_count));
  for (let i = 0; i < cnt - 1; i++) {
    const minNext = i === 0 ? 0.1 : Math.min(0.95, l.radial_zones[i - 1].end_pct + 0.05);
    const maxHere = 0.95 - (cnt - 2 - i) * 0.04;
    l.radial_zones[i].end_pct = Number(
      Math.max(minNext, Math.min(maxHere, l.radial_zones[i].end_pct)).toFixed(2)
    );
  }
  l.radial_zones[cnt - 1].end_pct = 1.0;
}

function setRingBits(idx: number, rawVal: number, immediate: boolean) {
  mutateActiveLayer((l) => {
    l.radial_zones[idx].bits = rawVal >= 15 ? null : Math.max(2, Math.min(14, Math.round(rawVal)));
  }, immediate);
}

function setRingEndPct(idx: number, pctVal: number, immediate: boolean) {
  mutateActiveLayer((l) => {
    l.radial_zones[idx].end_pct = pctVal;
    normalizeRadialOrder(l);
  }, immediate);
}

function setDirBit(idx: number, rawVal: number, immediate: boolean) {
  mutateActiveLayer((l) => {
    const mapped = rawVal <= 1 ? null : Math.max(2, Math.min(14, Math.round(rawVal)));
    l.dir_bits[idx] = mapped;
    if (l.directional_mode === "in_pairs") {
      const pairIdx = DIRS[idx].pair;
      l.dir_bits[pairIdx] = mapped;
    }
  }, immediate);
}

function setLayoutChip(preset: "l1_r1" | "l2_r1" | "l2_r2" | "all") {
  const next = cloneBz(localBz.value);
  next.combat_enabled = true;
  if (next.combat_activation === "always") next.combat_activation = "ads_or_firing";
  if (preset === "l1_r1") {
    next.combat_sources = { ads_l1: true, ads_l2: false, fire_r1: true, fire_r2: false };
  } else if (preset === "l2_r1") {
    next.combat_sources = { ads_l1: false, ads_l2: true, fire_r1: true, fire_r2: false };
  } else if (preset === "l2_r2") {
    next.combat_sources = { ads_l1: false, ads_l2: true, fire_r1: false, fire_r2: true };
  } else {
    next.combat_sources = { ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true };
  }
  commitBz(next, true);
  flash(`layout:${preset}`);
  emit("notify", `Combat Input Sources updated (${preset.toUpperCase()})`, `bz-layout:${preset}`);
}

function makeDefaultLayer(): StickBitZoneLayer {
  return {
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
  };
}

type PresetKind =
  | "off"
  | "treshold_13"
  | "vortex_combat"
  | "beam_lock"
  | "laser_full_10"
  | "strafe_2bit"
  | "strafe_4bit";

function applyPreset(kind: PresetKind) {
  const next = cloneBz(localBz.value);
  if (kind === "off") {
    next.enabled = false;
    commitBz(next, true);
    flash("preset:off");
    emit("notify", `${props.sideLabel} Bit Zones: Off`, "bz:off");
    return;
  }
  next.enabled = true;
  if (kind === "treshold_13") {
    next.base = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 2,
      radial_zones: [
        { end_pct: 0.48, bits: null },
        { end_pct: 1.0, bits: 10 },
        { end_pct: 1.0, bits: 10 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.05,
    };
    next.combat_enabled = true;
    next.combat_activation = "ads_or_firing";
    next.combat_sources = { ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true };
    next.combat_blend_ms = 16;
    next.combat = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.56, bits: null },
        { end_pct: 0.82, bits: 14 },
        { end_pct: 1.0, bits: 12 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.04,
    };
    editingLayer.value = "combat";
    emit("notify", "Applied Treshold 13 (1x–10x Combat 16/14/12 + Hipfire 16/10)", "bz:treshold_13");
  } else if (kind === "vortex_combat") {
    next.base = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.5, bits: 14 },
        { end_pct: 0.75, bits: 12 },
        { end_pct: 1.0, bits: 10 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.04,
    };
    next.combat_enabled = true;
    next.combat_activation = "ads_or_firing";
    next.combat_blend_ms = 20;
    next.combat = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.6, bits: null },
        { end_pct: 0.82, bits: 14 },
        { end_pct: 1.0, bits: 12 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.04,
    };
    editingLayer.value = "base";
    emit("notify", "Applied Vortex 14/12/10 + ADS/Shoot Smooth", "bz:vortex_combat");
  } else if (kind === "beam_lock") {
    next.base = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.5, bits: 14 },
        { end_pct: 0.8, bits: 12 },
        { end_pct: 1.0, bits: 12 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.03,
    };
    next.combat_enabled = true;
    next.combat_activation = "ads_or_firing";
    next.combat_sources = { ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true };
    next.combat_blend_ms = 16;
    next.combat = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 3,
      radial_zones: [
        { end_pct: 0.45, bits: 14 },
        { end_pct: 0.75, bits: 10 },
        { end_pct: 1.0, bits: 8 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.03,
    };
    emit("notify", "Applied Mid/Long Beam Lock (Combat 14/10/8)", "bz:beam_lock");
  } else if (kind === "laser_full_10") {
    next.base = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 2,
      radial_zones: [
        { end_pct: 0.45, bits: null },
        { end_pct: 1.0, bits: 10 },
        { end_pct: 1.0, bits: 10 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.05,
    };
    next.combat_enabled = true;
    next.combat_activation = "ads_or_firing";
    next.combat_blend_ms = 20;
    next.combat = {
      ...makeDefaultLayer(),
      radial_enabled: true,
      radial_count: 2,
      radial_zones: [
        { end_pct: 0.65, bits: null },
        { end_pct: 1.0, bits: 12 },
        { end_pct: 1.0, bits: 12 },
        { end_pct: 1.0, bits: null },
      ],
      blend_width: 0.05,
    };
    emit("notify", "Applied Laser Aim (FULL Centre -> 10-bit Edge)", "bz:laser_full_10");
  } else if (kind === "strafe_2bit") {
    next.combat_enabled = false;
    next.base = {
      ...makeDefaultLayer(),
      radial_enabled: false,
      directional_enabled: true,
      directional_mode: "in_pairs",
      dir_bits: [null, null, 2, null, null, null, 2, null],
      straight_pct: 0.7,
    };
    editingLayer.value = "base";
    emit("notify", "Applied 2-Bit Instant Strafe (L/R Snap · 70%)", "bz:strafe_2bit");
  } else {
    next.combat_enabled = false;
    next.base = {
      ...makeDefaultLayer(),
      radial_enabled: false,
      directional_enabled: true,
      directional_mode: "in_pairs",
      dir_bits: [null, null, 4, null, null, null, 4, null],
      straight_pct: 0.65,
    };
    editingLayer.value = "base";
    emit("notify", "Applied 4-Bit Tactical Strafe (L/R · 65%)", "bz:strafe_4bit");
  }
  flash(`preset:${kind}`);
  commitBz(next, true);
}

// --- Polar & Radial SVG Geometry ---
const CX = 130;
const CY = 130;
const R = 104;

const visibleRings = computed(() => {
  const l = activeLayer.value;
  if (!l.radial_enabled) return [] as Array<RadialBitZone & { rPx: number; label: string }>;
  const cnt = Math.max(1, Math.min(4, l.radial_count));
  const out: Array<RadialBitZone & { rPx: number; label: string }> = [];
  for (let i = 0; i < cnt; i++) {
    const z = l.radial_zones[i];
    out.push({
      ...z,
      rPx: (i === cnt - 1 ? 1.0 : z.end_pct) * R,
      label: z.bits === null ? "FULL" : `${z.bits}b`,
    });
  }
  return out;
});

function sectorArcPath(centerDeg: number, halfDeg: number, radiusPx: number): string {
  const a1 = ((centerDeg - halfDeg) * Math.PI) / 180;
  const a2 = ((centerDeg + halfDeg) * Math.PI) / 180;
  const x1 = CX + radiusPx * Math.sin(a1);
  const y1 = CY - radiusPx * Math.cos(a1);
  const x2 = CX + radiusPx * Math.sin(a2);
  const y2 = CY - radiusPx * Math.cos(a2);
  return `M ${CX} ${CY} L ${x1.toFixed(1)} ${y1.toFixed(1)} A ${radiusPx} ${radiusPx} 0 0 1 ${x2.toFixed(1)} ${y2.toFixed(1)} Z`;
}

const straightCorridorPaths = computed(() => {
  const l = activeLayer.value;
  if (!l.directional_enabled || l.straight_pct <= 0.01) return [];
  const half = 22.5 * Math.max(0, Math.min(1, l.straight_pct));
  return [0, 2, 4, 6]
    .filter((idx) => l.dir_bits[idx] !== null)
    .map((idx) => ({
      idx,
      path: sectorArcPath(idx * 45, half, R),
      bits: l.dir_bits[idx],
    }));
});

const compassLines = computed(() =>
  Array.from({ length: 8 }, (_, i) => {
    const rad = ((i * 45 + 22.5) * Math.PI) / 180;
    return {
      x2: CX + R * Math.sin(rad),
      y2: CY - R * Math.cos(rad),
    };
  })
);

const dirBadges = computed(() =>
  DIRS.map((d) => {
    const rad = (d.deg * Math.PI) / 180;
    const dist = R + 15;
    const b = activeLayer.value.dir_bits[d.idx];
    return {
      ...d,
      x: CX + dist * Math.sin(rad),
      y: CY - dist * Math.cos(rad) + 3.5,
      text: activeLayer.value.directional_enabled && b !== null ? `${b}b` : "·",
      active: activeLayer.value.directional_enabled && b !== null,
    };
  })
);

const bzRimTicks = computeTickArcMarks(24, {
  cx: CX,
  cy: CY,
  innerR: R - 4,
  outerR: R,
  startDeg: -90,
  sweepDeg: 345,
});

const bzTrail = ref<Point2D[]>([]);

watch(
  () => [props.output.out_norm_x, props.output.out_norm_y] as const,
  ([ox, oy]) => {
    const r = Math.hypot(ox, oy);
    bzTrail.value = r < 0.015 ? [] : appendTrailPoint(bzTrail.value, ox, oy, 14, 0.008);
  }
);

const combatActiveNow = computed(() => (props.output.combat_zone_blend ?? 0) > 0.05);
const liveBitDepthLabel = computed(() => {
  if (!localBz.value.enabled) return props.lowLatencyEnabled ? "Virtual 16b (Bypass)" : "Profile Cap";
  const b = props.output.active_bit_depth ?? 16;
  const tag = b >= 15.9 ? "FULL (16b)" : `${b.toFixed(1)}-bit`;
  if (!props.lowLatencyEnabled) return `${tag} · Native 8b`;
  return b >= 8.95 ? `${tag} · Sub-LSB` : `${tag} · Snap Lock`;
});
</script>

<template>
  <div class="bz-root">
    <!-- PRESETS & MASTER HEADER -->
    <div class="bz-header">
      <div class="bz-title-row">
        <div>
          <div class="card-title" style="gap: 8px">
            <span>{{ sideLabel }} Bit Zones (Radial + 8-Direction)</span>
            <span class="pill mono" :class="localBz.enabled ? 'ok' : ''">
              {{ localBz.enabled ? "ACTIVE" : "OFF" }}
            </span>
          </div>
          <div class="bz-sub">
            Kuantisasi zona presisi per-profil terintegrasi penuh dengan Virtual 16-Bit, Feather Blend, dan ADS/Shooting Bumper.
          </div>
        </div>
        <div class="bz-head-actions">
          <button
            type="button"
            class="btn"
            :class="{ 'btn-primary': localBz.enabled }"
            @click="(() => { const nextEn = !localBz.enabled; commitBz({ ...localBz, enabled: nextEn }, true); emit('notify', nextEn ? 'Bit Zones Enabled' : 'Bit Zones Disabled'); })()"
          >
            {{ localBz.enabled ? "Enabled" : "Disabled" }}
          </button>
          <button type="button" class="btn" @click="emit('copy-to-other')">
            Copy {{ side === "right" ? "R → L" : "L → R" }}
          </button>
          <button type="button" class="btn" @click="emit('reset')">Reset</button>
        </div>
      </div>

      <div class="preset-bar" style="padding-top: 8px; margin-top: 8px; border-top: 1px solid var(--line)">
        <span class="field-label" style="font-weight: 600">Bit Zone Presets</span>
        <div class="preset-chips" v-if="side === 'right'">
          <button type="button" class="btn" :class="{ 'btn-primary': !localBz.enabled, 'just-applied': activeFlash === 'preset:off' }" @click="applyPreset('off')">
            Off (16-Bit Pure)
          </button>
          <button type="button" class="btn" :class="{ 'just-applied': activeFlash === 'preset:treshold_13' }" @click="applyPreset('treshold_13')">
            Treshold 13 (1x–10x + Hip)
          </button>
          <button type="button" class="btn" :class="{ 'just-applied': activeFlash === 'preset:vortex_combat' }" @click="applyPreset('vortex_combat')">
            Vortex 14/12/10 + ADS/Shoot
          </button>
          <button type="button" class="btn" :class="{ 'just-applied': activeFlash === 'preset:beam_lock' }" @click="applyPreset('beam_lock')">
            Mid/Long Beam Lock (14/10/8)
          </button>
          <button type="button" class="btn" :class="{ 'just-applied': activeFlash === 'preset:laser_full_10' }" @click="applyPreset('laser_full_10')">
            Laser Aim (FULL → 10)
          </button>
        </div>
        <div class="preset-chips" v-else>
          <button type="button" class="btn" :class="{ 'btn-primary': !localBz.enabled, 'just-applied': activeFlash === 'preset:off' }" @click="applyPreset('off')">
            Off (Smooth Analog)
          </button>
          <button type="button" class="btn" :class="{ 'just-applied': activeFlash === 'preset:strafe_2bit' }" @click="applyPreset('strafe_2bit')">
            2-Bit Instant Strafe (70%)
          </button>
          <button type="button" class="btn" :class="{ 'just-applied': activeFlash === 'preset:strafe_4bit' }" @click="applyPreset('strafe_4bit')">
            4-Bit Tactical Strafe (65%)
          </button>
        </div>
      </div>
    </div>

    <!-- BUMPER & TRIGGER ADS/SHOOT COMBAT LAYER -->
    <div class="bz-combat-card">
      <div class="bz-combat-top">
        <div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap">
          <span class="field-label" style="font-weight: 600">ADS &amp; Shooting Override (Bumper + Trigger)</span>
          <span class="pill mono" :class="combatActiveNow ? 'ok' : ''">
            {{ combatActiveNow ? `COMBAT ACTIVE (${Math.round((output.combat_zone_blend ?? 0) * 100)}%)` : "BASE LAYER" }}
          </span>
        </div>
        <div style="display: flex; align-items: center; gap: 8px">
          <button
            type="button"
            class="btn btn-sm"
            :class="{ 'btn-primary': localBz.combat_enabled }"
            @click="commitBz({ ...localBz, combat_enabled: !localBz.combat_enabled }, true)"
          >
            {{ localBz.combat_enabled ? "Combat Layer ON" : "Combat Layer OFF" }}
          </button>
        </div>
      </div>

      <div class="bz-combat-grid" :class="{ mutedbox: !localBz.combat_enabled }">
        <div class="bz-source-col">
          <div class="bz-mini-label">Quick Shooter Layout</div>
          <div class="preset-chips">
            <button
              type="button"
              class="btn btn-sm"
              :class="{
                'btn-primary': localBz.combat_sources.ads_l1 && !localBz.combat_sources.ads_l2 && localBz.combat_sources.fire_r1 && !localBz.combat_sources.fire_r2,
                'just-applied': activeFlash === 'layout:l1_r1',
              }"
              @click="setLayoutChip('l1_r1')"
            >
              L1 Scope + R1 Shoot
            </button>
            <button
              type="button"
              class="btn btn-sm"
              :class="{
                'btn-primary': !localBz.combat_sources.ads_l1 && localBz.combat_sources.ads_l2 && localBz.combat_sources.fire_r1 && !localBz.combat_sources.fire_r2,
                'just-applied': activeFlash === 'layout:l2_r1',
              }"
              @click="setLayoutChip('l2_r1')"
            >
              L2 Scope + R1 Shoot
            </button>
            <button
              type="button"
              class="btn btn-sm"
              :class="{
                'btn-primary': !localBz.combat_sources.ads_l1 && localBz.combat_sources.ads_l2 && !localBz.combat_sources.fire_r1 && localBz.combat_sources.fire_r2,
                'just-applied': activeFlash === 'layout:l2_r2',
              }"
              @click="setLayoutChip('l2_r2')"
            >
              L2 Scope + R2 Shoot
            </button>
            <button
              type="button"
              class="btn btn-sm"
              :class="{
                'btn-primary': localBz.combat_sources.ads_l1 && localBz.combat_sources.ads_l2 && localBz.combat_sources.fire_r1 && localBz.combat_sources.fire_r2,
                'just-applied': activeFlash === 'layout:all',
              }"
              @click="setLayoutChip('all')"
            >
              All L1/L2 &amp; R1/R2
            </button>
          </div>

          <div class="bz-mask-row">
            <label class="checkbox-row">
              <input
                type="checkbox"
                :checked="localBz.combat_sources.ads_l1"
                @change="commitBz({ ...localBz, combat_sources: { ...localBz.combat_sources, ads_l1: ($event.target as HTMLInputElement).checked } }, true)"
              />
              <span>L1 Bumper (Scope)</span>
            </label>
            <label class="checkbox-row">
              <input
                type="checkbox"
                :checked="localBz.combat_sources.fire_r1"
                @change="commitBz({ ...localBz, combat_sources: { ...localBz.combat_sources, fire_r1: ($event.target as HTMLInputElement).checked } }, true)"
              />
              <span>R1 Bumper (Shoot)</span>
            </label>
            <label class="checkbox-row">
              <input
                type="checkbox"
                :checked="localBz.combat_sources.ads_l2"
                @change="commitBz({ ...localBz, combat_sources: { ...localBz.combat_sources, ads_l2: ($event.target as HTMLInputElement).checked } }, true)"
              />
              <span>L2 Trigger (Scope)</span>
            </label>
            <label class="checkbox-row">
              <input
                type="checkbox"
                :checked="localBz.combat_sources.fire_r2"
                @change="commitBz({ ...localBz, combat_sources: { ...localBz.combat_sources, fire_r2: ($event.target as HTMLInputElement).checked } }, true)"
              />
              <span>R2 Trigger (Shoot)</span>
            </label>
          </div>
        </div>

        <div class="bz-mode-col">
          <div class="bz-mini-label">When Active &amp; Transition</div>
          <div class="seg-group" style="grid-template-columns: repeat(4, minmax(0, 1fr))">
            <button
              v-for="opt in ([
                { k: 'ads_or_firing', label: 'ADS or Shoot' },
                { k: 'while_ads', label: 'ADS Only' },
                { k: 'while_firing', label: 'Shoot Only' },
                { k: 'ads_and_firing', label: 'ADS + Shoot' },
              ] as const)"
              :key="opt.k"
              type="button"
              class="seg-btn"
              :class="{ active: localBz.combat_activation === opt.k }"
              @click="commitBz({ ...localBz, combat_activation: opt.k as BitZoneActivationMode }, true)"
            >
              {{ opt.label }}
            </button>
          </div>
          <div class="field" style="margin-top: 8px">
            <div class="field-row">
              <span class="field-label">Combat Layer Blend</span>
              <ValStepper
                :model-value="Math.round(localBz.combat_blend_ms)"
                :min="0"
                :max="60"
                :step="1"
                :display="`${Math.round(localBz.combat_blend_ms)} ms`"
                @update:model-value="(v) => commitBz({ ...localBz, combat_blend_ms: v }, false)"
                @commit="commitBz(localBz, true)"
              />
            </div>
            <input
              type="range"
              aria-label="Combat Layer Blend ms"
              min="0"
              max="60"
              step="1"
              :value="Math.round(localBz.combat_blend_ms)"
              @input="commitBz({ ...localBz, combat_blend_ms: Number(($event.target as HTMLInputElement).value) }, false)"
              @change="commitBz(localBz, true)"
            />
          </div>
        </div>
      </div>
    </div>

    <!-- LAYER SELECTOR (HIPFIRE BASE vs ADS/SHOOT COMBAT) -->
    <div class="bz-layer-switch">
      <div class="seg-group" style="max-width: 440px">
        <button
          type="button"
          class="seg-btn"
          :class="{ active: editingLayer === 'base' }"
          @click="editingLayer = 'base'"
        >
          Hipfire / Base Zones
        </button>
        <button
          type="button"
          class="seg-btn"
          :class="{ active: editingLayer === 'combat' }"
          @click="editingLayer = 'combat'"
        >
          ADS / Shooting Zones {{ localBz.combat_enabled ? "" : "(Off)" }}
        </button>
      </div>
      <span class="pill mono" :class="localBz.enabled ? 'info' : ''">
        {{ liveBitDepthLabel }}
      </span>
    </div>

    <!-- MAIN WORKSPACE GRID: CONTROLS + LIVE POLAR/RADIAL SVG -->
    <div class="bz-main-grid">
      <!-- LEFT: RADIAL & DIRECTIONAL CONTROLS -->
      <div class="bz-controls-col">
        <!-- RADIAL ZONES -->
        <div class="bz-panel">
          <div class="bz-panel-head">
            <span class="field-label" style="font-weight: 600">Radial Bit Zones (Cincin Radius)</span>
            <button
              type="button"
              class="btn btn-sm"
              :class="{ 'btn-primary': activeLayer.radial_enabled }"
              @click="mutateActiveLayer((l) => { l.radial_enabled = !l.radial_enabled; })"
            >
              {{ activeLayer.radial_enabled ? "ON" : "OFF" }}
            </button>
          </div>

          <div class="seg-group" style="grid-template-columns: repeat(4, minmax(0, 1fr))">
            <button
              v-for="cnt in [1, 2, 3, 4]"
              :key="cnt"
              type="button"
              class="seg-btn"
              :class="{ active: activeLayer.radial_enabled && activeLayer.radial_count === cnt }"
              @click="setRadialCount(cnt)"
            >
              {{ cnt }} Zone{{ cnt > 1 ? "s" : "" }}
            </button>
          </div>

          <div class="field">
            <div class="field-row">
              <span class="field-label" title="Smooth transition band at zone boundaries to prevent crosshair step jumps">
                Zone Feather Blend
              </span>
              <ValStepper
                :model-value="Math.round(activeLayer.blend_width * 100)"
                :min="0"
                :max="10"
                :step="1"
                :display="`${Math.round(activeLayer.blend_width * 100)}%`"
                @update:model-value="(v) => mutateActiveLayer((l) => { l.blend_width = v / 100; }, false)"
                @commit="commitBz(localBz, true)"
              />
            </div>
            <input
              type="range"
              aria-label="Zone Feather Blend"
              min="0"
              max="10"
              step="1"
              :value="Math.round(activeLayer.blend_width * 100)"
              @input="mutateActiveLayer((l) => { l.blend_width = Number(($event.target as HTMLInputElement).value) / 100; }, false)"
              @change="commitBz(localBz, true)"
            />
          </div>

          <div class="bz-ring-list" v-if="activeLayer.radial_enabled">
            <div v-for="i in activeLayer.radial_count" :key="i" class="bz-ring-row">
              <span class="bz-ring-name mono">{{ RING_NAMES[i - 1] }}</span>
              <ValStepper
                :model-value="bitStepperNum(activeLayer.radial_zones[i - 1].bits)"
                :min="2"
                :max="15"
                :step="1"
                :display="formatRingBits(activeLayer.radial_zones[i - 1].bits)"
                @update:model-value="(v) => setRingBits(i - 1, v, false)"
                @commit="commitBz(localBz, true)"
              />
              <ValStepper
                v-if="i < activeLayer.radial_count"
                :model-value="Math.round(activeLayer.radial_zones[i - 1].end_pct * 100)"
                :min="10"
                :max="95"
                :step="1"
                :display="`→ ${Math.round(activeLayer.radial_zones[i - 1].end_pct * 100)}%`"
                @update:model-value="(v) => setRingEndPct(i - 1, v / 100, false)"
                @commit="commitBz(localBz, true)"
              />
              <span v-else class="bz-ring-end mono">→ 100% Rim</span>
            </div>
          </div>
        </div>

        <!-- DIRECTIONAL 8-WAY ZONES -->
        <div class="bz-panel">
          <div class="bz-panel-head">
            <span class="field-label" style="font-weight: 600">8-Direction Bit Zones (Polar Sektor)</span>
            <button
              type="button"
              class="btn btn-sm"
              :class="{ 'btn-primary': activeLayer.directional_enabled }"
              @click="mutateActiveLayer((l) => { l.directional_enabled = !l.directional_enabled; })"
            >
              {{ activeLayer.directional_enabled ? "ON" : "OFF" }}
            </button>
          </div>

          <div class="seg-group">
            <button
              type="button"
              class="seg-btn"
              :class="{ active: activeLayer.directional_mode === 'one_by_one' }"
              @click="mutateActiveLayer((l) => { l.directional_mode = 'one_by_one'; })"
            >
              One by One
            </button>
            <button
              type="button"
              class="seg-btn"
              :class="{ active: activeLayer.directional_mode === 'in_pairs' }"
              @click="mutateActiveLayer((l) => { l.directional_mode = 'in_pairs'; })"
            >
              In Pairs (Mirror)
            </button>
          </div>

          <div class="field">
            <div class="field-row">
              <span class="field-label">Straight Corridor Width</span>
              <ValStepper
                :model-value="Math.round(activeLayer.straight_pct * 100)"
                :min="0"
                :max="100"
                :step="1"
                :display="`${Math.round(activeLayer.straight_pct * 100)}% (±${(22.5 * activeLayer.straight_pct).toFixed(1)}°)`"
                @update:model-value="(v) => mutateActiveLayer((l) => { l.straight_pct = v / 100; }, false)"
                @commit="commitBz(localBz, true)"
              />
            </div>
            <input
              type="range"
              aria-label="Straight Corridor Width"
              min="0"
              max="100"
              step="1"
              :value="Math.round(activeLayer.straight_pct * 100)"
              @input="mutateActiveLayer((l) => { l.straight_pct = Number(($event.target as HTMLInputElement).value) / 100; }, false)"
              @change="commitBz(localBz, true)"
            />
          </div>

          <div class="bz-dir-grid">
            <div v-for="d in DIRS" :key="d.idx" class="bz-dir-cell">
              <span class="bz-dir-name">{{ d.short }}</span>
              <ValStepper
                :model-value="dirStepperNum(activeLayer.dir_bits[d.idx])"
                :min="1"
                :max="14"
                :step="1"
                :display="formatDirBits(activeLayer.dir_bits[d.idx])"
                @update:model-value="(v) => setDirBit(d.idx, v, false)"
                @commit="commitBz(localBz, true)"
              />
            </div>
          </div>
        </div>
      </div>

      <!-- RIGHT: INTERACTIVE POLAR/RADIAL VISUALIZER -->
      <div class="bz-scope-panel">
        <div class="bz-panel-head">
          <div>
            <div class="field-label" style="font-weight: 600">
              {{ editingLayer === "combat" ? "ADS / Shoot Layer Map" : "Base / Hipfire Layer Map" }}
            </div>
            <div class="bz-sub">{{ t("bitzones.mapSub", { pct: String(Math.round(activeLayer.straight_pct * 100)) }) }}</div>
          </div>
        </div>

        <svg viewBox="0 0 260 260" class="bz-svg" aria-label="Bit Zones Polar Diagram">
          <circle :cx="CX" :cy="CY" :r="R" fill="var(--scope-dish)" stroke="var(--scope-ring)" stroke-width="1.2" />

          <!-- Graduated 15-Degree Perimeter Tick Ring -->
          <line
            v-for="tk in bzRimTicks"
            :key="'bztk' + tk.index"
            :x1="tk.x1"
            :y1="tk.y1"
            :x2="tk.x2"
            :y2="tk.y2"
            :stroke="tk.index % 6 === 0 ? 'var(--scope-dash)' : 'var(--scope-grid)'"
            :stroke-width="tk.index % 3 === 0 ? 1.1 : 0.7"
          />

          <!-- Layered Bit Depth Concentric Fill Rings (Outer -> Inner so nested rings stay distinct) -->
          <template v-for="(ring, ri) in [...visibleRings].reverse()" :key="'rf' + ri">
            <circle
              :cx="CX"
              :cy="CY"
              :r="ring.rPx"
              :fill="ring.bits === null ? 'var(--ice)' : 'var(--coral)'"
              :fill-opacity="ring.bits === null ? 0.045 : Math.min(0.16, 0.04 + (visibleRings.length - ri) * 0.025)"
            />
          </template>

          <!-- 8 Directional Straight Corridors -->
          <path
            v-for="c in straightCorridorPaths"
            :key="'sc' + c.idx"
            :d="c.path"
            fill="var(--ice-soft)"
            stroke="var(--ice-border)"
            stroke-width="0.9"
          />

          <!-- 8 Compass Sector Boundaries -->
          <line
            v-for="(ln, idx) in compassLines"
            :key="'cl' + idx"
            :x1="CX"
            :y1="CY"
            :x2="ln.x2"
            :y2="ln.y2"
            stroke="var(--scope-grid)"
            stroke-dasharray="3 3"
          />
          <line :x1="CX - R" :y1="CY" :x2="CX + R" :y2="CY" stroke="var(--scope-dash)" />
          <line :x1="CX" :y1="CY - R" :x2="CX" :y2="CY + R" stroke="var(--scope-dash)" />

          <!-- Radial Bit Zone Rings -->
          <template v-for="(ring, i) in visibleRings" :key="'rg' + i">
            <circle
              v-if="i < visibleRings.length - 1 && activeLayer.blend_width > 0.005"
              :cx="CX"
              :cy="CY"
              :r="ring.rPx"
              fill="none"
              stroke="var(--coral-soft)"
              :stroke-width="activeLayer.blend_width * R * 2"
            />
            <circle
              :cx="CX"
              :cy="CY"
              :r="ring.rPx"
              fill="none"
              :stroke="i === visibleRings.length - 1 ? 'var(--scope-ring)' : 'var(--coral-border)'"
              stroke-width="1.3"
            />
            <text
              :x="CX + 4"
              :y="CY - ring.rPx + 12"
              class="bz-svg-tag"
              fill="var(--coral)"
            >
              {{ RING_NAMES[i] }} {{ ring.label }}
            </text>
          </template>

          <!-- 8 Compass Badges -->
          <text
            v-for="b in dirBadges"
            :key="'db' + b.idx"
            :x="b.x"
            :y="b.y"
            text-anchor="middle"
            class="bz-svg-dir"
            :fill="b.active ? 'var(--ice)' : 'var(--muted)'"
          >
            {{ b.text }}
          </text>

          <!-- 14-point Fading Motion Trail -->
          <circle
            v-for="(tp, ti) in bzTrail"
            :key="'bzt' + ti"
            :cx="CX + tp.x * R"
            :cy="CY + tp.y * R"
            :r="(1.2 + (ti / Math.max(1, bzTrail.length)) * 1.9).toFixed(1)"
            fill="var(--ice)"
            :opacity="(((ti + 1) / Math.max(1, bzTrail.length)) * 0.5).toFixed(2)"
          />

          <!-- Live Normalized Raw Vector vs Quantized Output Vector -->
          <line
            :x1="CX + output.raw_norm_x * R"
            :y1="CY + output.raw_norm_y * R"
            :x2="CX + output.out_norm_x * R"
            :y2="CY + output.out_norm_y * R"
            stroke="var(--warn)"
            stroke-dasharray="2 2"
            stroke-opacity="0.6"
          />
          <circle
            :cx="CX + output.raw_norm_x * R"
            :cy="CY + output.raw_norm_y * R"
            r="3.2"
            fill="var(--ice)"
            opacity="0.7"
          />
          <line
            :x1="CX"
            :y1="CY"
            :x2="CX + output.out_norm_x * R"
            :y2="CY + output.out_norm_y * R"
            stroke="var(--coral)"
            stroke-width="1.8"
          />
          <circle
            :cx="CX + output.out_norm_x * R"
            :cy="CY + output.out_norm_y * R"
            r="8.5"
            fill="var(--coral)"
            fill-opacity="0.16"
          />
          <circle
            :cx="CX + output.out_norm_x * R"
            :cy="CY + output.out_norm_y * R"
            r="5"
            fill="var(--coral)"
            stroke="var(--scope-ink)"
            stroke-width="1.3"
          />
        </svg>

        <div class="telemetry-strip" style="margin-top: 8px">
          <div class="tel-cell">
            <span class="tel-k">Effective Bits</span>
            <span class="tel-v mono">{{ (output.active_bit_depth ?? 16) >= 15.9 ? "FULL 16b" : `${(output.active_bit_depth ?? 16).toFixed(1)}b` }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">DS4 Bytes (X,Y)</span>
            <span class="tel-v mono">{{ output.out_u8_x }}, {{ output.out_u8_y }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">Combat Blend</span>
            <span class="tel-v mono" :style="{ color: combatActiveNow ? 'var(--ok)' : 'var(--muted)' }">
              {{ Math.round((output.combat_zone_blend ?? 0) * 100) }}%
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.bz-root {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.bz-header,
.bz-combat-card,
.bz-panel,
.bz-scope-panel {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 12px;
}

.bz-title-row,
.bz-combat-top,
.bz-panel-head,
.bz-layer-switch {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.bz-head-actions {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.bz-sub {
  font-size: 11.5px;
  color: var(--muted);
  margin-top: 2px;
}

.bz-combat-grid {
  display: grid;
  grid-template-columns: 1.25fr 1fr;
  gap: 12px;
  margin-top: 10px;
}

.bz-combat-grid.mutedbox {
  opacity: 0.55;
}

.bz-mini-label {
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
  margin-bottom: 6px;
}

.bz-mask-row {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px 10px;
  margin-top: 8px;
}

.bz-main-grid {
  display: grid;
  grid-template-columns: 1.35fr 1fr;
  gap: 12px;
  align-items: start;
}

.bz-controls-col {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.bz-panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.bz-ring-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--line);
}

.bz-ring-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
}

.bz-ring-name {
  min-width: 58px;
  font-size: 11.5px;
  color: var(--text);
}

.bz-ring-end {
  font-size: 11px;
  color: var(--muted);
  min-width: 82px;
  text-align: right;
}

.bz-dir-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px 10px;
  padding-top: 6px;
  border-top: 1px solid var(--line);
}

.bz-dir-cell {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 4px 6px;
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
}

.bz-dir-name {
  font-size: 11px;
  color: var(--muted);
}

.bz-svg {
  width: 100%;
  max-width: 280px;
  height: auto;
  display: block;
  margin: 8px auto 0;
}

.bz-svg-tag {
  font-size: 8.5px;
  font-family: var(--mono);
  font-weight: 600;
}

.bz-svg-dir {
  font-size: 9px;
  font-family: var(--mono);
  font-weight: 600;
}

.btn-sm {
  padding: 4px 8px;
  font-size: 11px;
}

@media (max-width: 1180px) {
  .bz-combat-grid,
  .bz-main-grid {
    grid-template-columns: 1fr;
  }
}
</style>
