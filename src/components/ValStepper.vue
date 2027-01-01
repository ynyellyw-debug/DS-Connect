<script setup lang="ts">
import { computed } from "vue";
import { t } from "../i18n";

const props = withDefaults(
  defineProps<{
    modelValue: number;
    min: number;
    max: number;
    step?: number;
    display?: string;
    disabled?: boolean;
  }>(),
  {
    step: 1,
    display: undefined,
    disabled: false,
  }
);

const emit = defineEmits<{
  (e: "update:modelValue", val: number): void;
  (e: "commit"): void;
}>();

const stepDecimals = computed(() => {
  const s = String(props.step);
  const dot = s.indexOf(".");
  return dot === -1 ? 0 : s.length - dot - 1;
});

function nudge(dir: -1 | 1) {
  if (props.disabled) return;
  const factor = Math.pow(10, stepDecimals.value);
  const raw = props.modelValue + dir * props.step;
  const rounded = Math.round(raw * factor) / factor;
  const clamped = Math.min(props.max, Math.max(props.min, rounded));
  if (Math.abs(clamped - props.modelValue) < 1e-9) return;
  emit("update:modelValue", clamped);
  emit("commit");
}

const atMin = computed(() => props.modelValue <= props.min + 1e-9);
const atMax = computed(() => props.modelValue >= props.max - 1e-9);
</script>

<template>
  <span class="val-stepper mono" :class="{ disabled }">
    <button
      type="button"
      class="step-btn"
      :disabled="disabled || atMin"
      :title="t('step.dec')"
      :aria-label="t('step.dec')"
      @click="nudge(-1)"
    >
      −
    </button>
    <span v-if="display !== undefined" class="step-val">{{ display }}</span>
    <slot v-else />
    <button
      type="button"
      class="step-btn"
      :disabled="disabled || atMax"
      :title="t('step.inc')"
      :aria-label="t('step.inc')"
      @click="nudge(1)"
    >
      +
    </button>
  </span>
</template>
