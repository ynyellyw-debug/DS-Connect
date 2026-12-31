<script setup lang="ts">
import { computed, ref } from "vue";
import type { CurveMode, CurvePoint, DeadzoneConfig } from "../types";

const MAX_INTERIOR_POINTS = 8; // 2 fixed endpoints + up to 8 interior = 10-point curve

const props = defineProps<{
  samples: CurvePoint[];
  controlPoints: CurvePoint[];
  curveMode: CurveMode;
  deadzone: DeadzoneConfig;
  liveInputR: number;
  liveCurvedR: number;
}>();

const emit = defineEmits<{
  (e: "update:controlPoints", pts: CurvePoint[]): void;
}>();

const svgRef = ref<SVGSVGElement | null>(null);
const draggingIdx = ref<number | null>(null);
const activeIdx = ref<number>(0);

const SIZE = 260;
const PAD = 26;
const PLOT = SIZE - PAD * 2;

function toSvgX(normX: number): number {
  return PAD + normX * PLOT;
}

function toSvgY(normY: number): number {
  return PAD + (1 - normY) * PLOT;
}

const curvePath = computed(() => {
  if (props.samples.length === 0) return "";
  return props.samples
    .map((pt, i) => `${i === 0 ? "M" : "L"}${toSvgX(pt.x).toFixed(2)},${toSvgY(pt.y).toFixed(2)}`)
    .join(" ");
});

const isCustom = computed(() => props.curveMode.type === "custom");

const selectedIdx = computed(() => {
  if (props.controlPoints.length === 0) return -1;
  return Math.min(Math.max(activeIdx.value, 0), props.controlPoints.length - 1);
});

const selectedPoint = computed(() => {
  const i = selectedIdx.value;
  return i >= 0 ? props.controlPoints[i] : null;
});

function boundsForIndex(pts: CurvePoint[], idx: number): { minX: number; maxX: number } {
  const minX = idx <= 0 ? 0.02 : pts[idx - 1].x + 0.02;
  const maxX = idx >= pts.length - 1 ? 0.98 : pts[idx + 1].x - 0.02;
  return { minX, maxX };
}

function startDrag(idx: number, evt: PointerEvent) {
  if (!isCustom.value) return;
  activeIdx.value = idx;
  draggingIdx.value = idx;
  (evt.target as Element).setPointerCapture(evt.pointerId);
}

function onPointerMove(evt: PointerEvent) {
  if (draggingIdx.value === null || !svgRef.value) return;
  const rect = svgRef.value.getBoundingClientRect();
  const scaleX = SIZE / rect.width;
  const scaleY = SIZE / rect.height;
  const px = (evt.clientX - rect.left) * scaleX;
  const py = (evt.clientY - rect.top) * scaleY;

  const rawX = (px - PAD) / PLOT;
  const rawY = 1 - (py - PAD) / PLOT;

  const idx = draggingIdx.value;
  const next = props.controlPoints.map((p) => ({ ...p }));
  const { minX, maxX } = boundsForIndex(next, idx);

  next[idx] = {
    x: Math.round(Math.min(Math.max(rawX, minX), maxX) * 1000) / 1000,
    y: Math.round(Math.min(Math.max(rawY, 0), 1) * 1000) / 1000,
  };
  emit("update:controlPoints", next);
}

function stopDrag() {
  draggingIdx.value = null;
}

function addPoint() {
  if (!isCustom.value || props.controlPoints.length >= MAX_INTERIOR_POINTS) return;
  const pts = props.controlPoints.map((p) => ({ ...p }));
  const full = [{ x: 0, y: 0 }, ...pts, { x: 1, y: 1 }];
  let bestGap = 0;
  let insertAfter = 0;
  for (let i = 0; i < full.length - 1; i++) {
    const gap = full[i + 1].x - full[i].x;
    if (gap > bestGap) {
      bestGap = gap;
      insertAfter = i;
    }
  }
  if (bestGap < 0.04) return;
  const midX = Math.round(((full[insertAfter].x + full[insertAfter + 1].x) / 2) * 1000) / 1000;
  const midY = Math.round(((full[insertAfter].y + full[insertAfter + 1].y) / 2) * 1000) / 1000;
  pts.splice(insertAfter, 0, { x: midX, y: midY });
  activeIdx.value = insertAfter;
  emit("update:controlPoints", pts);
}

function removeSelectedPoint() {
  if (!isCustom.value || props.controlPoints.length <= 1 || selectedIdx.value < 0) return;
  const next = props.controlPoints.filter((_, i) => i !== selectedIdx.value);
  activeIdx.value = Math.max(0, selectedIdx.value - 1);
  emit("update:controlPoints", next);
}

function updateSelectedCoord(axis: "x" | "y", pctVal: number) {
  const idx = selectedIdx.value;
  if (!isCustom.value || idx < 0 || !Number.isFinite(pctVal)) return;
  const next = props.controlPoints.map((p) => ({ ...p }));
  const v = pctVal / 100;
  if (axis === "x") {
    const { minX, maxX } = boundsForIndex(next, idx);
    next[idx].x = Math.round(Math.min(Math.max(v, minX), maxX) * 1000) / 1000;
  } else {
    next[idx].y = Math.round(Math.min(Math.max(v, 0), 1) * 1000) / 1000;
  }
  emit("update:controlPoints", next);
}
</script>

<template>
  <div class="curve-wrap">
    <svg
      ref="svgRef"
      :viewBox="`0 0 ${SIZE} ${SIZE}`"
      class="curve-svg"
      @pointermove="onPointerMove"
      @pointerup="stopDrag"
      @pointercancel="stopDrag"
    >
      <g v-for="step in 4" :key="'g' + step">
        <line
          :x1="toSvgX(step * 0.25)"
          :y1="PAD"
          :x2="toSvgX(step * 0.25)"
          :y2="PAD + PLOT"
          stroke="var(--scope-grid)"
          stroke-width="1"
        />
        <line
          :x1="PAD"
          :y1="toSvgY(step * 0.25)"
          :x2="PAD + PLOT"
          :y2="toSvgY(step * 0.25)"
          stroke="var(--scope-grid)"
          stroke-width="1"
        />
      </g>

      <rect :x="PAD" :y="PAD" :width="PLOT" :height="PLOT" fill="var(--scope-bg)" stroke="var(--scope-ring)" stroke-width="1" />

      <rect
        v-if="deadzone.inner > 0"
        :x="PAD"
        :y="PAD"
        :width="deadzone.inner * PLOT"
        :height="PLOT"
        fill="var(--coral-soft)"
      />
      <rect
        v-if="deadzone.outer < 1"
        :x="toSvgX(deadzone.outer)"
        :y="PAD"
        :width="(1 - deadzone.outer) * PLOT"
        :height="PLOT"
        fill="var(--warn-soft)"
      />
      <line
        v-if="deadzone.anti_inner > 0"
        :x1="PAD"
        :y1="toSvgY(deadzone.anti_inner)"
        :x2="PAD + PLOT"
        :y2="toSvgY(deadzone.anti_inner)"
        stroke="var(--ice)"
        stroke-opacity="0.55"
        stroke-dasharray="4 3"
      />

      <line
        :x1="toSvgX(0)"
        :y1="toSvgY(0)"
        :x2="toSvgX(1)"
        :y2="toSvgY(1)"
        stroke="var(--scope-dash)"
        stroke-dasharray="4 4"
        stroke-width="1"
      />

      <path :d="curvePath" fill="none" stroke="var(--scope-ink)" stroke-width="2" stroke-linecap="square" />

      <circle
        v-if="liveInputR > 0"
        :cx="toSvgX(liveInputR)"
        :cy="toSvgY(liveCurvedR)"
        r="4"
        fill="var(--ice)"
        stroke="var(--scope-bg)"
        stroke-width="1.2"
      />

      <g v-if="isCustom">
        <g v-for="(pt, idx) in controlPoints" :key="'pt' + idx">
          <circle
            :cx="toSvgX(pt.x)"
            :cy="toSvgY(pt.y)"
            :r="selectedIdx === idx ? 6 : 5"
            fill="var(--scope-dish)"
            :stroke="selectedIdx === idx ? 'var(--ice)' : 'var(--coral)'"
            stroke-width="2"
            style="cursor: grab"
            @pointerdown="startDrag(idx, $event)"
          />
          <text
            v-if="controlPoints.length <= 5 || selectedIdx === idx"
            :x="toSvgX(pt.x)"
            :y="toSvgY(pt.y) - 9"
            :fill="selectedIdx === idx ? 'var(--ice)' : 'var(--scope-ink)'"
            font-size="9"
            text-anchor="middle"
            class="mono"
          >
            {{ Math.round(pt.x * 100) }}/{{ Math.round(pt.y * 100) }}
          </text>
        </g>
      </g>

      <text :x="PAD + PLOT / 2" :y="SIZE - 5" fill="var(--muted)" font-size="10" text-anchor="middle" class="mono">
        INPUT
      </text>
      <text
        :x="10"
        :y="PAD + PLOT / 2"
        fill="var(--muted)"
        font-size="10"
        text-anchor="middle"
        class="mono"
        :transform="`rotate(-90 10 ${PAD + PLOT / 2})`"
      >
        OUTPUT
      </text>
    </svg>

    <div v-if="isCustom && selectedPoint" class="pt-toolbar mono">
      <div class="pt-row">
        <span class="pt-badge">{{ controlPoints.length + 2 }}/10 pts · P{{ selectedIdx + 1 }}</span>
        <div class="pt-btns">
          <button
            class="btn pt-btn"
            :disabled="controlPoints.length >= MAX_INTERIOR_POINTS"
            @click="addPoint"
          >
            + Pt
          </button>
          <button
            class="btn pt-btn"
            :disabled="controlPoints.length <= 1"
            @click="removeSelectedPoint"
          >
            - Del
          </button>
        </div>
      </div>
      <div class="pt-row">
        <label class="pt-coord">
          <span>X%</span>
          <input
            type="number"
            min="2"
            max="98"
            step="1"
            :value="Math.round(selectedPoint.x * 100)"
            @change="updateSelectedCoord('x', Number(($event.target as HTMLInputElement).value))"
          />
        </label>
        <label class="pt-coord">
          <span>Y%</span>
          <input
            type="number"
            min="0"
            max="100"
            step="1"
            :value="Math.round(selectedPoint.y * 100)"
            @change="updateSelectedCoord('y', Number(($event.target as HTMLInputElement).value))"
          />
        </label>
        <span class="pt-raw">
          ({{ Math.round(selectedPoint.x * 255) }}, {{ Math.round(selectedPoint.y * 255) }})
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.curve-wrap {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 10px;
}

.curve-svg {
  width: 100%;
  max-width: 268px;
  height: auto;
  touch-action: none;
  user-select: none;
}

.pt-toolbar {
  width: 100%;
  max-width: 268px;
  border-top: 1px solid var(--line);
  padding-top: 7px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 10.5px;
  color: var(--text);
}

.pt-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.pt-badge {
  color: var(--ice);
}

.pt-btns {
  display: flex;
  gap: 4px;
}

.pt-btn {
  padding: 2px 7px;
  font-size: 10.5px;
}

.pt-coord {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.pt-coord input {
  width: 46px;
  background: var(--panel);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  color: var(--text);
  padding: 2px 4px;
  font-family: inherit;
  font-size: 10.5px;
}

.pt-raw {
  color: var(--muted);
  font-size: 10px;
}
</style>
