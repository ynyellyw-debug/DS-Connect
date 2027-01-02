<script setup lang="ts">
import { computed, useId } from "vue";
import { buildPolarDotMatrix } from "../utils/diagramGeometry";

const uid = useId();

const props = withDefaults(
  defineProps<{
    title: string;
    side: "left" | "right";
    normX: number;
    normY: number;
    deadzoneInnerPct: number;
    secondaryMeta?: string;
    accentColor?: "coral" | "ice";
  }>(),
  {
    secondaryMeta: "",
    accentColor: "coral",
  }
);

const emit = defineEmits<{
  "open-stick": [side: "left" | "right"];
}>();

const SIZE = 186;
const C = SIZE / 2;
const R = 74;

const RINGS = [
  { radius: 0.25, count: 12 },
  { radius: 0.50, count: 20 },
  { radius: 0.75, count: 28 },
  { radius: 1.0, count: 36 },
] as const;

const clampedVec = computed(() => {
  const x = Number.isFinite(props.normX) ? Math.max(-1, Math.min(1, props.normX)) : 0;
  const y = Number.isFinite(props.normY) ? Math.max(-1, Math.min(1, props.normY)) : 0;
  return { x, y, moved: Math.hypot(x, y) > 0.03 };
});

const dots = computed(() =>
  buildPolarDotMatrix(RINGS, C, C, R, clampedVec.value.x, clampedVec.value.y)
);

const dzRadius = computed(() => {
  const pct = Math.max(0, Math.min(50, props.deadzoneInnerPct));
  return Math.max(6, (pct / 100) * R);
});

const cursorPos = computed(() => ({
  cx: C + clampedVec.value.x * R,
  cy: C + clampedVec.value.y * R,
}));

const accentVar = computed(() => (props.accentColor === "ice" ? "var(--ice)" : "var(--coral)"));
</script>

<template>
  <div class="dot-scope-wing">
    <button
      type="button"
      class="wing-title-btn"
      @click="emit('open-stick', side)"
    >
      <span>{{ title }}</span>
      <svg class="wing-chev" viewBox="0 0 12 12" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M4.5 2.5L8 6l-3.5 3.5" />
      </svg>
    </button>

    <button
      type="button"
      class="dot-matrix-btn"
      :aria-label="title"
      @click="emit('open-stick', side)"
    >
      <svg :viewBox="`0 0 ${SIZE} ${SIZE}`" class="dot-matrix-svg" aria-hidden="true">
        <defs>
          <radialGradient :id="`halo-${uid}`" cx="50%" cy="50%" r="50%">
            <stop offset="0%" :stop-color="accentVar" stop-opacity="0.18" />
            <stop offset="100%" :stop-color="accentVar" stop-opacity="0" />
          </radialGradient>
        </defs>

        <!-- Center ambient deadzone vignette -->
        <circle :cx="C" :cy="C" :r="R * 0.65" :fill="`url(#halo-${uid})`" :opacity="clampedVec.moved ? 0.85 : 0.32" />

        <!-- Subtle crosshair axes -->
        <line :x1="C - R" :y1="C" :x2="C + R" :y2="C" stroke="var(--line)" stroke-width="0.7" />
        <line :x1="C" :y1="C - R" :x2="C" :y2="C + R" stroke="var(--line)" stroke-width="0.7" />

        <!-- Concentric Stick Labs dot matrix -->
        <circle
          v-for="(d, idx) in dots"
          :key="idx"
          :cx="d.x.toFixed(1)"
          :cy="d.y.toFixed(1)"
          :r="d.r.toFixed(2)"
          :fill="d.glow > 0.2 ? accentVar : 'var(--text-2)'"
          :fill-opacity="(0.22 + d.glow * 0.72).toFixed(2)"
        />

        <!-- Inner deadzone threshold boundary -->
        <circle
          :cx="C"
          :cy="C"
          :r="dzRadius"
          fill="var(--coral-soft)"
          :stroke="accentVar"
          stroke-opacity="0.52"
          stroke-width="1"
        />

        <!-- Active deflection chord and orb -->
        <line
          v-if="clampedVec.moved"
          :x1="C"
          :y1="C"
          :x2="cursorPos.cx"
          :y2="cursorPos.cy"
          :stroke="accentVar"
          stroke-width="1.5"
          stroke-opacity="0.82"
          stroke-linecap="round"
        />
        <circle
          :cx="cursorPos.cx"
          :cy="cursorPos.cy"
          :r="clampedVec.moved ? 9 : 6.5"
          :fill="accentVar"
          :fill-opacity="clampedVec.moved ? 0.2 : 0.1"
        />
        <circle
          :cx="cursorPos.cx"
          :cy="cursorPos.cy"
          r="4.2"
          fill="var(--chassis)"
          :stroke="accentVar"
          stroke-width="2"
        />
      </svg>
    </button>

    <div class="wing-readout">
      <strong class="wing-dz">{{ Math.round(deadzoneInnerPct) }}%</strong>
      <span v-if="secondaryMeta" class="wing-meta mono">{{ secondaryMeta }}</span>
    </div>
  </div>
</template>

<style scoped>
.dot-scope-wing {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 12px 10px;
  min-width: 0;
}

.wing-title-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 4px 8px;
  border: none;
  border-radius: var(--radius-ctrl);
  background: transparent;
  color: var(--text-2);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition:
    color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui);
}

.wing-title-btn:hover {
  color: var(--text);
  background: var(--panel-2);
}

.wing-chev {
  opacity: 0.72;
  transition: transform var(--dur-fast) var(--ease-ui);
}

.wing-title-btn:hover .wing-chev {
  transform: translateX(2px);
  opacity: 1;
}

.dot-matrix-btn {
  display: grid;
  place-items: center;
  padding: 4px;
  border: none;
  background: transparent;
  border-radius: 50%;
  cursor: pointer;
  transition: transform var(--dur-fast) var(--ease-ui);
}

.dot-matrix-btn:hover {
  transform: scale(1.02);
}

.dot-matrix-svg {
  width: 100%;
  max-width: 176px;
  height: auto;
  display: block;
}

.wing-readout {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
}

.wing-dz {
  font-size: 20px;
  font-weight: 500;
  line-height: 1.1;
  color: var(--text);
  font-variant-numeric: tabular-nums;
}

.wing-meta {
  font-size: 11px;
  color: var(--muted);
}
</style>
