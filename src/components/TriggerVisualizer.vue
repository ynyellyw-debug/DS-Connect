<script setup lang="ts">
import { computed } from "vue";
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

const RADIUS = 82;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
const ARC_LEN = CIRCUMFERENCE * 0.72;

const outArcOffset = computed(() => ARC_LEN * (1 - props.triggerOut.out_norm));
const rawArcOffset = computed(() => ARC_LEN * (1 - props.triggerOut.raw_norm));
const outPct = computed(() => Math.round(props.triggerOut.out_norm * 100));
const rawPct = computed(() => Math.round(props.triggerOut.raw_norm * 100));
</script>

<template>
  <div class="trig-vis">
    <div class="vis-top">
      <span class="vis-title">{{ sideLabel }} Live Gauge</span>
      <span class="pill" :class="triggerOut.turbo_active || turboEnabled ? 'warn' : triggerOut.actuated ? 'ok' : 'info'">
        <template v-if="triggerOut.turbo_active">
          TURBO {{ Math.round(turboRateHz ?? 20) }} Hz
        </template>
        <template v-else-if="turboEnabled">
          Turbo {{ Math.round(turboRateHz ?? 20) }} Hz
        </template>
        <template v-else>
          {{ hairMode === "off" ? "Analog" : hairMode === "fixed" ? "Fixed Hair" : "Rapid Trigger" }}:
          {{ triggerOut.actuated ? "FIRING" : "Idle" }}
        </template>
      </span>
    </div>

    <div class="gauge-center">
      <svg viewBox="0 0 210 210" class="gauge-svg">
        <g transform="rotate(140 105 105)">
          <circle
            cx="105"
            cy="105"
            :r="RADIUS"
            fill="none"
            stroke="var(--scope-grid)"
            stroke-width="9"
            stroke-linecap="butt"
            :stroke-dasharray="`${ARC_LEN} ${CIRCUMFERENCE}`"
          />
          <circle
            cx="105"
            cy="105"
            :r="RADIUS - 13"
            fill="none"
            stroke="var(--muted)"
            stroke-width="3"
            stroke-linecap="butt"
            :stroke-dasharray="`${ARC_LEN} ${CIRCUMFERENCE}`"
            :stroke-dashoffset="rawArcOffset"
            opacity="0.55"
          />
          <circle
            cx="105"
            cy="105"
            :r="RADIUS"
            fill="none"
            :stroke="triggerOut.actuated ? 'var(--coral)' : 'var(--ice)'"
            stroke-width="9"
            stroke-linecap="butt"
            :stroke-dasharray="`${ARC_LEN} ${CIRCUMFERENCE}`"
            :stroke-dashoffset="outArcOffset"
          />
        </g>
        <text x="105" y="98" text-anchor="middle" fill="var(--text)" font-size="28" font-weight="700" class="mono">
          {{ outPct }}%
        </text>
        <text x="105" y="120" text-anchor="middle" fill="var(--muted)" font-size="11" class="mono">
          Raw {{ rawPct }}% ({{ rawTriggerU8 }} → {{ triggerOut.out_u8 }})
        </text>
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
  gap: 8px;
}

.vis-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text);
  white-space: nowrap;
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
