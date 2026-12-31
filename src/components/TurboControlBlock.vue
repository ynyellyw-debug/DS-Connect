<script setup lang="ts">
import { computed } from "vue";
import ValStepper from "./ValStepper.vue";

export interface TurboControlTarget {
  turbo_enabled?: boolean;
  turbo_rate_hz?: number;
  turbo_duty_pct?: number;
  continuous_trigger?: boolean;
}

const props = withDefaults(
  defineProps<{
    cfg: TurboControlTarget;
    embedded?: boolean;
  }>(),
  {
    embedded: false,
  }
);

const emit = defineEmits<{
  (e: "sync", immediate: boolean): void;
}>();

function onTurboEnabledChange(checked: boolean) {
  props.cfg.turbo_enabled = checked;
  if (checked && (props.cfg.turbo_rate_hz ?? 0) < 1) {
    props.cfg.turbo_rate_hz = 20;
  }
  emit("sync", true);
}

function onTurboRateChange(hz: number, immediate: boolean) {
  const clamped = Math.max(0, Math.min(30, Math.round(hz)));
  if (clamped <= 0) {
    props.cfg.turbo_enabled = false;
  } else {
    props.cfg.turbo_enabled = true;
    props.cfg.turbo_rate_hz = clamped;
  }
  emit("sync", immediate);
}

const pulseCycleDesc = computed(() => {
  if (!props.cfg.turbo_enabled) return "Off";
  const hz = Math.max(1, Math.min(30, props.cfg.turbo_rate_hz ?? 20));
  const period = 1000 / hz;
  const duty = Math.max(25, Math.min(75, props.cfg.turbo_duty_pct ?? 50)) / 100;
  const onMs = Math.max(8, Math.min(period - 8, period * duty));
  const offMs = period - onMs;
  return `${onMs.toFixed(1)} ms On · ${offMs.toFixed(1)} ms Off`;
});
</script>

<template>
  <div class="turbo-section" :class="{ embedded }">
    <div class="card-title">
      <span>Turbo Rapid-Fire (Semi-Auto → Auto)</span>
      <span class="field-val" :style="{ color: cfg.turbo_enabled ? 'var(--coral)' : 'var(--muted)' }">
        {{ cfg.turbo_enabled ? `${Math.round(cfg.turbo_rate_hz ?? 20)} Hz` : "Off" }}
      </span>
    </div>

    <div class="turbo-checks">
      <label class="checkbox-row">
        <input
          type="checkbox"
          :checked="!!cfg.turbo_enabled"
          @change="onTurboEnabledChange(($event.target as HTMLInputElement).checked)"
        />
        <span>Aktifkan Turbo Rapid-Fire</span>
      </label>
      <label class="checkbox-row" v-if="cfg.turbo_enabled">
        <input
          type="checkbox"
          :checked="!!cfg.continuous_trigger"
          @change="cfg.continuous_trigger = ($event.target as HTMLInputElement).checked; emit('sync', true)"
        />
        <span>Continuous Trigger (1-Tap Lock)</span>
      </label>
    </div>

    <div class="field">
      <div class="field-row">
        <span class="field-label">Turbo Rate (Off – 30 Hz GameSir)</span>
        <ValStepper
          :model-value="cfg.turbo_enabled ? Math.round(cfg.turbo_rate_hz ?? 20) : 0"
          :min="0"
          :max="30"
          :step="1"
          :display="cfg.turbo_enabled ? `${Math.round(cfg.turbo_rate_hz ?? 20)} Hz` : 'Off'"
          @update:model-value="(v) => onTurboRateChange(v, false)"
          @commit="emit('sync', true)"
        />
      </div>
      <input
        type="range"
        min="0"
        max="30"
        step="1"
        :value="cfg.turbo_enabled ? Math.round(cfg.turbo_rate_hz ?? 20) : 0"
        @input="onTurboRateChange(Number(($event.target as HTMLInputElement).value), false)"
        @change="emit('sync', true)"
      />
    </div>

    <div v-if="cfg.turbo_enabled" class="field">
      <div class="field-row">
        <span class="field-label">Pulse Duty Cycle ({{ pulseCycleDesc }})</span>
        <ValStepper
          :model-value="Math.round(cfg.turbo_duty_pct ?? 50)"
          :min="25"
          :max="75"
          :step="1"
          :display="`${Math.round(cfg.turbo_duty_pct ?? 50)}%`"
          @update:model-value="(v) => { cfg.turbo_duty_pct = v; emit('sync', false); }"
          @commit="emit('sync', true)"
        />
      </div>
      <input
        type="range"
        min="25"
        max="75"
        step="1"
        :value="Math.round(cfg.turbo_duty_pct ?? 50)"
        @input="cfg.turbo_duty_pct = Number(($event.target as HTMLInputElement).value); emit('sync', false)"
        @change="emit('sync', true)"
      />
    </div>

    <div class="brand-sub">
      Mengubah tembakan semi-auto menjadi burst/auto hingga 30 klik/detik (CoD Black Ops, Delta Force, Fortnite). Di Apex Legends, rate senjata semi-auto tetap dibatasi server game.
    </div>
  </div>
</template>

<style scoped>
.turbo-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-top: 10px;
  margin-top: 2px;
  border-top: 1px solid var(--line);
}

.turbo-section.embedded {
  padding-top: 0;
  margin-top: 0;
  border-top: none;
}

.turbo-checks {
  display: flex;
  gap: 16px;
  flex-wrap: wrap;
}
</style>
