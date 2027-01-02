<script setup lang="ts">
import { computed, ref, useId } from "vue";
import { t } from "../i18n";
import type { CurveMode, CurvePoint, DeadzoneConfig } from "../types";
import {
  buildAreaFillPath,
  buildDeadzoneBands,
  buildSignedDeviationPaths,
  buildSmoothSplinePath,
  computeLocalSlope,
  evaluateCurveHoverAt,
} from "../utils/diagramGeometry";

const gradId = useId();
const clipId = useId();
const bgGradId = useId();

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
const hoverNormX = ref<number | null>(null);

const W = 320;
const H = 264;
const PAD_L = 34;
const PAD_R = 14;
const PAD_T = 16;
const PAD_B = 26;
const PW = W - PAD_L - PAD_R;
const PH = H - PAD_T - PAD_B;

function toSvgX(normX: number): number {
  return PAD_L + Math.max(0, Math.min(1, normX)) * PW;
}

function toSvgY(normY: number): number {
  return PAD_T + (1 - Math.max(0, Math.min(1, normY))) * PH;
}

const isLinearKneeCustom = computed(
  () => props.curveMode.type === "custom" && props.curveMode.curvature < 0.05,
);

const curvePath = computed(() =>
  buildSmoothSplinePath(props.samples, toSvgX, toSvgY, {
    linearSegmentsOnly: isLinearKneeCustom.value,
  }),
);

const isCustom = computed(() => props.curveMode.type === "custom");

const selectedIdx = computed(() => {
  if (props.controlPoints.length === 0) return -1;
  return Math.min(Math.max(activeIdx.value, 0), props.controlPoints.length - 1);
});

const selectedPoint = computed(() => {
  const i = selectedIdx.value;
  return i >= 0 ? props.controlPoints[i] : null;
});

const livePointXY = computed(() => ({
  x: toSvgX(props.liveInputR),
  y: toSvgY(props.liveCurvedR),
}));

const areaFillPath = computed(() => buildAreaFillPath(props.samples, PAD_L, PW, PAD_T, PH));
const signedDeviationPaths = computed(() =>
  buildSignedDeviationPaths(props.samples, toSvgX, toSvgY),
);

const dzBands = computed(() => {
  const norm = buildDeadzoneBands(props.deadzone, 0, 1);
  return {
    innerWidth: norm.innerWidth * PW,
    outerX: PAD_L + norm.outerX * PW,
    outerWidth: norm.outerWidth * PW,
    antiInnerY: PAD_T + norm.antiInnerY * PH,
  };
});

const minorTicks = [0.1, 0.2, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9];
const majorTicks = [0.25, 0.5, 0.75];

const liveSlope = computed(() => {
  const queryX = props.liveInputR > 0.01 ? props.liveInputR : 0.5;
  return computeLocalSlope(props.samples, queryX);
});

const hoverReadout = computed(() =>
  hoverNormX.value !== null ? evaluateCurveHoverAt(props.samples, hoverNormX.value) : null,
);

const hudState = computed(() => {
  if (hoverReadout.value) {
    return {
      active: true,
      inPct: Math.round(hoverReadout.value.x * 100),
      outPct: Math.round(hoverReadout.value.y * 100),
      slope: hoverReadout.value.slope,
      rawByte: hoverReadout.value.rawByte,
    };
  }
  if (props.liveInputR > 0.01) {
    return {
      active: true,
      inPct: Math.round(props.liveInputR * 100),
      outPct: Math.round(props.liveCurvedR * 100),
      slope: liveSlope.value,
      rawByte: Math.round(Math.max(0, Math.min(1, props.liveInputR)) * 255),
    };
  }
  return {
    active: false,
    inPct: 50,
    outPct: 50,
    slope: liveSlope.value,
    rawByte: 128,
  };
});

function svgCoordsFromEvent(evt: PointerEvent): { px: number; py: number } | null {
  if (!svgRef.value) return null;
  const rect = svgRef.value.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return null;
  return {
    px: ((evt.clientX - rect.left) * W) / rect.width,
    py: ((evt.clientY - rect.top) * H) / rect.height,
  };
}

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

function onSvgPointerDown(evt: PointerEvent) {
  if (!isCustom.value || props.controlPoints.length >= MAX_INTERIOR_POINTS) return;
  const pt = svgCoordsFromEvent(evt);
  if (!pt) return;
  if (pt.px < PAD_L || pt.px > PAD_L + PW || pt.py < PAD_T || pt.py > PAD_T + PH) return;

  const normX = Math.max(0.03, Math.min(0.97, (pt.px - PAD_L) / PW));
  const normY = Math.max(0, Math.min(1, 1 - (pt.py - PAD_T) / PH));
  const evalPt = evaluateCurveHoverAt(props.samples, normX);
  if (!evalPt || Math.abs(evalPt.y - normY) > 0.14) return;
  if (props.controlPoints.some((cp) => Math.abs(cp.x - normX) < 0.025)) return;

  const next = props.controlPoints.map((p) => ({ ...p }));
  const rx = Math.round(normX * 1000) / 1000;
  const ry = Math.round(normY * 1000) / 1000;
  let insertIdx = next.findIndex((p) => p.x > rx);
  if (insertIdx === -1) insertIdx = next.length;
  next.splice(insertIdx, 0, { x: rx, y: ry });
  activeIdx.value = insertIdx;
  emit("update:controlPoints", next);
}

function onPointerMove(evt: PointerEvent) {
  const coords = svgCoordsFromEvent(evt);
  if (!coords) return;
  const { px, py } = coords;

  if (px >= PAD_L - 8 && px <= PAD_L + PW + 8 && py >= PAD_T - 8 && py <= PAD_T + PH + 8) {
    hoverNormX.value = Math.max(0, Math.min(1, (px - PAD_L) / PW));
  } else if (draggingIdx.value === null) {
    hoverNormX.value = null;
  }

  if (draggingIdx.value === null) return;
  const rawX = (px - PAD_L) / PW;
  const rawY = 1 - (py - PAD_T) / PH;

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

function onPointerLeave() {
  hoverNormX.value = null;
  stopDrag();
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
      :viewBox="`0 0 ${W} ${H}`"
      class="curve-svg"
      :style="{ cursor: isCustom ? 'crosshair' : 'default' }"
      @pointerdown="onSvgPointerDown"
      @pointermove="onPointerMove"
      @pointerup="stopDrag"
      @pointercancel="stopDrag"
      @pointerleave="onPointerLeave"
    >
      <defs>
        <linearGradient :id="gradId" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--coral)" stop-opacity="0.22" />
          <stop offset="72%" stop-color="var(--ice)" stop-opacity="0.08" />
          <stop offset="100%" stop-color="var(--ice)" stop-opacity="0.01" />
        </linearGradient>
        <radialGradient :id="bgGradId" cx="50%" cy="46%" r="68%">
          <stop offset="0%" stop-color="var(--scope-dish)" stop-opacity="1" />
          <stop offset="100%" stop-color="var(--scope-bg)" stop-opacity="1" />
        </radialGradient>
        <clipPath :id="clipId">
          <rect :x="PAD_L" :y="PAD_T" :width="PW" :height="PH" rx="4" />
        </clipPath>
      </defs>

      <rect
        :x="PAD_L"
        :y="PAD_T"
        :width="PW"
        :height="PH"
        rx="4"
        :fill="`url(#${bgGradId})`"
        stroke="var(--scope-ring)"
        stroke-width="1"
      />

      <g :clip-path="`url(#${clipId})`">
        <rect
          v-if="dzBands.innerWidth > 0"
          :x="PAD_L"
          :y="PAD_T"
          :width="dzBands.innerWidth"
          :height="PH"
          fill="var(--coral-soft)"
        />
        <rect
          v-if="dzBands.outerWidth > 0"
          :x="dzBands.outerX"
          :y="PAD_T"
          :width="dzBands.outerWidth"
          :height="PH"
          fill="var(--warn-soft)"
        />

        <g v-for="m in minorTicks" :key="'mn' + m" opacity="0.34">
          <line :x1="toSvgX(m)" :y1="PAD_T" :x2="toSvgX(m)" :y2="PAD_T + PH" stroke="var(--scope-grid)" stroke-width="0.6" />
          <line :x1="PAD_L" :y1="toSvgY(m)" :x2="PAD_L + PW" :y2="toSvgY(m)" stroke="var(--scope-grid)" stroke-width="0.6" />
        </g>

        <g v-for="step in majorTicks" :key="'mj' + step">
          <line :x1="toSvgX(step)" :y1="PAD_T" :x2="toSvgX(step)" :y2="PAD_T + PH" stroke="var(--scope-grid)" stroke-width="1" />
          <line :x1="PAD_L" :y1="toSvgY(step)" :x2="PAD_L + PW" :y2="toSvgY(step)" stroke="var(--scope-grid)" stroke-width="1" />
        </g>

        <path v-if="areaFillPath" :d="areaFillPath" :fill="`url(#${gradId})`" />
        <path
          v-if="signedDeviationPaths.boostPath"
          :d="signedDeviationPaths.boostPath"
          fill="var(--coral)"
          fill-opacity="0.13"
        />
        <path
          v-if="signedDeviationPaths.dampPath"
          :d="signedDeviationPaths.dampPath"
          fill="var(--ice)"
          fill-opacity="0.13"
        />

        <line
          v-if="deadzone.anti_inner > 0"
          :x1="PAD_L"
          :y1="dzBands.antiInnerY"
          :x2="PAD_L + PW"
          :y2="dzBands.antiInnerY"
          stroke="var(--ice)"
          stroke-opacity="0.65"
          stroke-dasharray="4 3"
          stroke-width="1.1"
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

        <g v-if="hoverReadout && draggingIdx === null">
          <line
            :x1="toSvgX(hoverReadout.x)"
            :y1="PAD_T"
            :x2="toSvgX(hoverReadout.x)"
            :y2="PAD_T + PH"
            stroke="var(--coral)"
            stroke-opacity="0.45"
            stroke-dasharray="2.5 2.5"
          />
          <line
            :x1="PAD_L"
            :y1="toSvgY(hoverReadout.y)"
            :x2="PAD_L + PW"
            :y2="toSvgY(hoverReadout.y)"
            stroke="var(--coral)"
            stroke-opacity="0.45"
            stroke-dasharray="2.5 2.5"
          />
        </g>

        <g v-if="liveInputR > 0.01">
          <line
            :x1="livePointXY.x"
            :y1="PAD_T"
            :x2="livePointXY.x"
            :y2="PAD_T + PH"
            stroke="var(--ice)"
            stroke-opacity="0.35"
            stroke-dasharray="2.5 2.5"
          />
          <line
            :x1="PAD_L"
            :y1="livePointXY.y"
            :x2="PAD_L + PW"
            :y2="livePointXY.y"
            stroke="var(--ice)"
            stroke-opacity="0.35"
            stroke-dasharray="2.5 2.5"
          />
        </g>
      </g>

      <path
        :d="curvePath"
        fill="none"
        stroke="var(--scope-ink)"
        stroke-width="2.2"
        stroke-linecap="round"
        stroke-linejoin="round"
      />

      <g>
        <rect
          :x="PAD_L + 6"
          :y="PAD_T + 6"
          width="186"
          height="18"
          rx="4"
          fill="var(--scope-dish)"
          fill-opacity="0.94"
          stroke="var(--scope-grid)"
        />
        <text :x="PAD_L + 12" :y="PAD_T + 18" fill="var(--scope-ink)" font-size="8.6" class="mono">
          <template v-if="hudState.active">
            {{ hudState.inPct }}% → {{ hudState.outPct }}% · ×{{ hudState.slope.toFixed(2) }} · {{ t("curveEd.rawByte", { val: hudState.rawByte }) }}
          </template>
          <template v-else>
            {{ t("curveEd.gain") }} @50% · ×{{ hudState.slope.toFixed(2) }}
          </template>
        </text>
      </g>

      <g v-if="hoverReadout && draggingIdx === null">
        <circle :cx="toSvgX(hoverReadout.x)" :cy="toSvgY(hoverReadout.y)" r="7" fill="var(--coral)" fill-opacity="0.16" />
        <circle
          :cx="toSvgX(hoverReadout.x)"
          :cy="toSvgY(hoverReadout.y)"
          r="3.8"
          fill="var(--coral)"
          stroke="var(--scope-bg)"
          stroke-width="1.2"
        />
      </g>

      <g v-if="liveInputR > 0.01">
        <circle :cx="livePointXY.x" :cy="livePointXY.y" r="8" fill="var(--ice)" fill-opacity="0.18" />
        <circle
          :cx="livePointXY.x"
          :cy="livePointXY.y"
          r="4"
          fill="var(--ice)"
          stroke="var(--scope-bg)"
          stroke-width="1.3"
        />
      </g>

      <g v-if="isCustom">
        <g v-for="(pt, idx) in controlPoints" :key="'pt' + idx">
          <circle
            :cx="toSvgX(pt.x)"
            :cy="toSvgY(pt.y)"
            :r="selectedIdx === idx ? 9 : 7.5"
            fill="none"
            :stroke="selectedIdx === idx ? 'var(--ice)' : 'var(--coral)'"
            stroke-opacity="0.32"
            stroke-width="1.2"
          />
          <circle
            :cx="toSvgX(pt.x)"
            :cy="toSvgY(pt.y)"
            :r="selectedIdx === idx ? 5.8 : 4.8"
            fill="var(--scope-dish)"
            :stroke="selectedIdx === idx ? 'var(--ice)' : 'var(--coral)'"
            stroke-width="2"
            style="cursor: grab"
            @pointerdown.stop="startDrag(idx, $event)"
          />
          <text
            v-if="controlPoints.length <= 5 || selectedIdx === idx"
            :x="toSvgX(pt.x)"
            :y="toSvgY(pt.y) - 11"
            :fill="selectedIdx === idx ? 'var(--ice)' : 'var(--scope-ink)'"
            font-size="8.8"
            text-anchor="middle"
            class="mono"
          >
            {{ Math.round(pt.x * 100) }}/{{ Math.round(pt.y * 100) }}
          </text>
        </g>
      </g>

      <text :x="PAD_L + PW / 2" :y="H - 6" fill="var(--muted)" font-size="9.5" text-anchor="middle" class="mono">
        {{ t("curveEd.input") }}
      </text>
      <text
        :x="11"
        :y="PAD_T + PH / 2"
        fill="var(--muted)"
        font-size="9.5"
        text-anchor="middle"
        class="mono"
        :transform="`rotate(-90 11 ${PAD_T + PH / 2})`"
      >
        {{ t("curveEd.output") }}
      </text>
    </svg>

    <div class="curve-hint mono">{{ t("curveEd.addOnCurveHint") }}</div>

    <div v-if="isCustom && selectedPoint" class="pt-toolbar mono">
      <div class="pt-row">
        <span class="pt-badge">{{ controlPoints.length + 2 }}/10 pts · P{{ selectedIdx + 1 }}</span>
        <div class="pt-btns">
          <button
            class="btn btn-sm"
            :disabled="controlPoints.length >= MAX_INTERIOR_POINTS"
            @click="addPoint"
          >
            {{ t("curveEd.addPoint") }}
          </button>
          <button
            class="btn btn-sm"
            :disabled="controlPoints.length <= 1"
            @click="removeSelectedPoint"
          >
            {{ t("curveEd.delPoint") }}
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
  max-width: 320px;
  height: auto;
  touch-action: none;
  user-select: none;
}

.curve-hint {
  font-size: 9.5px;
  color: var(--muted);
  text-align: center;
}

.pt-toolbar {
  width: 100%;
  max-width: 320px;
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
