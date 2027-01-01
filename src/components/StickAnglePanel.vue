<script setup lang="ts">
import { computed, ref } from "vue";
import { t } from "../i18n";
import { buildDeadzoneWedgePath, computeTickArcMarks } from "../utils/diagramGeometry";
import ValStepper from "./ValStepper.vue";
import type { AngleCorrectionConfig, StickOutput } from "../types";

const props = defineProps<{
  sideLabel: string;
  angleConfig: AngleCorrectionConfig;
  output: StickOutput;
  interactive: boolean;
}>();

const emit = defineEmits<{
  (e: "sync", immediate: boolean): void;
  (e: "reset"): void;
  (e: "simulate", rawX: number, rawY: number): void;
  (e: "resetSim"): void;
}>();

const WHEEL_LABELS = [
  { idx: 0, deg: 0, name: "Up (0°)", cls: "pos-0" },
  { idx: 1, deg: 45, name: "Up-Right (45°)", cls: "pos-45" },
  { idx: 2, deg: 90, name: "Right (90°)", cls: "pos-90" },
  { idx: 3, deg: 135, name: "Down-Right (135°)", cls: "pos-135" },
  { idx: 4, deg: 180, name: "Down (180°)", cls: "pos-180" },
  { idx: 5, deg: 225, name: "Down-Left (225°)", cls: "pos-225" },
  { idx: 6, deg: 270, name: "Left (270°)", cls: "pos-270" },
  { idx: 7, deg: 315, name: "Up-Left (315°)", cls: "pos-315" },
];

function wrap360(deg: number): number {
  return ((deg % 360) + 360) % 360;
}

function wrapSigned(deg: number): number {
  return ((((deg + 180) % 360) + 360) % 360) - 180;
}

function wheelOffsetDeg(idx: number): number {
  const row = props.angleConfig.basic_map[idx];
  if (!row) return 0;
  return Number(wrapSigned(row.output - row.input).toFixed(2));
}

function setWheelOffset(idx: number, offsetVal: number) {
  const row = props.angleConfig.basic_map[idx];
  if (!row || Number.isNaN(offsetVal)) return;
  const clamped = Math.max(-45, Math.min(45, offsetVal));
  row.output = Number(wrap360(row.input + clamped).toFixed(2));
  row.enabled = true;
  props.angleConfig.enabled = true;
  emit("sync", true);
}

// --- 8-Point Compass Calibration Wizard ---
const calStep = ref<number | null>(null);

function startCalibration() {
  calStep.value = 0;
}

function cancelCalibration() {
  calStep.value = null;
}

function captureCalibrationStep() {
  if (calStep.value === null) return;
  const step = calStep.value;
  const targetDeg = step * 45;
  const measuredDeg = props.output.r_raw > 0.25 ? props.output.raw_angle_deg : targetDeg;
  const row = props.angleConfig.basic_map[step];
  if (row) {
    row.input = Number(measuredDeg.toFixed(2));
    row.output = targetDeg;
    row.enabled = true;
  }
  props.angleConfig.enabled = true;
  if (step >= 7) {
    calStep.value = null;
    emit("sync", true);
  } else {
    calStep.value = step + 1;
    emit("sync", false);
  }
}

function skipCalibrationStep() {
  if (calStep.value === null) return;
  if (calStep.value >= 7) {
    calStep.value = null;
    emit("sync", true);
  } else {
    calStep.value += 1;
  }
}

// --- Interactive Compass SVG (click/drag to preview when no physical DS5) ---
const compassRef = ref<SVGSVGElement | null>(null);
const draggingCompass = ref(false);
const S = 180;
const C = S / 2;
const R = 72;

function pointerToSim(evt: PointerEvent) {
  if (!props.interactive || !compassRef.value) return;
  const rect = compassRef.value.getBoundingClientRect();
  const px = ((evt.clientX - rect.left) / rect.width) * S;
  const py = ((evt.clientY - rect.top) / rect.height) * S;
  const nx = Math.max(-1, Math.min(1, (px - C) / R));
  const ny = Math.max(-1, Math.min(1, (py - C) / R));
  const rx = Math.round(nx < 0 ? 128 + nx * 128 : 128 + nx * 127);
  const ry = Math.round(ny < 0 ? 128 + ny * 128 : 128 + ny * 127);
  emit("simulate", rx, ry);
}

function onCompassDown(evt: PointerEvent) {
  if (!props.interactive) return;
  draggingCompass.value = true;
  (evt.target as Element).setPointerCapture(evt.pointerId);
  pointerToSim(evt);
}

function onCompassMove(evt: PointerEvent) {
  if (!draggingCompass.value) return;
  pointerToSim(evt);
}

function onCompassUp() {
  if (!draggingCompass.value) return;
  draggingCompass.value = false;
  emit("resetSim");
}

const rawCoord16 = computed(() => ({
  x: Math.round(32768 + props.output.raw_norm_x * 32767),
  y: Math.round(32768 + props.output.raw_norm_y * 32767),
}));

const outDot = computed(() => {
  const rad = (props.output.out_angle_deg * Math.PI) / 180;
  const mag = Math.min(1, props.output.r_raw);
  return {
    x: C + mag * R * Math.sin(rad),
    y: C - mag * R * Math.cos(rad),
  };
});

const rawDot = computed(() => ({
  x: C + Math.max(-1, Math.min(1, props.output.raw_norm_x)) * R,
  y: C + Math.max(-1, Math.min(1, props.output.raw_norm_y)) * R,
}));

const compassRimTicks = computeTickArcMarks(24, {
  cx: C,
  cy: C,
  innerR: R - 5,
  outerR: R,
  startDeg: -90,
  sweepDeg: 345,
});

const snapWedgePaths = computed(() => {
  if (!props.angleConfig.enabled || props.angleConfig.angle_snap === "off") return [];
  const half = Math.max(0.5, Math.min(20, props.angleConfig.snap_width));
  const axes =
    props.angleConfig.angle_snap === "cardinal"
      ? [0, 90, 180, 270]
      : [0, 45, 90, 135, 180, 225, 270, 315];
  return axes.map((deg) => ({
    deg,
    d: buildDeadzoneWedgePath(C, C, 10, R, deg, half),
  }));
});

const offsetGuideEnd = computed(() => {
  const rad = (props.angleConfig.angle_offset * Math.PI) / 180;
  return {
    x: C + R * Math.sin(rad),
    y: C - R * Math.cos(rad),
  };
});

function clampDeg(val: number, min = 0, max = 359.99): number {
  if (Number.isNaN(val)) return 0;
  return Math.max(min, Math.min(max, Number(val.toFixed(2))));
}
</script>

<template>
  <div class="angle-workspace">
    <!-- TOP CARD: COMPASS WHEEL + GLOBAL OFFSET + ANGLE SNAP -->
    <div class="angle-box">
      <div class="angle-head">
        <div class="angle-title-row">
          <span class="card-title" style="margin: 0">{{ sideLabel }} · Angle Correction</span>
          <label class="checkbox-row" style="font-size: 11px; color: var(--muted)">
            <input type="checkbox" v-model="angleConfig.enabled" @change="emit('sync', true)" />
            <span>Active</span>
          </label>
        </div>
        <button class="btn btn-sm" @click="emit('reset')">Reset</button>
      </div>

      <div class="angle-top-grid">
        <!-- Left: 8-Direction Compass Wheel + Readout + Calibration -->
        <div class="compass-col">
          <div class="wheel-stage">
            <!-- Compass SVG -->
            <svg
              ref="compassRef"
              :viewBox="`0 0 ${S} ${S}`"
              class="wheel-svg"
              :style="{ cursor: interactive ? 'crosshair' : 'default' }"
              @pointerdown="onCompassDown"
              @pointermove="onCompassMove"
              @pointerup="onCompassUp"
              @pointercancel="onCompassUp"
            >
              <circle :cx="C" :cy="C" :r="R" fill="var(--scope-bg)" stroke="var(--scope-ring)" stroke-width="1.2" />
              <circle :cx="C" :cy="C" :r="R * 0.5" fill="none" stroke="var(--scope-grid)" stroke-dasharray="2 3" />

              <!-- Snap Deadzone Wedge Petals -->
              <path
                v-for="w in snapWedgePaths"
                :key="'sw' + w.deg"
                :d="w.d"
                fill="var(--ice)"
                fill-opacity="0.16"
                stroke="var(--ice-border)"
                stroke-width="0.8"
              />

              <!-- 15-Degree Perimeter Tick Ring -->
              <line
                v-for="tk in compassRimTicks"
                :key="'atk' + tk.index"
                :x1="tk.x1"
                :y1="tk.y1"
                :x2="tk.x2"
                :y2="tk.y2"
                :stroke="tk.index % 6 === 0 ? 'var(--scope-dash)' : 'var(--scope-grid)'"
                :stroke-width="tk.index % 3 === 0 ? 1.2 : 0.7"
              />

              <line :x1="C - R" :y1="C" :x2="C + R" :y2="C" stroke="var(--scope-grid)" />
              <line :x1="C" :y1="C - R" :x2="C" :y2="C + R" stroke="var(--scope-grid)" />
              <line
                :x1="C - R * 0.707"
                :y1="C - R * 0.707"
                :x2="C + R * 0.707"
                :y2="C + R * 0.707"
                stroke="var(--scope-grid)"
                stroke-dasharray="3 3"
              />
              <line
                :x1="C - R * 0.707"
                :y1="C + R * 0.707"
                :x2="C + R * 0.707"
                :y2="C - R * 0.707"
                stroke="var(--scope-grid)"
                stroke-dasharray="3 3"
              />

              <!-- Global Rotation Offset Indicator -->
              <line
                v-if="angleConfig.enabled && Math.abs(angleConfig.angle_offset) > 0.1"
                :x1="C"
                :y1="C"
                :x2="offsetGuideEnd.x"
                :y2="offsetGuideEnd.y"
                stroke="var(--warn)"
                stroke-width="1.1"
                stroke-dasharray="3 2"
                stroke-opacity="0.75"
              />

              <!-- Active Calibration Target Marker -->
              <circle
                v-if="calStep !== null"
                :cx="C + R * Math.sin((calStep * 45 * Math.PI) / 180)"
                :cy="C - R * Math.cos((calStep * 45 * Math.PI) / 180)"
                r="6.5"
                fill="var(--warn-soft)"
                stroke="var(--warn)"
                stroke-width="1.8"
              />

              <!-- Raw-to-Corrected Chord + Vectors -->
              <line :x1="rawDot.x" :y1="rawDot.y" :x2="outDot.x" :y2="outDot.y" stroke="var(--warn)" stroke-dasharray="2 2" stroke-opacity="0.65" />
              <line :x1="C" :y1="C" :x2="rawDot.x" :y2="rawDot.y" stroke="var(--muted)" stroke-width="1.2" />
              <circle :cx="rawDot.x" :cy="rawDot.y" r="3" fill="var(--muted)" />

              <!-- Corrected vector + Halo -->
              <line :x1="C" :y1="C" :x2="outDot.x" :y2="outDot.y" stroke="var(--ice)" stroke-width="1.8" />
              <circle :cx="outDot.x" :cy="outDot.y" r="7.5" fill="var(--coral)" fill-opacity="0.18" />
              <circle :cx="outDot.x" :cy="outDot.y" r="4.5" fill="var(--scope-ink)" stroke="var(--coral)" stroke-width="1.5" />
            </svg>

            <!-- 8 Directional Offset Inputs Around Wheel -->
            <div v-for="w in WHEEL_LABELS" :key="w.idx" class="wheel-dir" :class="w.cls">
              <span class="dir-lbl mono">{{ w.deg }}°</span>
              <input
                type="number"
                class="dir-input mono"
                min="-45"
                max="45"
                step="0.25"
                :value="wheelOffsetDeg(w.idx)"
                @change="setWheelOffset(w.idx, Number(($event.target as HTMLInputElement).value))"
              />
            </div>
          </div>

          <!-- Telemetry Readouts Matching Firebird -->
          <div class="coord-grid mono">
            <span class="c-lbl">16-BIT COORD</span>
            <span class="c-val">{{ rawCoord16.x }} · {{ rawCoord16.y }}</span>
            <span class="c-lbl">COORDINATES</span>
            <span class="c-val">{{ output.raw_norm_x.toFixed(3) }} · {{ output.raw_norm_y.toFixed(3) }}</span>
            <span class="c-lbl">ANGLE</span>
            <span class="c-val">{{ output.raw_angle_deg.toFixed(1) }}° → {{ output.out_angle_deg.toFixed(1) }}°</span>
            <span class="c-lbl">DISTANCE</span>
            <span class="c-val">{{ output.r_raw.toFixed(3) }}</span>
          </div>

          <div v-if="calStep === null" style="display: flex; justify-content: center">
            <button class="btn btn-primary" @click="startCalibration">{{ t("cal.start") }}</button>
          </div>
          <div v-else class="cal-box">
            <div class="cal-title">
              Kalibrasi Arah {{ calStep + 1 }}/8: <strong>{{ WHEEL_LABELS[calStep].name }}</strong>
            </div>
            <div class="brand-sub">
              {{
                t("angle.calPrompt", {
                  dir: WHEEL_LABELS[calStep].name,
                  dist: output.r_raw.toFixed(2),
                  angle: output.raw_angle_deg.toFixed(1),
                })
              }}
            </div>
            <div style="display: flex; gap: 6px; justify-content: flex-end">
              <button class="btn btn-sm" @click="skipCalibrationStep">Skip</button>
              <button class="btn btn-sm" @click="cancelCalibration">Cancel</button>
              <button
                class="btn btn-sm btn-primary"
                :disabled="output.r_raw < 0.5"
                @click="captureCalibrationStep"
              >
                Capture
              </button>
            </div>
          </div>
        </div>

        <!-- Right: Global Angle Offset & Angle Snap -->
        <div class="offset-col">
          <div class="field">
            <div class="field-row">
              <span class="card-title" style="margin: 0">Angle Offset</span>
              <div class="num-unit">
                <ValStepper
                  :model-value="angleConfig.angle_offset"
                  :min="-45"
                  :max="45"
                  :step="0.1"
                  @update:model-value="(v) => { angleConfig.angle_offset = v; if (v !== 0) angleConfig.enabled = true; emit('sync', false); }"
                  @commit="emit('sync', true)"
                >
                  <input
                    type="number"
                    class="num-input mono"
                    min="-45"
                    max="45"
                    step="0.1"
                    :value="angleConfig.angle_offset"
                    @change="
                      angleConfig.angle_offset = clampDeg(Number(($event.target as HTMLInputElement).value), -45, 45);
                      if (angleConfig.angle_offset !== 0) angleConfig.enabled = true;
                      emit('sync', true);
                    "
                  />
                </ValStepper>
                <span class="unit">°</span>
              </div>
            </div>
            <input
              type="range"
              min="-45"
              max="45"
              step="0.1"
              v-model.number="angleConfig.angle_offset"
              @input="if (angleConfig.angle_offset !== 0) angleConfig.enabled = true; emit('sync', false)"
              @change="emit('sync', true)"
            />
            <div class="tick-row mono">
              <span>-45°</span>
              <span>0°</span>
              <span>+45°</span>
            </div>
          </div>

          <div class="field">
            <span class="card-title" style="margin: 0">Angle Snap</span>
            <select
              v-model="angleConfig.angle_snap"
              @change="if (angleConfig.angle_snap !== 'off') angleConfig.enabled = true; emit('sync', true)"
            >
              <option value="off">Off</option>
              <option value="cardinal">Cardinal (4-Way · 0° / 90° / 180° / 270°)</option>
              <option value="octagonal">Octagonal (8-Way · Every 45°)</option>
            </select>
          </div>

          <div v-if="angleConfig.angle_snap !== 'off'" class="field">
            <div class="field-row">
              <span class="field-label">Snap Deadzone Width</span>
              <ValStepper
                :model-value="angleConfig.snap_width"
                :min="0.5"
                :max="15"
                :step="0.1"
                :display="`±${angleConfig.snap_width.toFixed(1)}°`"
                @update:model-value="(v) => { angleConfig.snap_width = v; emit('sync', false); }"
                @commit="emit('sync', true)"
              />
            </div>
            <input
              type="range"
              min="0.5"
              max="15"
              step="0.1"
              v-model.number="angleConfig.snap_width"
              @input="emit('sync', false)"
              @change="emit('sync', true)"
            />
          </div>

          <div class="brand-sub">
            <strong>Angle Offset</strong> memutar seluruh sumbu agar sesuai kemiringan alami jempol. <strong>Basic / User Angle Map</strong> mengoreksi arah per sudut lengkap dengan zona deadzone mulus tanpa lonjakan.
          </div>
        </div>
      </div>
    </div>

    <!-- BOTTOM SPLIT: BASIC ANGLE MAP + USER DEFINED ANGLE MAP -->
    <div class="maps-split">
      <!-- Basic Angle Map (8 Points) -->
      <div class="angle-box">
        <div class="card-title" style="margin: 0">Basic Angle Map (8 Directions)</div>
        <div class="map-table-wrap">
          <table class="map-table mono">
            <thead>
              <tr>
                <th>#</th>
                <th>INPUT</th>
                <th>OUTPUT</th>
                <th>DEADZONE</th>
                <th>ON</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(row, i) in angleConfig.basic_map" :key="'b' + i">
                <td class="idx-cell">{{ i + 1 }}</td>
                <td>
                  <input
                    type="number"
                    class="tbl-input"
                    min="0"
                    max="359.99"
                    step="0.25"
                    :value="row.input"
                    @change="
                      row.input = clampDeg(Number(($event.target as HTMLInputElement).value));
                      emit('sync', true);
                    "
                  />
                </td>
                <td>
                  <input
                    type="number"
                    class="tbl-input"
                    min="0"
                    max="359.99"
                    step="0.25"
                    :value="row.output"
                    @change="
                      row.output = clampDeg(Number(($event.target as HTMLInputElement).value));
                      angleConfig.enabled = true;
                      emit('sync', true);
                    "
                  />
                </td>
                <td>
                  <input
                    type="number"
                    class="tbl-input"
                    min="0"
                    max="25"
                    step="0.25"
                    :value="row.deadzone"
                    @change="
                      row.deadzone = clampDeg(Number(($event.target as HTMLInputElement).value), 0, 25);
                      if (row.deadzone > 0) angleConfig.enabled = true;
                      emit('sync', true);
                    "
                  />
                </td>
                <td style="text-align: center">
                  <input type="checkbox" v-model="row.enabled" @change="emit('sync', true)" />
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- User Defined Angle Map -->
      <div class="angle-box">
        <div class="angle-head">
          <span class="card-title" style="margin: 0">User Defined Angle Map</span>
          <div style="display: flex; align-items: center; gap: 6px">
            <span class="field-label" style="font-size: 11px">Map Count</span>
            <select
              :value="angleConfig.user_map_count"
              style="padding: 3px 8px; font-size: 12px"
              @change="
                angleConfig.user_map_count = Number(($event.target as HTMLSelectElement).value);
                if (angleConfig.user_map_count > 0) angleConfig.enabled = true;
                emit('sync', true);
              "
            >
              <option v-for="n in 9" :key="n - 1" :value="n - 1">{{ n - 1 }}</option>
            </select>
          </div>
        </div>

        <div v-if="angleConfig.user_map_count === 0" class="brand-sub" style="padding: 14px 4px">
          Pilih <strong>Map Count (1–8)</strong> untuk menambahkan koreksi sudut khusus di luar 8 arah utama.
        </div>

        <div v-else class="map-table-wrap">
          <table class="map-table mono">
            <thead>
              <tr>
                <th>#</th>
                <th>INPUT</th>
                <th>OUTPUT</th>
                <th>DEADZONE</th>
                <th>ON</th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="(row, i) in angleConfig.user_map.slice(0, angleConfig.user_map_count)"
                :key="'u' + i"
              >
                <td class="idx-cell">{{ i + 1 }}</td>
                <td>
                  <input
                    type="number"
                    class="tbl-input"
                    min="0"
                    max="359.99"
                    step="0.25"
                    :value="row.input"
                    @change="
                      row.input = clampDeg(Number(($event.target as HTMLInputElement).value));
                      emit('sync', true);
                    "
                  />
                </td>
                <td>
                  <input
                    type="number"
                    class="tbl-input"
                    min="0"
                    max="359.99"
                    step="0.25"
                    :value="row.output"
                    @change="
                      row.output = clampDeg(Number(($event.target as HTMLInputElement).value));
                      angleConfig.enabled = true;
                      emit('sync', true);
                    "
                  />
                </td>
                <td>
                  <input
                    type="number"
                    class="tbl-input"
                    min="0"
                    max="25"
                    step="0.25"
                    :value="row.deadzone"
                    @change="
                      row.deadzone = clampDeg(Number(($event.target as HTMLInputElement).value), 0, 25);
                      emit('sync', true);
                    "
                  />
                </td>
                <td style="text-align: center">
                  <input type="checkbox" v-model="row.enabled" @change="emit('sync', true)" />
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.angle-workspace {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.angle-box {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 13px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.angle-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.angle-title-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.angle-top-grid {
  display: grid;
  grid-template-columns: 330px 1fr;
  gap: 16px;
  align-items: start;
}

.compass-col {
  display: flex;
  flex-direction: column;
  gap: 10px;
  align-items: center;
}

.wheel-stage {
  position: relative;
  width: 310px;
  height: 270px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.wheel-svg {
  width: 170px;
  height: 170px;
  touch-action: none;
  user-select: none;
}

.wheel-dir {
  position: absolute;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
}

.pos-0 { top: 0; left: 50%; transform: translateX(-50%); }
.pos-45 { top: 28px; right: 10px; }
.pos-90 { top: 50%; right: 0; transform: translateY(-50%); }
.pos-135 { bottom: 28px; right: 10px; }
.pos-180 { bottom: 0; left: 50%; transform: translateX(-50%); }
.pos-225 { bottom: 28px; left: 10px; }
.pos-270 { top: 50%; left: 0; transform: translateY(-50%); }
.pos-315 { top: 28px; left: 10px; }

.dir-lbl {
  font-size: 10px;
  color: var(--muted);
}

.dir-input {
  width: 54px;
  background: var(--panel);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 2px 4px;
  text-align: center;
  font-size: 11px;
  color: var(--text);
}

.coord-grid {
  width: 100%;
  display: grid;
  grid-template-columns: 95px 1fr;
  gap: 4px 10px;
  font-size: 11px;
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  padding: 8px 10px;
}

.c-lbl {
  color: var(--muted);
}

.c-val {
  color: var(--ice);
  text-align: right;
}

.cal-box {
  width: 100%;
  background: var(--warn-soft);
  border: 1px solid var(--warn-border);
  border-radius: var(--radius-ctrl);
  padding: 8px 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.cal-title {
  font-size: 12px;
  color: var(--warn);
}

.offset-col {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.num-unit {
  display: flex;
  align-items: center;
  gap: 4px;
}

.num-input {
  width: 68px;
  background: var(--well);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 3px 6px;
  text-align: right;
  font-size: 11.5px;
  color: var(--text);
}

.unit {
  color: var(--muted);
  font-size: 12px;
}

.maps-split {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.map-table-wrap {
  overflow-x: auto;
}

.map-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 11px;
}

.map-table th {
  color: var(--muted);
  font-weight: 600;
  text-align: left;
  padding: 4px 5px;
  border-bottom: 1px solid var(--border);
}

.map-table td {
  padding: 4px 5px;
  border-bottom: 1px solid var(--line);
}

.idx-cell {
  color: var(--muted);
  width: 22px;
}

.tbl-input {
  width: 64px;
  background: var(--well);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 2px 5px;
  text-align: right;
  font-size: 11px;
}

.btn-sm {
  padding: 3px 8px;
  font-size: 11px;
}

@media (max-width: 1120px) {
  .angle-top-grid,
  .maps-split {
    grid-template-columns: 1fr;
  }
}
</style>
