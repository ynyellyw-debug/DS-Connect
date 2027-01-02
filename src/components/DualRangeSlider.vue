<script setup lang="ts">
import { computed } from "vue";
import { t } from "../i18n";

const props = defineProps<{
  minVal: number; // e.g., 0..49
  maxVal: number; // e.g., 50..100
  minLabel?: string;
  maxLabel?: string;
}>();

const emit = defineEmits<{
  (e: "update:minVal", val: number): void;
  (e: "update:maxVal", val: number): void;
  (e: "commit"): void;
}>();

const minPct = computed(() => Math.round(props.minVal * 100));
const maxPct = computed(() => Math.round(props.maxVal * 100));

function setMinPct(pct: number) {
  const clamped = Math.min(Math.max(0, Math.round(pct)), maxPct.value - 1);
  emit("update:minVal", Math.round(clamped) / 100);
}

function setMaxPct(pct: number) {
  const clamped = Math.max(Math.min(100, Math.round(pct)), minPct.value + 1);
  emit("update:maxVal", Math.round(clamped) / 100);
}

function onMinInput(evt: Event) {
  setMinPct(Number((evt.target as HTMLInputElement).value));
}

function onMaxInput(evt: Event) {
  setMaxPct(Number((evt.target as HTMLInputElement).value));
}
</script>

<template>
  <div class="dual-range">
    <div class="range-labels">
      <span class="range-side">
        <span>{{ minLabel ?? t("range.initial") }}:</span>
        <span class="val-stepper mono">
          <button
            type="button"
            class="step-btn"
            :disabled="minPct <= 0"
            title="Decrease 1%"
            @click="setMinPct(minPct - 1); $emit('commit')"
          >
            −
          </button>
          <strong class="mono">{{ minPct }}%</strong>
          <button
            type="button"
            class="step-btn"
            :disabled="minPct >= maxPct - 1"
            title="Increase 1%"
            @click="setMinPct(minPct + 1); $emit('commit')"
          >
            +
          </button>
        </span>
      </span>
      <span class="range-side">
        <span>{{ maxLabel ?? t("range.max") }}:</span>
        <span class="val-stepper mono">
          <button
            type="button"
            class="step-btn"
            :disabled="maxPct <= minPct + 1"
            title="Decrease 1%"
            @click="setMaxPct(maxPct - 1); $emit('commit')"
          >
            −
          </button>
          <strong class="mono">{{ maxPct }}%</strong>
          <button
            type="button"
            class="step-btn"
            :disabled="maxPct >= 100"
            title="Increase 1%"
            @click="setMaxPct(maxPct + 1); $emit('commit')"
          >
            +
          </button>
        </span>
      </span>
    </div>
    <div class="slider-track">
      <div class="track-bg"></div>
      <div
        class="track-fill"
        :style="{ left: `${minPct}%`, width: `${Math.max(0, maxPct - minPct)}%` }"
      ></div>
      <input
        type="range"
        min="0"
        max="100"
        step="1"
        :value="minPct"
        :style="{ zIndex: minPct > 85 ? 4 : 2 }"
        class="thumb-input"
        @input="onMinInput"
        @change="$emit('commit')"
      />
      <input
        type="range"
        min="0"
        max="100"
        step="1"
        :value="maxPct"
        :style="{ zIndex: 3 }"
        class="thumb-input"
        @input="onMaxInput"
        @change="$emit('commit')"
      />
    </div>
  </div>
</template>

<style scoped>
.dual-range {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.range-labels {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  color: var(--muted);
}

.range-side {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  white-space: nowrap;
}

.range-labels strong {
  color: var(--text);
  min-width: 30px;
  text-align: center;
}

.slider-track {
  position: relative;
  height: 18px;
  display: flex;
  align-items: center;
  margin: 0 4px;
}

.track-bg {
  position: absolute;
  left: 0;
  right: 0;
  height: 4px;
  border-radius: 99px;
  background: var(--slider-track);
}

.track-fill {
  position: absolute;
  height: 4px;
  border-radius: 99px;
  background: var(--slider-fill);
  transition: background-color var(--dur-fast) var(--ease-ui);
}

.slider-track:hover .track-fill,
.slider-track:focus-within .track-fill {
  background: var(--text-2);
}

.thumb-input {
  position: absolute;
  left: 0;
  width: 100%;
  margin: 0;
  appearance: none;
  background: transparent;
  pointer-events: none;
}

.thumb-input::-webkit-slider-runnable-track {
  height: 4px;
  background: transparent;
  border: none;
  box-shadow: none;
}

.thumb-input::-webkit-slider-thumb {
  appearance: none;
  pointer-events: auto;
  width: 14px;
  height: 14px;
  margin-top: -5px;
  border-radius: 50%;
  background: var(--solid-light);
  border: 1.5px solid var(--ink-dark);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.35);
  cursor: grab;
  transition:
    transform var(--dur-fast) var(--ease-ui),
    border-color var(--dur-fast) var(--ease-ui);
}

.thumb-input::-webkit-slider-thumb:hover,
.thumb-input:focus-visible::-webkit-slider-thumb {
  transform: scale(1.1);
  border-color: var(--coral);
}

.thumb-input:active::-webkit-slider-thumb {
  cursor: grabbing;
  transform: scale(1.04);
}
</style>
