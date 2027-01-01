<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";
import { t } from "../i18n";
import { buildBipolarAreaPaths, computeTickArcMarks } from "../utils/diagramGeometry";
import ValStepper from "./ValStepper.vue";
import type {
  GyroActivationMode,
  GyroCalibrationSnapshot,
  GyroConfig,
  GyroOutput,
  GyroOutputMode,
  GyroPreset,
  GyroSpace,
} from "../types";

const horizonClipId = useId();
const rateClipId = useId();
const bankTicks = computeTickArcMarks(13, {
  cx: 0,
  cy: 0,
  innerR: 52,
  outerR: 57,
  startDeg: -150,
  sweepDeg: 120,
});

const props = defineProps<{
  gyroConfig: GyroConfig;
  gyroOut: GyroOutput;
  gyroCal: GyroCalibrationSnapshot;
  presets: GyroPreset[];
  connected: boolean;
  appliedFlashKey: string;
}>();

const emit = defineEmits<{
  (e: "sync", immediate: boolean): void;
  (e: "apply-preset", preset: GyroPreset): void;
  (e: "start-cal"): void;
  (e: "cancel-cal"): void;
  (e: "reset-cal"): void;
  (e: "simulate", pitch: number, yaw: number, roll: number): void;
  (e: "notify", msg: string, flashKey?: string): void;
}>();

const simPitch = ref(0);
const simYaw = ref(0);
const simRoll = ref(0);

// Rolling 48-sample angular rate waveform buffer (Yaw=X, Pitch=Y)
const yawTrace = ref<number[]>(Array(48).fill(0));
const pitchTrace = ref<number[]>(Array(48).fill(0));

watch(
  () => [props.gyroOut.rate_x_dps, props.gyroOut.rate_y_dps],
  ([rx, ry]) => {
    const nextX = yawTrace.value.slice(1);
    nextX.push(rx);
    yawTrace.value = nextX;

    const nextY = pitchTrace.value.slice(1);
    nextY.push(ry);
    pitchTrace.value = nextY;
  }
);

function samplesToPts(samples: number[], colorMax = 180) {
  return samples.map((v, i) => {
    const x = (i / (samples.length - 1)) * 220;
    const norm = Math.max(-1, Math.min(1, v / colorMax));
    const y = 65 - norm * 52;
    return { x, y };
  });
}

function buildWavePath(samples: number[], colorMax = 180): string {
  return samplesToPts(samples, colorMax)
    .map((pt, i) => `${i === 0 ? "M" : "L"}${pt.x.toFixed(1)},${pt.y.toFixed(1)}`)
    .join(" ");
}

const yawWavePath = computed(() => buildWavePath(yawTrace.value));
const pitchWavePath = computed(() => buildWavePath(pitchTrace.value));
const yawAreaPaths = computed(() => buildBipolarAreaPaths(samplesToPts(yawTrace.value), 65));
const pitchAreaPaths = computed(() => buildBipolarAreaPaths(samplesToPts(pitchTrace.value), 65));
const peakRateDps = computed(() =>
  Math.max(
    ...yawTrace.value.map((v) => Math.abs(v)),
    ...pitchTrace.value.map((v) => Math.abs(v))
  )
);

const showStickSection = computed(
  () => props.gyroConfig.output_mode === "stick_fusion" || props.gyroConfig.output_mode === "hybrid_ads_stick"
);
const showMouseSection = computed(
  () => props.gyroConfig.output_mode === "mouse_direct" || props.gyroConfig.output_mode === "hybrid_ads_stick"
);

function setOutputMode(mode: GyroOutputMode) {
  props.gyroConfig.output_mode = mode;
  props.gyroConfig.enabled = mode !== "off";
  emit("sync", true);
  const names: Record<GyroOutputMode, string> = {
    off: "Off",
    stick_fusion: "Stick Fusion (Virtual DS4)",
    mouse_direct: "Direct Mouse (SendInput)",
    hybrid_ads_stick: "Hybrid (Mouse Hip + AA ADS)",
  };
  emit("notify", `Gyro Mode: ${names[mode]}`);
}

function setActivation(mode: GyroActivationMode) {
  props.gyroConfig.activation = mode;
  emit("sync", true);
  emit("notify", `Gyro Activation: ${mode.replace(/_/g, " ")}`);
}

function setSpace(space: GyroSpace) {
  props.gyroConfig.space = space;
  emit("sync", true);
  emit("notify", `Gyro Space: ${space.replace("_", " ")}`);
}

function pushSim() {
  emit("simulate", simPitch.value, simYaw.value, simRoll.value);
}

function resetSim() {
  simPitch.value = 0;
  simYaw.value = 0;
  simRoll.value = 0;
  pushSim();
}

const gimbalReticle = computed(() => {
  const maxDps = 160;
  const x = Math.max(-1, Math.min(1, props.gyroOut.rate_x_dps / maxDps)) * 42;
  const y = Math.max(-1, Math.min(1, -props.gyroOut.rate_y_dps / maxDps)) * 42;
  return { x, y };
});

const routeLabel = computed(() => {
  if (!props.gyroConfig.enabled || props.gyroConfig.output_mode === "off") return "Off";
  if (!props.gyroOut.active) return `Armed (${props.gyroConfig.activation.replace(/_/g, " ")})`;
  if (props.gyroOut.route_mode === "mouse_direct") return "Active · OS Mouse";
  return "Active · Stick Fusion";
});
</script>

<template>
  <div class="bench-workspace">
    <!-- LEFT CONTROL STRIP -->
    <section class="strip">
      <div class="strip-block">
        <div class="card-title">
          <span>Output Engine</span>
          <span class="field-val" :style="{ color: gyroOut.active ? 'var(--ok)' : 'var(--muted)' }">
            {{ routeLabel }}
          </span>
        </div>
        <div class="seg-group" style="grid-template-columns: repeat(4, minmax(0, 1fr))">
          <button
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: !gyroConfig.enabled || gyroConfig.output_mode === 'off' }"
            @click="setOutputMode('off')"
          >
            Off
          </button>
          <button
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: gyroConfig.enabled && gyroConfig.output_mode === 'stick_fusion' }"
            @click="setOutputMode('stick_fusion')"
          >
            Stick AA
          </button>
          <button
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: gyroConfig.enabled && gyroConfig.output_mode === 'mouse_direct' }"
            @click="setOutputMode('mouse_direct')"
          >
            Mouse
          </button>
          <button
            class="seg-btn"
            style="padding: 5px 4px; font-size: 11px"
            :class="{ active: gyroConfig.enabled && gyroConfig.output_mode === 'hybrid_ads_stick' }"
            @click="setOutputMode('hybrid_ads_stick')"
          >
            Hybrid
          </button>
        </div>
        <div
          v-if="gyroConfig.enabled && gyroConfig.output_mode === 'mouse_direct' && gyroConfig.activation === 'always'"
          class="caution-note"
        >
          Apex PC: OS Mouse bersamaan stick menonaktifkan Aim Assist. Gunakan While ADS atau Hybrid untuk AA lock.
        </div>
      </div>

      <div class="strip-block">
        <div class="card-title">
          <span>Activation &amp; Space</span>
          <span class="field-val">{{ gyroConfig.space === "player_space" ? "Gravity World" : gyroConfig.space }}</span>
        </div>
        <div class="seg-group" style="grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 3px">
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.activation === 'always' }"
            @click="setActivation('always')"
          >
            Always
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.activation === 'while_ads' }"
            @click="setActivation('while_ads')"
          >
            While ADS
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.activation === 'while_firing' }"
            @click="setActivation('while_firing')"
          >
            While Fire
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.activation === 'ads_or_firing' }"
            @click="setActivation('ads_or_firing')"
          >
            ADS / Fire
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.activation === 'ads_and_firing' }"
            @click="setActivation('ads_and_firing')"
          >
            ADS+Fire
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.activation === 'touchpad_hold' }"
            @click="setActivation('touchpad_hold')"
          >
            Touchpad
          </button>
        </div>

        <div class="seg-group" style="grid-template-columns: repeat(3, minmax(0, 1fr)); margin-top: 2px">
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.space === 'player_space' }"
            @click="setSpace('player_space')"
          >
            Player Space
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.space === 'local_yaw' }"
            @click="setSpace('local_yaw')"
          >
            Local Yaw
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 10.5px"
            :class="{ active: gyroConfig.space === 'local_roll' }"
            @click="setSpace('local_roll')"
          >
            Roll Twist
          </button>
        </div>
      </div>

      <div class="strip-block">
        <div class="card-title">
          <span>Sensitivity &amp; Zero-Lag Filter</span>
          <div style="display: flex; gap: 10px; font-size: 11px">
            <label class="checkbox-row">
              <input type="checkbox" v-model="gyroConfig.invert_x" @change="emit('sync', true)" />
              <span>Inv X</span>
            </label>
            <label class="checkbox-row">
              <input type="checkbox" v-model="gyroConfig.invert_y" @change="emit('sync', true)" />
              <span>Inv Y</span>
            </label>
          </div>
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Horizontal Sens (X)</span>
            <ValStepper
              :model-value="gyroConfig.sens_x"
              :min="0.1"
              :max="8.0"
              :step="0.05"
              :display="`${gyroConfig.sens_x.toFixed(2)}×`"
              @update:model-value="(v) => { gyroConfig.sens_x = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.10"
            max="8.00"
            step="0.05"
            v-model.number="gyroConfig.sens_x"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Vertical Sens (Y)</span>
            <ValStepper
              :model-value="gyroConfig.sens_y"
              :min="0.1"
              :max="8.0"
              :step="0.05"
              :display="`${gyroConfig.sens_y.toFixed(2)}×`"
              @update:model-value="(v) => { gyroConfig.sens_y = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.10"
            max="8.00"
            step="0.05"
            v-model.number="gyroConfig.sens_y"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Anti-Tremor Tightening</span>
            <ValStepper
              :model-value="gyroConfig.tightening_dps"
              :min="0.0"
              :max="5.0"
              :step="0.1"
              :display="`${gyroConfig.tightening_dps.toFixed(1)} °/s`"
              @update:model-value="(v) => { gyroConfig.tightening_dps = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.0"
            max="5.0"
            step="0.1"
            v-model.number="gyroConfig.tightening_dps"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Smoothing (0ms = Raw Zero-Lag)</span>
            <ValStepper
              :model-value="gyroConfig.smoothing_ms"
              :min="0.0"
              :max="12.0"
              :step="0.5"
              :display="gyroConfig.smoothing_ms <= 0.05 ? '0.0 ms (Raw)' : `${gyroConfig.smoothing_ms.toFixed(1)} ms`"
              @update:model-value="(v) => { gyroConfig.smoothing_ms = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.0"
            max="12.0"
            step="0.5"
            v-model.number="gyroConfig.smoothing_ms"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Flick Acceleration Gain</span>
            <ValStepper
              :model-value="gyroConfig.accel_curve"
              :min="0.0"
              :max="2.0"
              :step="0.05"
              :display="`${Math.round(gyroConfig.accel_curve * 100)}%`"
              @update:model-value="(v) => { gyroConfig.accel_curve = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.0"
            max="2.0"
            step="0.05"
            v-model.number="gyroConfig.accel_curve"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>
      </div>

      <!-- SYSTEM 1: VIRTUAL DS4 STICK FUSION TUNING -->
      <div class="strip-block" v-if="showStickSection">
        <div class="card-title">
          <span>Stick Fusion (Virtual DS4)</span>
          <span class="field-val" style="color: var(--ice)">AA Preserved</span>
        </div>
        <div class="field">
          <div class="field-row">
            <span class="field-label">Full-Deflect Rate (100%)</span>
            <ValStepper
              :model-value="gyroConfig.stick_max_dps"
              :min="30"
              :max="400"
              :step="5"
              :display="`${Math.round(gyroConfig.stick_max_dps)} °/s`"
              @update:model-value="(v) => { gyroConfig.stick_max_dps = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="30"
            max="400"
            step="5"
            v-model.number="gyroConfig.stick_max_dps"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Radial Anti-DZ Floor</span>
            <ValStepper
              :model-value="Math.round(gyroConfig.stick_anti_deadzone * 100)"
              :min="0"
              :max="25"
              :step="1"
              :display="`${Math.round(gyroConfig.stick_anti_deadzone * 100)}%`"
              @update:model-value="(v) => { gyroConfig.stick_anti_deadzone = v / 100; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0"
            max="25"
            step="1"
            :value="Math.round(gyroConfig.stick_anti_deadzone * 100)"
            @input="gyroConfig.stick_anti_deadzone = Number(($event.target as HTMLInputElement).value) / 100; emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Stick Curve Power</span>
            <ValStepper
              :model-value="gyroConfig.stick_curve_power"
              :min="0.5"
              :max="1.5"
              :step="0.05"
              :display="gyroConfig.stick_curve_power.toFixed(2)"
              @update:model-value="(v) => { gyroConfig.stick_curve_power = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.50"
            max="1.50"
            step="0.05"
            v-model.number="gyroConfig.stick_curve_power"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="seg-group">
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 11px"
            :class="{ active: gyroConfig.stick_blend_mode === 'additive' }"
            @click="gyroConfig.stick_blend_mode = 'additive'; emit('sync', true); emit('notify', 'Blend: Additive Stick + Gyro')"
          >
            Additive Blend
          </button>
          <button
            class="seg-btn"
            style="padding: 4px; font-size: 11px"
            :class="{ active: gyroConfig.stick_blend_mode === 'max_priority' }"
            @click="gyroConfig.stick_blend_mode = 'max_priority'; emit('sync', true); emit('notify', 'Blend: Max Priority')"
          >
            Max Priority
          </button>
        </div>
      </div>

      <!-- SYSTEM 2: PC HARDWARE SENDINPUT MOUSE TUNING -->
      <div class="strip-block" v-if="showMouseSection">
        <div class="card-title">
          <span>PC Hardware Mouse (SendInput)</span>
          <span class="field-val" style="color: var(--coral)">Sub-Pixel</span>
        </div>
        <div class="field">
          <div class="field-row">
            <span class="field-label">Raw Counts / Deg</span>
            <ValStepper
              :model-value="gyroConfig.mouse_counts_per_deg"
              :min="1.0"
              :max="50.0"
              :step="0.5"
              :display="`${gyroConfig.mouse_counts_per_deg.toFixed(1)} ct/°`"
              @update:model-value="(v) => { gyroConfig.mouse_counts_per_deg = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="1.0"
            max="50.0"
            step="0.5"
            v-model.number="gyroConfig.mouse_counts_per_deg"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">ADS FOV Scale</span>
            <ValStepper
              :model-value="gyroConfig.mouse_fov_scale"
              :min="0.3"
              :max="1.5"
              :step="0.05"
              :display="`${Math.round(gyroConfig.mouse_fov_scale * 100)}%`"
              @update:model-value="(v) => { gyroConfig.mouse_fov_scale = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="0.30"
            max="1.50"
            step="0.05"
            v-model.number="gyroConfig.mouse_fov_scale"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>
      </div>

      <!-- STILL BIAS CALIBRATION -->
      <div class="strip-block">
        <div class="card-title">
          <span>Board IMU Calibration</span>
          <label class="checkbox-row" style="font-size: 11px">
            <input type="checkbox" v-model="gyroConfig.auto_bias_drift" @change="emit('sync', true)" />
            <span>Auto Drift</span>
          </label>
        </div>
        <div class="field-row" style="font-size: 11px">
          <span class="field-label">
            Bias {{ gyroConfig.calibration.calibrated ? "Locked" : "Factory" }} · RMS {{ gyroConfig.calibration.noise_rms_dps.toFixed(2) }}°/s
          </span>
          <span class="field-val" style="color: var(--ice)">
            {{ gyroOut.bias_dps.map((v) => v.toFixed(2)).join(", ") }}
          </span>
        </div>
        <div style="display: flex; gap: 6px; margin-top: 2px">
          <button
            v-if="!gyroCal.active"
            class="btn btn-primary"
            style="flex: 1"
            :class="{ 'just-applied': appliedFlashKey === 'gyro-cal' }"
            @click="emit('start-cal')"
          >
            {{ appliedFlashKey === "gyro-cal" ? "✓ Calibrated Still" : "Calibrate Still (Keep Desk Flat)" }}
          </button>
          <button v-else class="btn" style="flex: 1" @click="emit('cancel-cal')">
            Sampling {{ Math.round(gyroCal.progress * 100) }}% — Cancel
          </button>
          <button
            class="btn"
            :class="{ 'just-applied': appliedFlashKey === 'gyro-reset' }"
            @click="emit('reset-cal')"
          >
            Reset
          </button>
        </div>
      </div>
    </section>

    <!-- RIGHT OLED INSTRUMENT STAGE -->
    <section class="oled-stage">
      <div class="card-title">
        <span>DualSense 6-Axis IMU Monitor &amp; Attitude Scope</span>
        <span class="brand-sub">
          {{ connected ? `Synced 3 MHz Crystal (${gyroOut.sample_dt_ms.toFixed(2)} ms/step)` : "Simulator Preview (SendInput Disarmed)" }}
        </span>
      </div>

      <div class="dual-scopes">
        <!-- GIMBAL ATTITUDE & AIM DEFLECTION -->
        <div class="scope-box">
          <div class="scope-head">
            <span>Horizon &amp; Aim Vector</span>
            <span class="mono" style="color: var(--ice); white-space: nowrap">
              P {{ gyroOut.tilt_pitch_deg.toFixed(1) }}° · R {{ gyroOut.tilt_roll_deg.toFixed(1) }}°
            </span>
          </div>
          <svg viewBox="-64 -64 128 128" width="248" height="248" class="gimbal-svg">
            <defs>
              <clipPath :id="horizonClipId">
                <circle cx="0" cy="0" r="54" />
              </clipPath>
            </defs>

            <circle cx="0" cy="0" r="56" fill="var(--scope-dish)" stroke="var(--scope-ring)" stroke-width="1.1" />
            <circle cx="0" cy="0" r="32" fill="none" stroke="var(--scope-grid)" stroke-dasharray="2,2" stroke-width="1" />
            <line
              v-for="tk in bankTicks"
              :key="'bk' + tk.index"
              :x1="tk.x1"
              :y1="tk.y1"
              :x2="tk.x2"
              :y2="tk.y2"
              :stroke="tk.index === 6 ? 'var(--coral)' : 'var(--scope-dash)'"
              :stroke-width="tk.index % 3 === 0 ? 1.4 : 0.9"
            />
            <line x1="-54" y1="0" x2="54" y2="0" stroke="var(--scope-dash)" stroke-width="0.8" />
            <line x1="0" y1="-54" x2="0" y2="54" stroke="var(--scope-dash)" stroke-width="0.8" />

            <!-- Clipped Accel Horizon Ladder -->
            <g :clip-path="`url(#${horizonClipId})`">
              <g
                :transform="`translate(0, ${Math.max(-28, Math.min(28, gyroOut.tilt_pitch_deg * 0.45))}) rotate(${Math.max(-45, Math.min(45, -gyroOut.tilt_roll_deg))})`"
              >
                <line x1="-52" y1="0" x2="52" y2="0" stroke="var(--ice)" stroke-width="1.6" stroke-opacity="0.78" />
                <line x1="-18" y1="-16" x2="18" y2="-16" stroke="var(--ice)" stroke-width="1" stroke-opacity="0.45" stroke-dasharray="3 3" />
                <line x1="-18" y1="16" x2="18" y2="16" stroke="var(--ice)" stroke-width="1" stroke-opacity="0.45" stroke-dasharray="3 3" />
                <line x1="-10" y1="-4" x2="-10" y2="4" stroke="var(--ice)" stroke-width="1.2" stroke-opacity="0.75" />
                <line x1="10" y1="-4" x2="10" y2="4" stroke="var(--ice)" stroke-width="1.2" stroke-opacity="0.75" />
              </g>
            </g>

            <!-- Injected Aim Velocity Vector + Halo -->
            <line
              x1="0"
              y1="0"
              :x2="gimbalReticle.x"
              :y2="gimbalReticle.y"
              :stroke="gyroOut.active ? 'var(--coral)' : 'var(--muted)'"
              stroke-width="1.8"
            />
            <circle
              :cx="gimbalReticle.x"
              :cy="gimbalReticle.y"
              r="7.5"
              :fill="gyroOut.active ? 'var(--coral)' : 'var(--muted)'"
              fill-opacity="0.18"
            />
            <circle
              :cx="gimbalReticle.x"
              :cy="gimbalReticle.y"
              r="3.8"
              :fill="gyroOut.active ? 'var(--coral)' : 'var(--muted)'"
              stroke="var(--scope-bg)"
              stroke-width="1.1"
            />
          </svg>
        </div>

        <!-- LIVE ANGULAR RATE WAVEFORM + SIMULATOR -->
        <div class="scope-box">
          <div class="scope-head">
            <span>{{ t("gyro.rateTraceTitle") }}</span>
            <span class="mono" style="font-size: 11px; white-space: nowrap">
              <span style="color: var(--coral)">● Yaw</span> ·
              <span style="color: var(--ice)">● Pitch</span>
            </span>
          </div>
          <svg viewBox="0 0 220 130" class="wave-svg">
            <defs>
              <clipPath :id="rateClipId">
                <rect x="0" y="0" width="220" height="130" rx="4" />
              </clipPath>
            </defs>
            <g :clip-path="`url(#${rateClipId})`">
              <line v-for="tFrac in [0.25, 0.5, 0.75]" :key="'gt' + tFrac" :x1="220 * tFrac" y1="0" :x2="220 * tFrac" y2="130" stroke="var(--scope-grid)" stroke-opacity="0.4" />
              <line x1="0" y1="65" x2="220" y2="65" stroke="var(--scope-dash)" stroke-width="0.9" />
              <line x1="0" y1="30" x2="220" y2="30" stroke="var(--scope-grid)" stroke-width="0.8" stroke-dasharray="2 3" />
              <line x1="0" y1="100" x2="220" y2="100" stroke="var(--scope-grid)" stroke-width="0.8" stroke-dasharray="2 3" />

              <path v-if="pitchAreaPaths.posPath" :d="pitchAreaPaths.posPath" fill="var(--ice)" fill-opacity="0.14" />
              <path v-if="pitchAreaPaths.negPath" :d="pitchAreaPaths.negPath" fill="var(--ice)" fill-opacity="0.14" />
              <path v-if="yawAreaPaths.posPath" :d="yawAreaPaths.posPath" fill="var(--coral)" fill-opacity="0.16" />
              <path v-if="yawAreaPaths.negPath" :d="yawAreaPaths.negPath" fill="var(--coral)" fill-opacity="0.16" />

              <path :d="pitchWavePath" fill="none" stroke="var(--ice)" stroke-width="1.6" stroke-linejoin="round" />
              <path :d="yawWavePath" fill="none" stroke="var(--coral)" stroke-width="1.9" stroke-linejoin="round" />
            </g>
            <text x="5" y="33" fill="var(--muted)" font-size="7.5" class="mono">+90</text>
            <text x="5" y="63" fill="var(--scope-ink)" font-size="7.5" class="mono">0°/s</text>
            <text x="5" y="106" fill="var(--muted)" font-size="7.5" class="mono">-90</text>
            <rect x="148" y="6" width="66" height="14" rx="3" fill="var(--scope-bg)" fill-opacity="0.88" stroke="var(--scope-grid)" />
            <text x="181" y="15.5" fill="var(--scope-ink)" font-size="7.6" text-anchor="middle" class="mono">
              PK {{ Math.round(peakRateDps) }}°/s
            </text>
          </svg>

          <div v-if="!connected" class="sim-controls">
            <div class="field-row" style="font-size: 11px">
              <span class="field-label">Sim Test (°/s): Yaw {{ simYaw }} · Pitch {{ simPitch }}</span>
              <button class="btn" style="padding: 2px 8px; font-size: 10.5px" @click="resetSim">Center</button>
            </div>
            <div class="sim-sliders">
              <input
                type="range"
                min="-180"
                max="180"
                step="1"
                v-model.number="simYaw"
                title="Simulated Yaw deg/s"
                @input="pushSim"
              />
              <input
                type="range"
                min="-180"
                max="180"
                step="1"
                v-model.number="simPitch"
                title="Simulated Pitch deg/s"
                @input="pushSim"
              />
            </div>
          </div>
        </div>
      </div>

      <div class="telemetry-strip">
        <div class="tel-cell">
          <span class="tel-k">IMU Step Clock</span>
          <span class="tel-v">{{ gyroOut.sample_dt_ms.toFixed(2) }} ms</span>
        </div>
        <div class="tel-cell">
          <span class="tel-k">Board Gyro P/Y/R (°/s)</span>
          <span class="tel-v">
            {{ gyroOut.gyro_dps[0].toFixed(1) }}, {{ gyroOut.gyro_dps[1].toFixed(1) }}, {{ gyroOut.gyro_dps[2].toFixed(1) }}
          </span>
        </div>
        <div class="tel-cell">
          <span class="tel-k">Stick Fusion Δ</span>
          <span class="tel-v" style="color: var(--ice)">
            {{ (gyroOut.stick_dx * 100).toFixed(1) }}%, {{ (gyroOut.stick_dy * 100).toFixed(1) }}%
          </span>
        </div>
        <div class="tel-cell">
          <span class="tel-k">PC Mouse Emit</span>
          <span class="tel-v" style="color: var(--coral)">
            {{ gyroOut.mouse_dx }}, {{ gyroOut.mouse_dy }} px
          </span>
        </div>
      </div>

      <div class="preset-bar">
        <span class="field-label" style="font-weight: 600">Gyro FPS Presets</span>
        <div class="preset-chips">
          <button
            v-for="p in presets"
            :key="p.id"
            class="btn"
            :title="p.description"
            :class="{
              'btn-primary':
                gyroConfig.enabled &&
                gyroConfig.output_mode === p.config.output_mode &&
                Math.abs(gyroConfig.sens_x - p.config.sens_x) < 0.02,
              'just-applied': appliedFlashKey === `gyro-preset:${p.id}`,
            }"
            @click="emit('apply-preset', p)"
          >
            {{ appliedFlashKey === `gyro-preset:${p.id}` ? `✓ ${p.name}` : p.name }}
          </button>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.scope-box {
  background: var(--scope-bg);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  min-width: 0;
}

.scope-head {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 11.5px;
  color: var(--muted);
}

.gimbal-svg {
  max-width: 248px;
  width: 100%;
  height: auto;
  display: block;
}

.wave-svg {
  width: 100%;
  min-height: 155px;
  max-height: 190px;
  background: var(--scope-dish);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
}

.sim-controls {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-top: 6px;
  border-top: 1px solid var(--line);
}

.sim-sliders {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}
</style>
