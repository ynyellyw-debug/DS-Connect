<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { DeadzoneConfig, ShapingMode, StickOutput } from "../types";

const props = defineProps<{
  title: string;
  deadzone: DeadzoneConfig;
  shaping: ShapingMode;
  output: StickOutput;
  rawU8X: number;
  rawU8Y: number;
  interactive: boolean;
}>();

const emit = defineEmits<{
  (e: "simulate", rawX: number, rawY: number): void;
  (e: "resetSim"): void;
}>();

const padRef = ref<SVGSVGElement | null>(null);
const dragging = ref(false);

// 72 angular buckets (every 5 degrees) to measure live rim circularity error
const BUCKETS = 72;
const rimMax = ref<number[]>(Array(BUCKETS).fill(0));

watch(
  () => [props.output.out_norm_x, props.output.out_norm_y] as const,
  ([ox, oy]) => {
    const r = Math.hypot(ox, oy);
    if (r >= 0.78) {
      let deg = (Math.atan2(oy, ox) * 180) / Math.PI;
      if (deg < 0) deg += 360;
      const idx = Math.floor(deg / 5) % BUCKETS;
      if (r > rimMax.value[idx]) {
        rimMax.value[idx] = r;
      }
    }
  }
);

const circularityStats = computed(() => {
  const samples = rimMax.value.filter((v) => v > 0);
  if (samples.length === 0) return { coverage: 0, avgErrorPct: null as number | null };
  const errSum = samples.reduce((acc, r) => acc + Math.abs(r - 1.0) * 100, 0);
  return {
    coverage: Math.round((samples.length / BUCKETS) * 100),
    avgErrorPct: errSum / samples.length,
  };
});

function resetTrace() {
  rimMax.value = Array(BUCKETS).fill(0);
}

const S = 260;
const C = S / 2;
const R = 100;

const tracePoints = computed(() => {
  const pts: string[] = [];
  for (let i = 0; i < BUCKETS; i++) {
    const r = rimMax.value[i];
    if (r > 0) {
      const ang = ((i * 5 + 2.5) * Math.PI) / 180;
      pts.push(`${(C + r * Math.cos(ang) * R).toFixed(1)},${(C + r * Math.sin(ang) * R).toFixed(1)}`);
    }
  }
  return pts;
});

function updateFromPointer(evt: PointerEvent) {
  if (!props.interactive || !padRef.value) return;
  const rect = padRef.value.getBoundingClientRect();
  const scale = S / rect.width;
  const px = (evt.clientX - rect.left) * scale;
  const py = (evt.clientY - rect.top) * scale;
  const nx = Math.max(-1, Math.min(1, (px - C) / R));
  const ny = Math.max(-1, Math.min(1, (py - C) / R));
  const rx = Math.round(nx < 0 ? 128 + nx * 128 : 128 + nx * 127);
  const ry = Math.round(ny < 0 ? 128 + ny * 128 : 128 + ny * 127);
  emit("simulate", rx, ry);
}

function onDown(evt: PointerEvent) {
  if (!props.interactive) return;
  dragging.value = true;
  (evt.target as Element).setPointerCapture(evt.pointerId);
  updateFromPointer(evt);
}

function onMove(evt: PointerEvent) {
  if (!dragging.value) return;
  updateFromPointer(evt);
}

function onUp() {
  if (!dragging.value) return;
  dragging.value = false;
  emit("resetSim");
}
</script>

<template>
  <div class="vis-stage">
    <div class="vis-top">
      <span class="vis-title">{{ title }}</span>
      <div class="vis-actions">
        <span class="mono err-badge">
          Circ {{ circularityStats.avgErrorPct !== null ? `${circularityStats.avgErrorPct.toFixed(1)}%` : "--" }}
          ({{ circularityStats.coverage }}%)
        </span>
        <button class="btn" style="padding: 2px 8px; font-size: 10.5px" @click="resetTrace">
          Reset
        </button>
      </div>
    </div>

    <!-- Combined Stick Dish -->
    <svg
      ref="padRef"
      :viewBox="`0 0 ${S} ${S}`"
      class="dish-svg"
      :style="{ cursor: interactive ? 'crosshair' : 'default' }"
      @pointerdown="onDown"
      @pointermove="onMove"
      @pointerup="onUp"
      @pointercancel="onUp"
    >
      <!-- Clean architectural instrument dish (zero neon glow) -->
      <circle :cx="C" :cy="C" :r="R + 18" fill="var(--scope-bg)" stroke="var(--scope-grid)" stroke-width="1" />

      <!-- Trajectory shape: Circle vs Raw square -->
      <rect
        v-if="shaping === 'raw_square'"
        :x="C - R"
        :y="C - R"
        :width="R * 2"
        :height="R * 2"
        rx="4"
        fill="var(--scope-dish)"
        stroke="var(--scope-ring)"
        stroke-width="1.2"
      />
      <circle
        v-else
        :cx="C"
        :cy="C"
        :r="R"
        fill="var(--scope-dish)"
        stroke="var(--scope-ring)"
        stroke-width="1.2"
      />
      <circle :cx="C" :cy="C" :r="R * 0.5" fill="none" stroke="var(--scope-grid)" stroke-dasharray="2 3" />

      <!-- Outer deadzone saturation boundary -->
      <circle
        :cx="C"
        :cy="C"
        :r="R * deadzone.outer"
        fill="none"
        stroke="var(--warn)"
        stroke-opacity="0.48"
        stroke-dasharray="3 3"
      />

      <!-- Inner deadzone zone -->
      <circle
        v-if="deadzone.mode === 'radial'"
        :cx="C"
        :cy="C"
        :r="R * deadzone.inner"
        fill="var(--coral-soft)"
        stroke="var(--coral-border)"
      />
      <rect
        v-else
        :x="C - R * deadzone.inner"
        :y="C - R * deadzone.inner"
        :width="R * 2 * deadzone.inner"
        :height="R * 2 * deadzone.inner"
        fill="var(--coral-soft)"
        stroke="var(--coral-border)"
      />

      <!-- Crosshairs -->
      <line :x1="C - R" :y1="C" :x2="C + R" :y2="C" stroke="var(--scope-grid)" />
      <line :x1="C" :y1="C - R" :x2="C" :y2="C + R" stroke="var(--scope-grid)" />

      <!-- Circularity rim trace dots -->
      <circle
        v-for="(pt, i) in tracePoints"
        :key="'tr' + i"
        :cx="pt.split(',')[0]"
        :cy="pt.split(',')[1]"
        r="1.9"
        fill="var(--ice)"
        opacity="0.85"
      />

      <!-- Raw Input Marker -->
      <circle
        :cx="C + output.raw_norm_x * R"
        :cy="C + output.raw_norm_y * R"
        r="4"
        fill="var(--muted)"
        opacity="0.65"
      />

      <!-- Processed DS4 Output Marker -->
      <line
        :x1="C"
        :y1="C"
        :x2="C + output.out_norm_x * R"
        :y2="C + output.out_norm_y * R"
        stroke="var(--scope-ink)"
        stroke-opacity="0.55"
        stroke-width="1.2"
      />
      <circle
        :cx="C + output.out_norm_x * R"
        :cy="C + output.out_norm_y * R"
        r="5.5"
        fill="var(--scope-ink)"
        stroke="var(--coral)"
        stroke-width="1.8"
      />
    </svg>

    <div class="vis-footer mono">
      <span>
        X {{ (output.out_norm_x * 100).toFixed(1) }}% · Y {{ (output.out_norm_y * 100).toFixed(1) }}%
      </span>
      <span class="vis-u8">
        ({{ rawU8X }},{{ rawU8Y }}) → ({{ output.out_u8_x }},{{ output.out_u8_y }})
      </span>
    </div>
  </div>
</template>

<style scoped>
.vis-stage {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-width: 0;
}

.vis-top {
  width: 100%;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 6px;
}

.vis-title {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--text);
  white-space: nowrap;
}

.vis-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.err-badge {
  font-size: 10.5px;
  color: var(--ice);
  white-space: nowrap;
}

.dish-svg {
  width: 100%;
  max-width: 244px;
  height: auto;
  touch-action: none;
  user-select: none;
}

.vis-footer {
  width: 100%;
  border-top: 1px solid var(--line);
  padding-top: 7px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 6px;
  font-size: 10.5px;
  color: var(--text);
  white-space: nowrap;
}

.vis-u8 {
  color: var(--muted);
}
</style>
