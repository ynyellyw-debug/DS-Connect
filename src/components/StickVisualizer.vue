<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { t } from "../i18n";
import {
  appendTrailPoint,
  buildDeadzoneWedgePath,
  buildPolarDotMatrix,
  computeTickArcMarks,
  type Point2D,
} from "../utils/diagramGeometry";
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
const motionTrail = ref<Point2D[]>([]);

watch(
  () => [props.output.out_norm_x, props.output.out_norm_y] as const,
  ([ox, oy]) => {
    const r = Math.hypot(ox, oy);
    motionTrail.value = r < 0.015 ? [] : appendTrailPoint(motionTrail.value, ox, oy, 14, 0.006);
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
  motionTrail.value = [];
}

const S = 260;
const C = S / 2;
const R = 100;

const perimeterTicks = computeTickArcMarks(72, {
  cx: C,
  cy: C,
  innerR: R + 6,
  outerR: R + 12,
  startDeg: -90,
  sweepDeg: 355,
});

const compassLabels = [
  { text: "0°", x: C, y: C - R - 14 },
  { text: "90°", x: C + R + 16, y: C + 3 },
  { text: "180°", x: C, y: C + R + 21 },
  { text: "270°", x: C - R - 17, y: C + 3 },
];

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

const MATRIX_RINGS = [
  { radius: 0.22, count: 8 },
  { radius: 0.42, count: 14 },
  { radius: 0.62, count: 20 },
  { radius: 0.82, count: 26 },
] as const;

const matrixDots = computed(() =>
  buildPolarDotMatrix(
    MATRIX_RINGS,
    C,
    C,
    R,
    props.output.out_norm_x,
    props.output.out_norm_y,
  ),
);

const activeWedgePath = computed(() => {
  const mag = Math.hypot(props.output.out_norm_x, props.output.out_norm_y);
  if (mag <= 0.04) return "";
  const compassDeg = (Math.atan2(props.output.out_norm_x, -props.output.out_norm_y) * 180) / Math.PI;
  const rIn = R * Math.min(0.92, Math.max(0, props.deadzone.inner));
  const rOut = R * Math.min(1, mag);
  if (rOut <= rIn + 2) return "";
  return buildDeadzoneWedgePath(C, C, rIn, rOut, compassDeg, 16);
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
          {{ t("stickVis.circError") }} {{ circularityStats.avgErrorPct !== null ? `${circularityStats.avgErrorPct.toFixed(1)}%` : "--" }}
          ({{ circularityStats.coverage }}%)
        </span>
        <button class="btn btn-sm" @click="resetTrace">
          {{ t("stickVis.reset") }}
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
      <!-- Graduated 360-degree architectural outer compass rim -->
      <circle :cx="C" :cy="C" :r="R + 18" fill="var(--scope-bg)" stroke="var(--scope-grid)" stroke-width="1" />
      <line
        v-for="tk in perimeterTicks"
        :key="'ptk' + tk.index"
        :x1="tk.x1"
        :y1="tk.y1"
        :x2="tk.x2"
        :y2="tk.y2"
        :stroke="tk.index % 9 === 0 ? 'var(--scope-dash)' : 'var(--scope-grid)'"
        :stroke-width="tk.index % 18 === 0 ? 1.4 : tk.index % 3 === 0 ? 0.95 : 0.6"
        :stroke-opacity="tk.index % 3 === 0 ? 0.85 : 0.45"
      />
      <text
        v-for="lbl in compassLabels"
        :key="lbl.text"
        :x="lbl.x"
        :y="lbl.y"
        fill="var(--muted)"
        font-size="7.5"
        text-anchor="middle"
        class="mono"
      >
        {{ lbl.text }}
      </text>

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

      <!-- Stick Labs reactive polar dot-matrix & directional wedge -->
      <circle
        v-for="(md, mi) in matrixDots"
        :key="'md' + mi"
        :cx="md.x"
        :cy="md.y"
        :r="md.r"
        :fill="md.glow > 0.22 ? 'var(--coral)' : 'var(--scope-grid)'"
        :opacity="(0.22 + md.glow * 0.72).toFixed(2)"
      />
      <path
        v-if="activeWedgePath"
        :d="activeWedgePath"
        fill="var(--ice)"
        fill-opacity="0.11"
      />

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

      <!-- Anti-deadzone core halo ring -->
      <circle
        v-if="deadzone.anti_inner > 0.005"
        :cx="C"
        :cy="C"
        :r="R * deadzone.anti_inner"
        fill="none"
        stroke="var(--ice)"
        stroke-opacity="0.55"
        stroke-width="1"
        stroke-dasharray="2.5 2.5"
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

      <!-- Crosshairs + 45-deg diagonals -->
      <line :x1="C - R * 0.707" :y1="C - R * 0.707" :x2="C + R * 0.707" :y2="C + R * 0.707" stroke="var(--scope-grid)" stroke-opacity="0.4" stroke-dasharray="2 4" />
      <line :x1="C - R * 0.707" :y1="C + R * 0.707" :x2="C + R * 0.707" :y2="C - R * 0.707" stroke="var(--scope-grid)" stroke-opacity="0.4" stroke-dasharray="2 4" />
      <line :x1="C - R" :y1="C" :x2="C + R" :y2="C" stroke="var(--scope-grid)" />
      <line :x1="C" :y1="C - R" :x2="C" :y2="C + R" stroke="var(--scope-grid)" />

      <!-- Circularity rim trace dots -->
      <circle
        v-for="(pt, i) in tracePoints"
        :key="'tr' + i"
        :cx="pt.split(',')[0]"
        :cy="pt.split(',')[1]"
        r="2"
        fill="var(--ice)"
        opacity="0.88"
      />

      <!-- Capped 14-point fading stick motion trail -->
      <circle
        v-for="(tp, ti) in motionTrail"
        :key="'mt' + ti"
        :cx="C + tp.x * R"
        :cy="C + tp.y * R"
        :r="(1.3 + (ti / Math.max(1, motionTrail.length)) * 2.1).toFixed(1)"
        fill="var(--ice)"
        :opacity="(((ti + 1) / Math.max(1, motionTrail.length)) * 0.52).toFixed(2)"
      />

      <!-- Raw Input Marker + Raw-to-Output Chord -->
      <line
        :x1="C + output.raw_norm_x * R"
        :y1="C + output.raw_norm_y * R"
        :x2="C + output.out_norm_x * R"
        :y2="C + output.out_norm_y * R"
        stroke="var(--warn)"
        stroke-opacity="0.55"
        stroke-dasharray="2 2"
        stroke-width="1.1"
      />
      <circle
        :cx="C + output.raw_norm_x * R"
        :cy="C + output.raw_norm_y * R"
        r="3.8"
        fill="var(--muted)"
        opacity="0.72"
      />

      <!-- Processed DS4 Output Marker + Halo -->
      <line
        :x1="C"
        :y1="C"
        :x2="C + output.out_norm_x * R"
        :y2="C + output.out_norm_y * R"
        stroke="var(--scope-ink)"
        stroke-opacity="0.6"
        stroke-width="1.3"
      />
      <circle
        :cx="C + output.out_norm_x * R"
        :cy="C + output.out_norm_y * R"
        r="9.5"
        fill="var(--coral)"
        fill-opacity="0.16"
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
