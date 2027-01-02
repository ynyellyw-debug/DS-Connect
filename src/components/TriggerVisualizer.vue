<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import { t } from "../i18n";
import { computeTickArcMarks, stepPeakHoldDecay } from "../utils/diagramGeometry";
import type { HairTriggerMode, TriggerOutput } from "../types";

const props = defineProps<{
  sideLabel: string;
  rawTriggerU8: number;
  triggerOut: TriggerOutput;
  hairMode: HairTriggerMode;
  turboEnabled?: boolean;
  turboRateHz?: number;
  interactive: boolean;
}>();

const emit = defineEmits<{
  (e: "simulate", rawTrig: number): void;
}>();

const INNER_ARC_R = 60;
const INNER_CIRC = 2 * Math.PI * INNER_ARC_R;
const INNER_ARC_LEN = INNER_CIRC * (260 / 360);

const gaugeTicks = computeTickArcMarks(41, {
  cx: 105,
  cy: 105,
  innerR: 70,
  outerR: 83,
  startDeg: -220,
  sweepDeg: 260,
});

const rawArcOffset = computed(() => INNER_ARC_LEN * (1 - props.triggerOut.raw_norm));
const outPct = computed(() => Math.round(props.triggerOut.out_norm * 100));
const rawPct = computed(() => Math.round(props.triggerOut.raw_norm * 100));

// Passive ~900ms Peak-Hold tick (zero idle RAF loop)
const peakNorm = ref(0);
let peakTimer: ReturnType<typeof setTimeout> | null = null;

watch(
  () => props.triggerOut.out_norm,
  (val) => {
    const step = stepPeakHoldDecay(peakNorm.value, val, peakTimer !== null);
    peakNorm.value = step.nextPeak;
    if (step.shouldScheduleDecay) {
      if (peakTimer) clearTimeout(peakTimer);
      peakTimer = setTimeout(() => {
        peakTimer = null;
        peakNorm.value = props.triggerOut.out_norm;
      }, 900);
    }
  }
);

onUnmounted(() => {
  if (peakTimer) {
    clearTimeout(peakTimer);
    peakTimer = null;
  }
});

const peakTickIdx = computed(() =>
  peakNorm.value > props.triggerOut.out_norm + 0.025
    ? Math.min(40, Math.max(0, Math.round(peakNorm.value * 40)))
    : -1
);
</script>

<template>
  <div class="trig-vis">
    <div class="vis-top">
      <span class="vis-title">{{ t("trig.liveGauge", { side: sideLabel }) }}</span>
      <span class="pill" :class="triggerOut.turbo_active || turboEnabled ? 'warn' : triggerOut.actuated ? 'ok' : 'info'">
        <template v-if="triggerOut.turbo_active">
          TURBO {{ Math.round(turboRateHz ?? 20) }} Hz
        </template>
        <template v-else-if="turboEnabled">
          Turbo {{ Math.round(turboRateHz ?? 20) }} Hz
        </template>
        <template v-else>
          {{ hairMode === "off" ? t("trig.modeOff") : hairMode === "fixed" ? t("trig.modeFixed") : t("trig.modeRapid") }}:
          {{ triggerOut.actuated ? t("trig.firing") : t("trig.idle") }}
        </template>
      </span>
    </div>

    <div class="gauge-center">
      <svg viewBox="0 0 210 210" class="gauge-svg">
        <!-- Ambient Dial Backing -->
        <circle cx="105" cy="105" r="90" fill="var(--scope-bg)" stroke="var(--scope-grid)" stroke-width="1" />

        <!-- Inner Continuous Raw Sensor Ring -->
        <g transform="rotate(140 105 105)">
          <circle
            cx="105"
            cy="105"
            :r="INNER_ARC_R"
            fill="none"
            stroke="var(--scope-grid)"
            stroke-width="3.5"
            stroke-opacity="0.45"
            :stroke-dasharray="`${INNER_ARC_LEN} ${INNER_CIRC}`"
          />
          <circle
            cx="105"
            cy="105"
            :r="INNER_ARC_R"
            fill="none"
            stroke="var(--muted)"
            stroke-width="3.5"
            stroke-opacity="0.7"
            :stroke-dasharray="`${INNER_ARC_LEN} ${INNER_CIRC}`"
            :stroke-dashoffset="rawArcOffset"
          />
        </g>

        <!-- 41-Tick Radial Sweep Gauge -->
        <g>
          <line
            v-for="tk in gaugeTicks"
            :key="tk.index"
            :x1="tk.index % 10 === 0 ? tk.x1 - (tk.x2 - tk.x1) * 0.2 : tk.x1"
            :y1="tk.index % 10 === 0 ? tk.y1 - (tk.y2 - tk.y1) * 0.2 : tk.y1"
            :x2="tk.x2"
            :y2="tk.y2"
            :stroke="
              tk.index === peakTickIdx
                ? 'var(--warn)'
                : tk.pct <= triggerOut.out_norm && triggerOut.out_norm > 0.005
                  ? (triggerOut.actuated ? 'var(--coral)' : 'var(--ice)')
                  : 'var(--scope-grid)'
            "
            :stroke-width="tk.index === peakTickIdx || tk.index % 10 === 0 ? 2.4 : 1.7"
            stroke-linecap="round"
            :stroke-opacity="
              tk.index === peakTickIdx || (tk.pct <= triggerOut.out_norm && triggerOut.out_norm > 0.005) ? 1 : 0.65
            "
          />
        </g>

        <text x="105" y="102" text-anchor="middle" fill="var(--text)" font-size="27" font-weight="700" class="mono">
          {{ outPct }}%
        </text>
        <text x="105" y="122" text-anchor="middle" fill="var(--muted)" font-size="10.5" class="mono">
          Raw {{ rawPct }}% ({{ rawTriggerU8 }} → {{ triggerOut.out_u8 }})
        </text>
        <text x="48" y="176" text-anchor="middle" fill="var(--muted)" font-size="8.5" class="mono">0%</text>
        <text x="162" y="176" text-anchor="middle" fill="var(--muted)" font-size="8.5" class="mono">100%</text>
      </svg>
    </div>

    <div v-if="interactive" class="sim-bar">
      <label class="field-label mono" style="white-space: nowrap">Sim {{ sideLabel }}:</label>
      <input
        type="range"
        min="0"
        max="255"
        :value="rawTriggerU8"
        @input="emit('simulate', Number(($event.target as HTMLInputElement).value))"
      />
    </div>
  </div>
</template>

<style scoped>
.trig-vis {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
}

.vis-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px 8px;
}

.vis-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text);
  white-space: nowrap;
}

.vis-top .pill {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
}

.gauge-center {
  display: flex;
  justify-content: center;
}

.gauge-svg {
  width: 100%;
  max-width: 205px;
  height: auto;
}

.sim-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  border-top: 1px solid var(--line);
  padding-top: 8px;
}
</style>
