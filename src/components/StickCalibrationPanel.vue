<script setup lang="ts">
import { computed } from "vue";
import { t } from "../i18n";
import { computeTickArcMarks } from "../utils/diagramGeometry";
import ValStepper from "./ValStepper.vue";
import type { CalibrationSnapshot, StickCalibration, StickOutput, StickSide } from "../types";

const props = defineProps<{
  side: StickSide;
  leftCal: StickCalibration;
  rightCal: StickCalibration;
  leftRaw: { x: number; y: number };
  rightRaw: { x: number; y: number };
  leftOut: StickOutput;
  rightOut: StickOutput;
  calSnap: CalibrationSnapshot | null;
  connected: boolean;
}>();

const emit = defineEmits<{
  (e: "start", side: StickSide): void;
  (e: "advance"): void;
  (e: "finish"): void;
  (e: "cancel"): void;
  (e: "reset", side: StickSide): void;
  (e: "sync-side", side: StickSide, immediate: boolean): void;
  (e: "applied", message: string): void;
}>();

const CARDINAL_PROMPTS = [
  "Push RIGHT (→) to edge, hold briefly, then slowly release to center",
  "Push DOWN (↓) to edge, hold briefly, then slowly release to center",
  "Push LEFT (←) to edge, hold briefly, then slowly release to center",
  "Push UP (↑) to edge, hold briefly, then slowly release to center",
];

const S = 200;
const C = S / 2;
const R = 78;

const activeCal = computed(() => (props.side === "left" ? props.leftCal : props.rightCal));

function calFor(s: StickSide): StickCalibration {
  return s === "left" ? props.leftCal : props.rightCal;
}

function rawFor(s: StickSide) {
  return s === "left" ? props.leftRaw : props.rightRaw;
}

function outFor(s: StickSide) {
  return s === "left" ? props.leftOut : props.rightOut;
}

function isRunning(s: StickSide): boolean {
  return (
    props.calSnap !== null &&
    props.calSnap.active_side === s &&
    props.calSnap.phase !== "idle" &&
    props.calSnap.phase !== "done"
  );
}

function effCenter(cal: StickCalibration) {
  return {
    x: cal.center_x + (cal.neutral_trim_x ?? 0),
    y: cal.center_y + (cal.neutral_trim_y ?? 0),
  };
}

function to16Bit(norm: number): number {
  return Math.round(Math.max(0, Math.min(65535, 32768 + norm * 32767)));
}

function ensureCalDefaults(cal: StickCalibration) {
  if (cal.neutral_trim_x === undefined) cal.neutral_trim_x = 0;
  if (cal.neutral_trim_y === undefined) cal.neutral_trim_y = 0;
  if (cal.up_scale === undefined) cal.up_scale = 1.0;
  if (cal.down_scale === undefined) cal.down_scale = 1.0;
  if (cal.left_scale === undefined) cal.left_scale = 1.0;
  if (cal.right_scale === undefined) cal.right_scale = 1.0;
  if (cal.rim_cal_enabled === undefined) cal.rim_cal_enabled = false;
  if (!cal.rim_gains) cal.rim_gains = [];
}

function setTrim(axis: "x" | "y", val: number) {
  ensureCalDefaults(activeCal.value);
  const clamped = Math.max(-15, Math.min(15, Number(val.toFixed(2))));
  if (axis === "x") activeCal.value.neutral_trim_x = clamped;
  else activeCal.value.neutral_trim_y = clamped;
  emit("sync-side", props.side, true);
}

function setDirScale(dir: "up" | "down" | "left" | "right", pct: number) {
  ensureCalDefaults(activeCal.value);
  const v = Math.max(0.5, Math.min(1.5, Number((pct / 100).toFixed(3))));
  if (dir === "up") activeCal.value.up_scale = v;
  else if (dir === "down") activeCal.value.down_scale = v;
  else if (dir === "left") activeCal.value.left_scale = v;
  else activeCal.value.right_scale = v;
  emit("sync-side", props.side, false);
}

function resetDirScales() {
  ensureCalDefaults(activeCal.value);
  activeCal.value.up_scale = 1.0;
  activeCal.value.down_scale = 1.0;
  activeCal.value.left_scale = 1.0;
  activeCal.value.right_scale = 1.0;
  emit("sync-side", props.side, true);
  emit("applied", `4-Way Directional Scale Reset 100% (${props.side === "left" ? "Left" : "Right"})`);
}

function toggleRimCal(enabled: boolean) {
  ensureCalDefaults(activeCal.value);
  activeCal.value.rim_cal_enabled = enabled;
  emit("sync-side", props.side, true);
  emit("applied", `360° Rim Circularity Correction: ${enabled ? "Enabled" : "Disabled"}`);
}

function rimPolygon(gainsOrMax: number[], invertGain: boolean): string {
  if (!gainsOrMax || gainsOrMax.length !== 72) return "";
  const pts: string[] = [];
  for (let i = 0; i < 72; i++) {
    const val = gainsOrMax[i];
    if (val <= 0) continue;
    const r = invertGain ? Math.min(1.25, 1.0 / Math.max(0.55, val)) : Math.min(1.25, val);
    const rad = ((i * 5 + 2.5) * Math.PI) / 180;
    pts.push(`${(C + r * R * Math.cos(rad)).toFixed(1)},${(C + r * R * Math.sin(rad)).toFixed(1)}`);
  }
  return pts.join(" ");
}

function cardinalCoords(step: number) {
  if (step === 0) return { x: C + R, y: C };
  if (step === 1) return { x: C, y: C + R };
  if (step === 2) return { x: C - R, y: C };
  return { x: C, y: C - R };
}

const calPerimeterTicks = computeTickArcMarks(24, {
  cx: C,
  cy: C,
  innerR: R + 3,
  outerR: R + 8,
  startDeg: -90,
  sweepDeg: 345,
});

function sectorBarsFor(s: StickSide) {
  const snap = props.calSnap;
  const liveSweep = isRunning(s) && snap?.phase === "rim_sweep";
  const src = liveSweep ? snap?.rim_max : calFor(s).rim_gains;
  if (!src || src.length !== 72) return [];
  const bars: { idx: number; x1: number; y1: number; x2: number; y2: number; ok: boolean }[] = [];
  for (let i = 0; i < 72; i++) {
    const val = src[i];
    if (liveSweep && val < 0.55) continue;
    if (!liveSweep && val <= 0) continue;
    const normR = liveSweep ? Math.min(1.2, val) : Math.min(1.2, 1.0 / Math.max(0.55, val));
    const rad = ((i * 5 + 2.5) * Math.PI) / 180;
    const cos = Math.cos(rad);
    const sin = Math.sin(rad);
    bars.push({
      idx: i,
      x1: C + R * cos,
      y1: C + R * sin,
      x2: C + normR * R * cos,
      y2: C + normR * R * sin,
      ok: Math.abs(normR - 1.0) <= 0.05,
    });
  }
  return bars;
}
</script>

<template>
  <div class="cal-root">
    <!-- Top Dual-Stick Firebird Calibration Monitors -->
    <div class="cal-grid">
      <div
        v-for="s in (['left', 'right'] as StickSide[])"
        :key="s"
        class="cal-card"
        :class="{ 'is-active': side === s, 'is-running': isRunning(s) }"
      >
        <div class="cal-card-head">
          <span class="cal-title">
            {{ s === "left" ? "Left Stick (Move)" : "Right Stick (Aim)" }}
          </span>
          <span class="mono cal-badge" :class="calFor(s).rim_cal_enabled ? 'ok' : 'muted'">
            {{ calFor(s).rim_cal_enabled ? "360° Rim Active" : "Raw Bounds" }}
          </span>
        </div>

        <div class="cal-stage">
          <svg :viewBox="`0 0 ${S} ${S}`" class="cal-radar">
            <circle :cx="C" :cy="C" :r="R + 12" fill="var(--scope-bg)" stroke="var(--scope-grid)" stroke-width="1" />
            <line
              v-for="tk in calPerimeterTicks"
              :key="'ctk' + tk.index"
              :x1="tk.x1"
              :y1="tk.y1"
              :x2="tk.x2"
              :y2="tk.y2"
              :stroke="tk.index % 6 === 0 ? 'var(--scope-dash)' : 'var(--scope-grid)'"
              :stroke-width="tk.index % 6 === 0 ? 1.2 : 0.7"
            />
            <circle :cx="C" :cy="C" :r="R" fill="var(--scope-dish)" stroke="var(--scope-ring)" stroke-width="1.2" />
            <circle :cx="C" :cy="C" :r="R * 0.5" fill="none" stroke="var(--scope-grid)" stroke-dasharray="2 3" />
            <line :x1="C - R" :y1="C" :x2="C + R" :y2="C" stroke="var(--scope-grid)" />
            <line :x1="C" :y1="C - R" :x2="C" :y2="C + R" stroke="var(--scope-grid)" />

            <!-- 72-Sector Radial Circularity Error Bars -->
            <line
              v-for="b in sectorBarsFor(s)"
              :key="'sb' + b.idx"
              :x1="b.x1"
              :y1="b.y1"
              :x2="b.x2"
              :y2="b.y2"
              :stroke="b.ok ? 'var(--ok)' : 'var(--warn)'"
              stroke-width="1.6"
              stroke-opacity="0.78"
            />

            <!-- Saved 360-degree measured physical rim outline -->
            <polygon
              v-if="!isRunning(s) && calFor(s).rim_gains?.length === 72"
              :points="rimPolygon(calFor(s).rim_gains!, true)"
              fill="var(--ice-soft)"
              stroke="var(--ice-border)"
              stroke-width="1.1"
              stroke-dasharray="3 2"
            />

            <!-- Live Rim Sweep trace during Step 3/3 -->
            <template v-if="isRunning(s) && calSnap?.phase === 'rim_sweep'">
              <circle
                v-for="(r, idx) in calSnap.rim_max"
                :key="idx"
                v-show="r >= 0.55"
                :cx="C + Math.min(1.2, r) * R * Math.cos(((idx * 5 + 2.5) * Math.PI) / 180)"
                :cy="C + Math.min(1.2, r) * R * Math.sin(((idx * 5 + 2.5) * Math.PI) / 180)"
                r="1.9"
                fill="var(--ok)"
              />
            </template>

            <!-- Firebird Step 2/3 Cardinal Target Rings (R, D, L, U) -->
            <template v-if="isRunning(s) && (calSnap?.phase === 'neutral' || calSnap?.phase === 'cardinal')">
              <circle
                v-for="idx in [0, 1, 2, 3]"
                :key="'c' + idx"
                :cx="cardinalCoords(idx).x"
                :cy="cardinalCoords(idx).y"
                r="8"
                :fill="
                  calSnap.cardinal_done[idx]
                    ? 'var(--ok)'
                    : calSnap.phase === 'cardinal' && calSnap.cardinal_step === idx
                      ? (calSnap.cardinal_holding ? 'var(--coral-soft)' : 'var(--warn-soft)')
                      : 'var(--scope-grid)'
                "
                :fill-opacity="calSnap.cardinal_done[idx] ? 0.8 : 1"
                :stroke="
                  calSnap.cardinal_done[idx]
                    ? 'var(--ok)'
                    : calSnap.phase === 'cardinal' && calSnap.cardinal_step === idx
                      ? 'var(--coral)'
                      : 'var(--scope-ring)'
                "
                stroke-width="1.4"
              />
            </template>

            <!-- Raw (grey) & Calibrated Output (white + crimson ring + vector chord) markers -->
            <line
              :x1="C"
              :y1="C"
              :x2="C + outFor(s).out_norm_x * R"
              :y2="C + outFor(s).out_norm_y * R"
              stroke="var(--scope-ink)"
              stroke-opacity="0.55"
              stroke-width="1.2"
            />
            <circle
              :cx="C + outFor(s).raw_norm_x * R"
              :cy="C + outFor(s).raw_norm_y * R"
              r="3.8"
              fill="var(--muted)"
              opacity="0.7"
            />
            <circle
              :cx="C + outFor(s).out_norm_x * R"
              :cy="C + outFor(s).out_norm_y * R"
              r="8.5"
              fill="var(--coral)"
              fill-opacity="0.16"
            />
            <circle
              :cx="C + outFor(s).out_norm_x * R"
              :cy="C + outFor(s).out_norm_y * R"
              r="5"
              fill="var(--scope-ink)"
              stroke="var(--coral)"
              stroke-width="1.7"
            />
          </svg>
        </div>

        <!-- Firebird-style numeric telemetry table -->
        <div class="cal-stats mono">
          <div class="st-row">
            <span class="st-k">HID ADC (u8)</span>
            <span class="st-v">{{ rawFor(s).x }}, {{ rawFor(s).y }}</span>
            <span class="st-k">Center</span>
            <span class="st-v">{{ effCenter(calFor(s)).x.toFixed(2) }}, {{ effCenter(calFor(s)).y.toFixed(2) }}</span>
          </div>
          <div class="st-row">
            <span class="st-k">Coord (16-BIT)</span>
            <span class="st-v">{{ to16Bit(outFor(s).out_norm_x) }}, {{ to16Bit(outFor(s).out_norm_y) }}</span>
            <span class="st-k">Norm (X / Y)</span>
            <span class="st-v">{{ outFor(s).out_norm_x.toFixed(3) }} / {{ outFor(s).out_norm_y.toFixed(3) }}</span>
          </div>
          <div class="st-row">
            <span class="st-k">Bounds X (L/R)</span>
            <span class="st-v">{{ Math.round(calFor(s).min_x) }} .. {{ Math.round(calFor(s).max_x) }}</span>
            <span class="st-k">Bounds Y (U/D)</span>
            <span class="st-v">{{ Math.round(calFor(s).min_y) }} .. {{ Math.round(calFor(s).max_y) }}</span>
          </div>
          <div class="st-row">
            <span class="st-k">Angle / Mag</span>
            <span class="st-v">{{ outFor(s).raw_angle_deg.toFixed(1) }}° · {{ outFor(s).r_raw.toFixed(3) }}</span>
            <span class="st-k">4-Way Scale</span>
            <span class="st-v">
              {{ Math.round((calFor(s).up_scale ?? 1) * 100) }}/{{ Math.round((calFor(s).down_scale ?? 1) * 100) }}/{{ Math.round((calFor(s).left_scale ?? 1) * 100) }}/{{ Math.round((calFor(s).right_scale ?? 1) * 100) }}%
            </span>
          </div>
        </div>

        <!-- Wizard Action Strip per stick -->
        <div class="cal-actions">
          <template v-if="!isRunning(s)">
            <button class="btn btn-primary" style="flex: 1" @click="emit('start', s)">
              {{ t("cal.start") }}
            </button>
            <button class="btn" @click="emit('reset', s)">{{ t("stickVis.reset") }}</button>
          </template>
          <template v-else-if="calSnap">
            <div class="wizard-box">
              <div class="wiz-head mono">
                <span v-if="calSnap.phase === 'neutral'">
                  Step 1/3 · Neutral Sampling ({{ Math.round(calSnap.neutral_progress * 100) }}%)
                </span>
                <span v-else-if="calSnap.phase === 'cardinal'">
                  Step 2/3 ({{ calSnap.cardinal_step + 1 }}/4) · Cardinal Endpoints
                </span>
                <span v-else-if="calSnap.phase === 'rim_sweep'">
                  Step 3/3 · 360° Rim Sweep ({{ Math.round(calSnap.rim_coverage_pct) }}%)
                </span>
                <span v-if="calSnap.phase === 'neutral'" style="color: var(--ice)">
                  Jitter ±{{ (Math.max(calSnap.jitter_x_lsb, calSnap.jitter_y_lsb) * 0.5).toFixed(1) }} LSB
                </span>
                <span v-else-if="calSnap.phase === 'rim_sweep'" style="color: var(--ok)">
                  Err {{ calSnap.err_before_pct.toFixed(1) }}% → {{ calSnap.err_after_pct.toFixed(1) }}%
                </span>
              </div>
              <div class="wiz-desc">
                <template v-if="calSnap.phase === 'neutral'">
                  Release both thumbs and keep the stick completely still. Averaging genuine MCU frames...
                </template>
                <template v-else-if="calSnap.phase === 'cardinal'">
                  {{ CARDINAL_PROMPTS[calSnap.cardinal_step] }}
                </template>
                <template v-else-if="calSnap.phase === 'rim_sweep'">
                  Slowly rotate the stick around the outer ring 2–3 full circles until coverage hits ~95–100%.
                </template>
              </div>
              <div class="wiz-progress" v-if="calSnap.phase === 'neutral'">
                <div class="wiz-fill" :style="{ width: `${Math.round(calSnap.neutral_progress * 100)}%` }" />
              </div>
              <div class="wiz-progress" v-else-if="calSnap.phase === 'rim_sweep'">
                <div class="wiz-fill ok" :style="{ width: `${Math.round(calSnap.rim_coverage_pct)}%` }" />
              </div>
              <div class="wiz-btns">
                <button
                  v-if="calSnap.phase === 'neutral' || calSnap.phase === 'cardinal'"
                  class="btn"
                  @click="emit('advance')"
                >
                  Skip / Next Step
                </button>
                <button
                  v-if="calSnap.phase === 'rim_sweep' || calSnap.phase === 'cardinal'"
                  class="btn btn-primary"
                  style="flex: 1"
                  @click="emit('finish')"
                >
                  Apply &amp; Save Calibration
                </button>
                <button class="btn" @click="emit('cancel')">Cancel</button>
              </div>
            </div>
          </template>
        </div>
      </div>
    </div>

    <!-- Selected Stick Fine Controls: Firebird Neutral Trim & 4-Way Input Scale -->
    <div class="cal-controls">
      <div class="ctrl-panel">
        <div class="ctrl-head">
          <span>Neutral Coordinate Fine Trim ({{ side === "left" ? "Left" : "Right" }})</span>
          <button
            class="btn"
            style="padding: 2px 8px; font-size: 11px"
            @click="setTrim('x', 0); setTrim('y', 0); emit('applied', `Neutral Trim Reset 0 (${side === 'left' ? 'Left' : 'Right'})`)"
          >
            Zero Trim
          </button>
        </div>
        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("calib.trimX") }}</span>
            <ValStepper
              :model-value="activeCal.neutral_trim_x ?? 0"
              :min="-15"
              :max="15"
              :step="0.01"
              :display="`${(activeCal.neutral_trim_x ?? 0).toFixed(2)} LSB`"
              @update:model-value="(v) => setTrim('x', v)"
              @commit="emit('sync-side', side, true)"
            />
          </div>
          <input
            type="range"
            min="-15"
            max="15"
            step="0.01"
            :value="activeCal.neutral_trim_x ?? 0"
            @input="setTrim('x', Number(($event.target as HTMLInputElement).value))"
          />
        </div>
        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("calib.trimY") }}</span>
            <ValStepper
              :model-value="activeCal.neutral_trim_y ?? 0"
              :min="-15"
              :max="15"
              :step="0.01"
              :display="`${(activeCal.neutral_trim_y ?? 0).toFixed(2)} LSB`"
              @update:model-value="(v) => setTrim('y', v)"
              @commit="emit('sync-side', side, true)"
            />
          </div>
          <input
            type="range"
            min="-15"
            max="15"
            step="0.01"
            :value="activeCal.neutral_trim_y ?? 0"
            @input="setTrim('y', Number(($event.target as HTMLInputElement).value))"
          />
        </div>
        <label class="checkbox-row" style="margin-top: 6px">
          <input
            type="checkbox"
            :checked="!!activeCal.rim_cal_enabled"
            :disabled="!activeCal.rim_gains || activeCal.rim_gains.length !== 72"
            @change="toggleRimCal(($event.target as HTMLInputElement).checked)"
          />
          <span>
            Enable 360° Rim Circularity Correction
            <span class="mono" style="color: var(--muted)">
              ({{ activeCal.rim_gains?.length === 72 ? "72 sectors saved" : "run wizard first" }})
            </span>
          </span>
        </label>
        <p class="cal-note">
          DualSense stock PCB stores only coarse factory offsets in flash; DS Connect applies sub-LSB center,
          4-way bounds, and 72-sector circularity in 64-bit float before DSP filters — safe with zero brick risk and active in every game.
          <span v-if="!connected"> (Disconnected: interactive preview mode active.)</span>
        </p>
      </div>

      <div class="ctrl-panel">
        <div class="ctrl-head">
          <span>4-Way Directional Input Scale ({{ side === "left" ? "Left" : "Right" }})</span>
          <button class="btn" style="padding: 2px 8px; font-size: 11px" @click="resetDirScales">
            Reset 100%
          </button>
        </div>
        <div class="dir-grid">
          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("calib.dirUp") }}</span>
              <ValStepper
                :model-value="Math.round((activeCal.up_scale ?? 1) * 100)"
                :min="50"
                :max="150"
                :step="1"
                :display="`${Math.round((activeCal.up_scale ?? 1) * 100)}%`"
                @update:model-value="(v) => setDirScale('up', v)"
                @commit="emit('sync-side', side, true)"
              />
            </div>
            <input
              type="range"
              min="50"
              max="150"
              step="1"
              :value="Math.round((activeCal.up_scale ?? 1) * 100)"
              @input="setDirScale('up', Number(($event.target as HTMLInputElement).value))"
              @change="emit('sync-side', side, true)"
            />
          </div>
          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("calib.dirDown") }}</span>
              <ValStepper
                :model-value="Math.round((activeCal.down_scale ?? 1) * 100)"
                :min="50"
                :max="150"
                :step="1"
                :display="`${Math.round((activeCal.down_scale ?? 1) * 100)}%`"
                @update:model-value="(v) => setDirScale('down', v)"
                @commit="emit('sync-side', side, true)"
              />
            </div>
            <input
              type="range"
              min="50"
              max="150"
              step="1"
              :value="Math.round((activeCal.down_scale ?? 1) * 100)"
              @input="setDirScale('down', Number(($event.target as HTMLInputElement).value))"
              @change="emit('sync-side', side, true)"
            />
          </div>
          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("calib.dirLeft") }}</span>
              <ValStepper
                :model-value="Math.round((activeCal.left_scale ?? 1) * 100)"
                :min="50"
                :max="150"
                :step="1"
                :display="`${Math.round((activeCal.left_scale ?? 1) * 100)}%`"
                @update:model-value="(v) => setDirScale('left', v)"
                @commit="emit('sync-side', side, true)"
              />
            </div>
            <input
              type="range"
              min="50"
              max="150"
              step="1"
              :value="Math.round((activeCal.left_scale ?? 1) * 100)"
              @input="setDirScale('left', Number(($event.target as HTMLInputElement).value))"
              @change="emit('sync-side', side, true)"
            />
          </div>
          <div class="field">
            <div class="field-row">
              <span class="field-label">{{ t("calib.dirRight") }}</span>
              <ValStepper
                :model-value="Math.round((activeCal.right_scale ?? 1) * 100)"
                :min="50"
                :max="150"
                :step="1"
                :display="`${Math.round((activeCal.right_scale ?? 1) * 100)}%`"
                @update:model-value="(v) => setDirScale('right', v)"
                @commit="emit('sync-side', side, true)"
              />
            </div>
            <input
              type="range"
              min="50"
              max="150"
              step="1"
              :value="Math.round((activeCal.right_scale ?? 1) * 100)"
              @input="setDirScale('right', Number(($event.target as HTMLInputElement).value))"
              @change="emit('sync-side', side, true)"
            />
          </div>
        </div>
        <p class="cal-note">
          Matches Firebird <code>入力スケール</code>. Compensates asymmetric GuliKit TMR magnet throw (e.g., if aiming left feels slower than right, bump Left to 103–108%).
        </p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cal-root {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.cal-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.cal-card {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cal-card.is-active {
  border-color: var(--coral-border);
}

.cal-card.is-running {
  border-color: var(--ice);
}

.cal-card-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.cal-title {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--text);
}

.cal-badge {
  font-size: 10.5px;
  padding: 2px 7px;
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
}

.cal-badge.ok {
  color: var(--ok);
  border-color: var(--line-hi);
}

.cal-badge.muted {
  color: var(--muted);
}

.cal-stage {
  display: flex;
  justify-content: center;
}

.cal-radar {
  width: 100%;
  max-width: 196px;
  height: auto;
}

.cal-stats {
  border-top: 1px solid var(--line);
  padding-top: 8px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 10.5px;
}

.st-row {
  display: grid;
  grid-template-columns: 1fr auto 1fr auto;
  gap: 6px;
  align-items: center;
}

.st-k {
  color: var(--muted);
}

.st-v {
  color: var(--text);
  text-align: right;
  padding-right: 6px;
}

.cal-actions {
  display: flex;
  gap: 8px;
  align-items: stretch;
}

.wizard-box {
  width: 100%;
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.wiz-head {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
  color: var(--text);
  font-weight: 500;
}

.wiz-desc {
  font-size: 11.5px;
  color: var(--muted);
  line-height: 1.4;
}

.wiz-progress {
  height: 4px;
  border-radius: 99px;
  background: var(--slider-track);
  overflow: hidden;
}

.wiz-fill {
  height: 100%;
  background: var(--ice);
  transition: width 80ms linear;
}

.wiz-fill.ok {
  background: var(--ok);
}

.wiz-btns {
  display: flex;
  gap: 6px;
}

.cal-controls {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.ctrl-panel {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ctrl-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 12px;
  font-weight: 600;
  color: var(--text);
  padding-bottom: 4px;
  border-bottom: 1px solid var(--line);
}

.dir-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px 12px;
}

.cal-note {
  margin: 4px 0 0;
  font-size: 10.5px;
  color: var(--muted);
  line-height: 1.4;
}

.cal-note code {
  color: var(--ice);
}

@media (max-width: 900px) {
  .cal-grid,
  .cal-controls {
    grid-template-columns: 1fr;
  }
}
</style>
