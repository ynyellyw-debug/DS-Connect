<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";
import { t } from "../i18n";
import { buildBipolarAreaPaths } from "../utils/diagramGeometry";
import ValStepper from "./ValStepper.vue";
import type {
  RcFilterConfig,
  SnapbackFilterConfig,
  StickOutput,
  WaveSample,
} from "../types";

const rcPosGradId = useId();
const rcNegGradId = useId();
const rcClipId = useId();
const scopeClipId = useId();

const props = defineProps<{
  sideLabel: string;
  rcFilter: RcFilterConfig;
  snapbackFilter: SnapbackFilterConfig;
  output: StickOutput;
  waveSamples: WaveSample[];
  interactive: boolean;
}>();

const emit = defineEmits<{
  (e: "sync", immediate: boolean): void;
  (e: "resetRc"): void;
  (e: "resetSnapback"): void;
  (e: "resetAllFilters"): void;
  (e: "resetStats"): void;
  (e: "simulateFlick"): void;
}>();

const MAX_POINTS = 180;
const zoomMode = ref<"center" | "full">("center");
const history = ref<WaveSample[]>([]);

watch(
  () => props.waveSamples,
  (chunk) => {
    if (!chunk || chunk.length === 0) return;
    const next = history.value.concat(chunk);
    history.value = next.length > MAX_POINTS ? next.slice(next.length - MAX_POINTS) : next;
  }
);

function resetView() {
  history.value = [];
  emit("resetStats");
}

// --- RC Velocity-Based Curve Graph (0..128 vel on X, -500..+500 RC value on Y) ---
const V_W = 300;
const V_H = 160;
const V_PAD_L = 34;
const V_PAD_R = 12;
const V_PAD_T = 12;
const V_PAD_B = 20;
const V_INNER_W = V_W - V_PAD_L - V_PAD_R;
const V_INNER_H = V_H - V_PAD_T - V_PAD_B;

const velSvgRef = ref<SVGSVGElement | null>(null);
const draggingNode = ref<"idle" | "p1" | "p2" | "max" | null>(null);

function velToX(vel: number): number {
  return V_PAD_L + (Math.max(0, Math.min(128, vel)) / 128) * V_INNER_W;
}

function rcToY(val: number): number {
  const norm = (500 - Math.max(-500, Math.min(500, val))) / 1000;
  return V_PAD_T + norm * V_INNER_H;
}

const sanitizedPts = computed(() => {
  const p1x = Math.max(1, Math.min(126, Math.round(props.rcFilter.p1_vel)));
  const p2x = Math.max(p1x + 1, Math.min(127, Math.round(props.rcFilter.p2_vel)));
  return [
    { id: "idle" as const, x: 0, y: props.rcFilter.idle_value, color: "var(--coral)" },
    { id: "p1" as const, x: p1x, y: props.rcFilter.p1_value, color: "var(--ice)" },
    { id: "p2" as const, x: p2x, y: props.rcFilter.p2_value, color: "var(--scope-ink)" },
    { id: "max" as const, x: 128, y: props.rcFilter.max_speed_value, color: "var(--warn)" },
  ];
});

const velocityCurvePolyline = computed(() =>
  sanitizedPts.value.map((p) => `${velToX(p.x).toFixed(1)},${rcToY(p.y).toFixed(1)}`).join(" ")
);

const velCurvePts = computed(() =>
  sanitizedPts.value.map((p) => ({ x: velToX(p.x), y: rcToY(p.y) }))
);

const rcBipolarArea = computed(() => buildBipolarAreaPaths(velCurvePts.value, rcToY(0)));
const velGridTicks = [32, 64, 96];

function startNodeDrag(node: "idle" | "p1" | "p2" | "max", evt: PointerEvent) {
  draggingNode.value = node;
  (evt.target as Element).setPointerCapture(evt.pointerId);
}

function moveNodeDrag(evt: PointerEvent) {
  if (!draggingNode.value || !velSvgRef.value) return;
  const rect = velSvgRef.value.getBoundingClientRect();
  const px = ((evt.clientX - rect.left) / rect.width) * V_W;
  const py = ((evt.clientY - rect.top) / rect.height) * V_H;
  const vel = Math.round(((px - V_PAD_L) / V_INNER_W) * 128);
  const val = Math.round(500 - ((py - V_PAD_T) / V_INNER_H) * 1000);
  const clampedVal = Math.max(-500, Math.min(500, val));

  if (draggingNode.value === "idle") {
    props.rcFilter.idle_value = clampedVal;
  } else if (draggingNode.value === "max") {
    props.rcFilter.max_speed_value = clampedVal;
  } else if (draggingNode.value === "p1") {
    props.rcFilter.p1_vel = Math.max(1, Math.min(props.rcFilter.p2_vel - 1, vel));
    props.rcFilter.p1_value = clampedVal;
  } else {
    props.rcFilter.p2_vel = Math.max(props.rcFilter.p1_vel + 1, Math.min(127, vel));
    props.rcFilter.p2_value = clampedVal;
  }
  emit("sync", false);
}

function endNodeDrag() {
  if (!draggingNode.value) return;
  draggingNode.value = null;
  emit("sync", true);
}

// --- Snapback effective envelope for oscilloscope guide bands ---
const snapbackEffective = computed(() => {
  if (props.snapbackFilter.mode === "simple") {
    const s = Math.min(100, Math.max(0, props.snapbackFilter.strength)) / 100;
    return {
      cutoffMs: 10 + s * 45,
      releaseThr: Math.max(0.15, Math.min(0.8, 0.52 - s * 0.28)),
      maxRebound: Math.max(0.1, Math.min(0.75, 0.22 + s * 0.43)),
    };
  }
  const sens = Math.min(100, Math.max(1, props.snapbackFilter.sensitivity)) / 100;
  return {
    cutoffMs: Math.min(50, Math.max(1, props.snapbackFilter.time_ticks)) * 3,
    releaseThr: Math.max(0.15, Math.min(0.8, 0.55 - sens * 0.35)),
    maxRebound: Math.max(0.1, Math.min(0.75, 0.2 + sens * 0.48)),
  };
});

const rcHint = computed(() => {
  if (!props.rcFilter.enabled) return "Disabled (Raw Bypass)";
  if (props.rcFilter.mode === "advanced") {
    return `Velocity-Based Active: Speed ${props.output.stick_velocity.toFixed(1)}/128 → RC ${props.output.effective_rc_value}`;
  }
  const val = props.rcFilter.filter_value;
  if (val === 0) return "Bypass (0 ms · 1:1 Raw)";
  if (val < 0) return `Inverse-RC Phase Lead (${val}) · Snappy De-Lag`;
  return `RC Low-Pass Smoothing (+${val}) · Anti-Tremor`;
});

// --- Snapback Oscilloscope ---
const W = 520;
const H = 185;
const MID = H / 2;

function normToY(norm: number): number {
  const scale = zoomMode.value === "center" ? 2.0 : 1.0;
  const clamped = Math.max(-1, Math.min(1, norm * scale));
  return MID - clamped * (H * 0.44);
}

function buildPolyline(selector: (s: WaveSample) => number): string {
  const pts = history.value;
  if (pts.length === 0) return `0,${MID} ${W},${MID}`;
  const startX = pts.length < MAX_POINTS ? W - ((pts.length - 1) / (MAX_POINTS - 1)) * W : 0;
  const step = W / (MAX_POINTS - 1);
  return pts
    .map((sample, i) => {
      const x = (startX + i * step).toFixed(1);
      const y = normToY(selector(sample) / 127).toFixed(1);
      return `${x},${y}`;
    })
    .join(" ");
}

const rawXLine = computed(() => buildPolyline((s) => s.rx));
const rawYLine = computed(() => buildPolyline((s) => s.ry));
const filtXLine = computed(() => buildPolyline((s) => s.fx));
const filtYLine = computed(() => buildPolyline((s) => s.fy));

function clampInt(val: number, min: number, max: number): number {
  if (Number.isNaN(val)) return min;
  return Math.max(min, Math.min(max, Math.round(val)));
}
</script>

<template>
  <div class="filter-workspace">
    <!-- RC FILTER SECTION -->
    <div class="filter-box">
      <div class="filter-head">
        <div class="filter-title-row">
          <span class="card-title" style="margin: 0">{{ sideLabel }} · RC Filter</span>
          <label class="checkbox-row" style="font-size: 11px; color: var(--muted)">
            <input type="checkbox" v-model="rcFilter.enabled" @change="emit('sync', true)" />
            <span>Active</span>
          </label>
        </div>
        <button class="btn btn-sm" @click="emit('resetRc')">Reset</button>
      </div>

      <div class="seg-group">
        <button
          class="seg-btn"
          :class="{ active: rcFilter.mode === 'simple' }"
          @click="rcFilter.mode = 'simple'; emit('sync', true)"
        >
          Simple
        </button>
        <button
          class="seg-btn"
          :class="{ active: rcFilter.mode === 'advanced' }"
          @click="rcFilter.mode = 'advanced'; emit('sync', true)"
        >
          Advanced (Velocity Curve)
        </button>
      </div>

      <template v-if="rcFilter.mode === 'simple'">
        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("filter.valueLabel") }}</span>
            <ValStepper
              :model-value="rcFilter.filter_value"
              :min="-500"
              :max="500"
              :step="1"
              @update:model-value="(v) => { rcFilter.filter_value = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            >
              <input
                type="number"
                class="num-input mono"
                min="-500"
                max="500"
                step="1"
                :value="rcFilter.filter_value"
                @change="
                  rcFilter.filter_value = clampInt(Number(($event.target as HTMLInputElement).value), -500, 500);
                  emit('sync', true);
                "
              />
            </ValStepper>
          </div>
          <input
            type="range"
            min="-500"
            max="500"
            step="1"
            v-model.number="rcFilter.filter_value"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
          <div class="tick-row mono">
            <span>-500 (Max Lead)</span>
            <span>0 (Raw)</span>
            <span>+500 (Smooth)</span>
          </div>
        </div>
      </template>

      <template v-else>
        <div class="rc-adv-split">
          <!-- Left: Velocity-Based Filter Curve Graph + Live Stick Velocity Bar -->
          <div class="vel-graph-col">
            <svg
              ref="velSvgRef"
              :viewBox="`0 0 ${V_W} ${V_H}`"
              class="vel-svg"
              @pointermove="moveNodeDrag"
              @pointerup="endNodeDrag"
              @pointercancel="endNodeDrag"
            >
              <defs>
                <linearGradient :id="rcPosGradId" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stop-color="var(--ice)" stop-opacity="0.28" />
                  <stop offset="100%" stop-color="var(--ice)" stop-opacity="0.03" />
                </linearGradient>
                <linearGradient :id="rcNegGradId" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stop-color="var(--coral)" stop-opacity="0.03" />
                  <stop offset="100%" stop-color="var(--coral)" stop-opacity="0.28" />
                </linearGradient>
                <clipPath :id="rcClipId">
                  <rect :x="V_PAD_L" :y="V_PAD_T" :width="V_INNER_W" :height="V_INNER_H" rx="2" />
                </clipPath>
              </defs>

              <rect x="0" y="0" :width="V_W" :height="V_H" fill="var(--scope-bg)" rx="3" />
              <rect
                :x="V_PAD_L"
                :y="V_PAD_T"
                :width="V_INNER_W"
                :height="V_INNER_H"
                fill="var(--scope-dish)"
                stroke="var(--scope-grid)"
                stroke-width="0.9"
                rx="2"
              />

              <g :clip-path="`url(#${rcClipId})`">
                <!-- Minor & Major Gridlines -->
                <line :x1="V_PAD_L" :y1="rcToY(250)" :x2="V_W - V_PAD_R" :y2="rcToY(250)" stroke="var(--scope-grid)" stroke-opacity="0.45" stroke-dasharray="2 3" />
                <line :x1="V_PAD_L" :y1="rcToY(-250)" :x2="V_W - V_PAD_R" :y2="rcToY(-250)" stroke="var(--scope-grid)" stroke-opacity="0.45" stroke-dasharray="2 3" />
                <line
                  v-for="vx in velGridTicks"
                  :key="'vg' + vx"
                  :x1="velToX(vx)"
                  :y1="V_PAD_T"
                  :x2="velToX(vx)"
                  :y2="V_H - V_PAD_B"
                  stroke="var(--scope-grid)"
                  stroke-opacity="0.55"
                />

                <!-- Shaded Bi-Polar RC Envelopes (+Smooth ice / -Lead coral) -->
                <path v-if="rcBipolarArea.posPath" :d="rcBipolarArea.posPath" :fill="`url(#${rcPosGradId})`" />
                <path v-if="rcBipolarArea.negPath" :d="rcBipolarArea.negPath" :fill="`url(#${rcNegGradId})`" />

                <!-- Zero Axis -->
                <line
                  :x1="V_PAD_L"
                  :y1="rcToY(0)"
                  :x2="V_W - V_PAD_R"
                  :y2="rcToY(0)"
                  stroke="var(--scope-dash)"
                  stroke-dasharray="3 3"
                />

                <!-- Live Stick Velocity Vertical Cursor -->
                <line
                  :x1="velToX(output.stick_velocity)"
                  :y1="V_PAD_T"
                  :x2="velToX(output.stick_velocity)"
                  :y2="V_H - V_PAD_B"
                  stroke="var(--ice)"
                  stroke-opacity="0.45"
                  stroke-dasharray="2 2"
                />
              </g>

              <!-- Axis & Velocity Tick Labels -->
              <text x="4" :y="rcToY(500) + 4" fill="var(--muted)" font-size="8.5" class="mono">500</text>
              <text x="16" :y="rcToY(0) + 3" fill="var(--scope-ink)" font-size="8.5" class="mono">0</text>
              <text x="2" :y="rcToY(-500) + 3" fill="var(--muted)" font-size="8.5" class="mono">-500</text>
              <text :x="V_PAD_L" :y="V_H - 5" fill="var(--muted)" font-size="8.5" class="mono">0</text>
              <text
                v-for="vx in velGridTicks"
                :key="'vt' + vx"
                :x="velToX(vx)"
                :y="V_H - 5"
                fill="var(--muted)"
                font-size="8.5"
                text-anchor="middle"
                class="mono"
              >
                {{ vx }}
              </text>
              <text :x="V_W - V_PAD_R" :y="V_H - 5" fill="var(--muted)" font-size="8.5" text-anchor="end" class="mono">128</text>

              <!-- Curve Polyline -->
              <polyline :points="velocityCurvePolyline" fill="none" stroke="var(--scope-ink)" stroke-width="2" stroke-linejoin="round" />

              <!-- Inline Operating HUD Tag -->
              <g>
                <rect :x="V_PAD_L + 5" :y="V_PAD_T + 4" width="114" height="15" rx="3" fill="var(--scope-bg)" fill-opacity="0.88" stroke="var(--scope-grid)" />
                <text :x="V_PAD_L + 10" :y="V_PAD_T + 14" fill="var(--scope-ink)" font-size="8" class="mono">
                  V{{ Math.round(output.stick_velocity) }} · RC {{ output.effective_rc_value >= 0 ? "+" : "" }}{{ Math.round(output.effective_rc_value) }}
                </text>
              </g>

              <!-- Live Operating Point + Halo -->
              <circle
                :cx="velToX(output.stick_velocity)"
                :cy="rcToY(output.effective_rc_value)"
                r="6.5"
                fill="var(--ice)"
                fill-opacity="0.2"
              />
              <circle
                :cx="velToX(output.stick_velocity)"
                :cy="rcToY(output.effective_rc_value)"
                r="3.4"
                fill="var(--scope-ink)"
                stroke="var(--ice)"
                stroke-width="1.5"
              />

              <!-- Draggable Control Nodes with Subtle Rings -->
              <g v-for="pt in sanitizedPts" :key="pt.id">
                <circle
                  :cx="velToX(pt.x)"
                  :cy="rcToY(pt.y)"
                  r="7.5"
                  fill="none"
                  :stroke="pt.color"
                  stroke-opacity="0.32"
                  stroke-width="1"
                />
                <circle
                  :cx="velToX(pt.x)"
                  :cy="rcToY(pt.y)"
                  r="4.8"
                  :fill="pt.color"
                  stroke="var(--scope-bg)"
                  stroke-width="1.5"
                  style="cursor: grab"
                  @pointerdown="startNodeDrag(pt.id, $event)"
                />
              </g>
            </svg>

            <div class="vel-meter-row mono">
              <span class="field-label" style="font-size: 11px">Stick Velocity</span>
              <div class="vel-bar-track">
                <div
                  class="vel-bar-fill"
                  :style="{ width: `${Math.min(100, (output.stick_velocity / 128) * 100)}%` }"
                ></div>
              </div>
              <span class="field-val" style="min-width: 34px; text-align: right">
                {{ Math.round(output.stick_velocity) }}
              </span>
            </div>
          </div>

          <!-- Right: Velocity-Based Filter 4-Row Controls -->
          <div class="vel-ctrl-col">
            <div class="card-title" style="margin-bottom: 2px">Velocity-Based Filter</div>

            <!-- Idle (0) -->
            <div class="vel-row">
              <span class="vel-tag tag-idle">Idle (0)</span>
              <span class="vel-axis-lbl">Y</span>
              <input
                type="range"
                min="-500"
                max="500"
                step="1"
                v-model.number="rcFilter.idle_value"
                @input="emit('sync', false)"
                @change="emit('sync', true)"
              />
              <ValStepper
                :model-value="rcFilter.idle_value"
                :min="-500"
                :max="500"
                :step="1"
                @update:model-value="(v) => { rcFilter.idle_value = v; emit('sync', false); }"
                @commit="emit('sync', true)"
              >
                <input
                  type="number"
                  class="num-input mono"
                  min="-500"
                  max="500"
                  step="1"
                  :value="rcFilter.idle_value"
                  @change="
                    rcFilter.idle_value = clampInt(Number(($event.target as HTMLInputElement).value), -500, 500);
                    emit('sync', true);
                  "
                />
              </ValStepper>
            </div>

            <!-- P1 -->
            <div class="vel-row vel-row-xy">
              <span class="vel-tag tag-p1">P1</span>
              <div class="xy-pair">
                <span class="vel-axis-lbl">X</span>
                <input
                  type="range"
                  min="1"
                  max="126"
                  step="1"
                  :value="rcFilter.p1_vel"
                  @input="
                    rcFilter.p1_vel = clampInt(Number(($event.target as HTMLInputElement).value), 1, rcFilter.p2_vel - 1);
                    emit('sync', false);
                  "
                  @change="emit('sync', true)"
                />
                <input
                  type="number"
                  class="num-input-sm mono"
                  min="1"
                  max="126"
                  step="1"
                  :value="rcFilter.p1_vel"
                  @change="
                    rcFilter.p1_vel = clampInt(Number(($event.target as HTMLInputElement).value), 1, rcFilter.p2_vel - 1);
                    emit('sync', true);
                  "
                />
              </div>
              <div class="xy-pair">
                <span class="vel-axis-lbl">Y</span>
                <input
                  type="range"
                  min="-500"
                  max="500"
                  step="1"
                  v-model.number="rcFilter.p1_value"
                  @input="emit('sync', false)"
                  @change="emit('sync', true)"
                />
                <input
                  type="number"
                  class="num-input mono"
                  min="-500"
                  max="500"
                  step="1"
                  :value="rcFilter.p1_value"
                  @change="
                    rcFilter.p1_value = clampInt(Number(($event.target as HTMLInputElement).value), -500, 500);
                    emit('sync', true);
                  "
                />
              </div>
            </div>

            <!-- P2 -->
            <div class="vel-row vel-row-xy">
              <span class="vel-tag tag-p2">P2</span>
              <div class="xy-pair">
                <span class="vel-axis-lbl">X</span>
                <input
                  type="range"
                  min="2"
                  max="127"
                  step="1"
                  :value="rcFilter.p2_vel"
                  @input="
                    rcFilter.p2_vel = clampInt(Number(($event.target as HTMLInputElement).value), rcFilter.p1_vel + 1, 127);
                    emit('sync', false);
                  "
                  @change="emit('sync', true)"
                />
                <input
                  type="number"
                  class="num-input-sm mono"
                  min="2"
                  max="127"
                  step="1"
                  :value="rcFilter.p2_vel"
                  @change="
                    rcFilter.p2_vel = clampInt(Number(($event.target as HTMLInputElement).value), rcFilter.p1_vel + 1, 127);
                    emit('sync', true);
                  "
                />
              </div>
              <div class="xy-pair">
                <span class="vel-axis-lbl">Y</span>
                <input
                  type="range"
                  min="-500"
                  max="500"
                  step="1"
                  v-model.number="rcFilter.p2_value"
                  @input="emit('sync', false)"
                  @change="emit('sync', true)"
                />
                <input
                  type="number"
                  class="num-input mono"
                  min="-500"
                  max="500"
                  step="1"
                  :value="rcFilter.p2_value"
                  @change="
                    rcFilter.p2_value = clampInt(Number(($event.target as HTMLInputElement).value), -500, 500);
                    emit('sync', true);
                  "
                />
              </div>
            </div>

            <!-- Max Speed (128) -->
            <div class="vel-row">
              <span class="vel-tag tag-max">Max (128)</span>
              <span class="vel-axis-lbl">Y</span>
              <input
                type="range"
                min="-500"
                max="500"
                step="1"
                v-model.number="rcFilter.max_speed_value"
                @input="emit('sync', false)"
                @change="emit('sync', true)"
              />
              <ValStepper
                :model-value="rcFilter.max_speed_value"
                :min="-500"
                :max="500"
                :step="1"
                @update:model-value="(v) => { rcFilter.max_speed_value = v; emit('sync', false); }"
                @commit="emit('sync', true)"
              >
                <input
                  type="number"
                  class="num-input mono"
                  min="-500"
                  max="500"
                  step="1"
                  :value="rcFilter.max_speed_value"
                  @change="
                    rcFilter.max_speed_value = clampInt(Number(($event.target as HTMLInputElement).value), -500, 500);
                    emit('sync', true);
                  "
                />
              </ValStepper>
            </div>

            <!-- Fine DSP Window & Noise Floor -->
            <div class="dsp-mini-row">
              <div class="field">
                <div class="field-row">
                  <span class="field-label" style="font-size: 11px">Time Window (τ)</span>
                  <ValStepper
                    :model-value="rcFilter.time_constant_ms"
                    :min="1"
                    :max="25"
                    :step="0.1"
                    :display="`${rcFilter.time_constant_ms.toFixed(1)} ms`"
                    @update:model-value="(v) => { rcFilter.time_constant_ms = v; emit('sync', false); }"
                    @commit="emit('sync', true)"
                  />
                </div>
                <input
                  type="range"
                  min="1"
                  max="25"
                  step="0.1"
                  v-model.number="rcFilter.time_constant_ms"
                  @input="emit('sync', false)"
                  @change="emit('sync', true)"
                />
              </div>
              <div class="field">
                <div class="field-row">
                  <span class="field-label" style="font-size: 11px">ADC Noise Floor</span>
                  <ValStepper
                    :model-value="rcFilter.micro_threshold"
                    :min="0"
                    :max="0.05"
                    :step="0.001"
                    :display="`${(rcFilter.micro_threshold * 100).toFixed(1)}%`"
                    @update:model-value="(v) => { rcFilter.micro_threshold = v; emit('sync', false); }"
                    @commit="emit('sync', true)"
                  />
                </div>
                <input
                  type="range"
                  min="0"
                  max="0.05"
                  step="0.001"
                  v-model.number="rcFilter.micro_threshold"
                  @input="emit('sync', false)"
                  @change="emit('sync', true)"
                />
              </div>
            </div>
          </div>
        </div>
      </template>

      <div class="brand-sub">{{ rcHint }}</div>
    </div>

    <!-- SNAPBACK FILTER + LIVE WAVEFORM OSCILLOSCOPE -->
    <div class="filter-box">
      <div class="filter-head">
        <div class="filter-title-row">
          <span class="card-title" style="margin: 0">Snapback Filter</span>
          <label class="checkbox-row" style="font-size: 11px; color: var(--muted)">
            <input type="checkbox" v-model="snapbackFilter.enabled" @change="emit('sync', true)" />
            <span>Active</span>
          </label>
          <span class="pill" :class="output.snapback_active ? 'warn' : 'info'">
            Blocked: {{ output.snapbacks_blocked }}
          </span>
        </div>
        <button class="btn btn-sm" @click="emit('resetSnapback')">Reset</button>
      </div>

      <div class="snap-split">
        <!-- Live Waveform Oscilloscope -->
        <div class="scope-card">
          <svg :viewBox="`0 0 ${W} ${H}`" class="scope-svg">
            <defs>
              <clipPath :id="scopeClipId">
                <rect x="0" y="0" :width="W" :height="H" rx="3" />
              </clipPath>
            </defs>

            <rect x="0" y="0" :width="W" :height="H" fill="var(--scope-bg)" rx="3" />
            <g :clip-path="`url(#${scopeClipId})`">
              <!-- Time Vertical Graticule -->
              <line v-for="tFrac in [0.25, 0.5, 0.75]" :key="'st' + tFrac" :x1="W * tFrac" y1="0" :x2="W * tFrac" :y2="H" stroke="var(--scope-grid)" stroke-opacity="0.45" />

              <!-- Safe Rebound & Release Guard Shaded Bands -->
              <template v-if="snapbackFilter.enabled">
                <rect
                  x="0"
                  :y="normToY(snapbackEffective.maxRebound)"
                  :width="W"
                  :height="Math.max(0, normToY(-snapbackEffective.maxRebound) - normToY(snapbackEffective.maxRebound))"
                  fill="var(--ok)"
                  fill-opacity="0.065"
                />
                <rect
                  x="0"
                  y="0"
                  :width="W"
                  :height="Math.max(0, normToY(snapbackEffective.releaseThr))"
                  fill="var(--warn)"
                  fill-opacity="0.045"
                />
                <rect
                  x="0"
                  :y="normToY(-snapbackEffective.releaseThr)"
                  :width="W"
                  :height="Math.max(0, H - normToY(-snapbackEffective.releaseThr))"
                  fill="var(--warn)"
                  fill-opacity="0.045"
                />
              </template>

              <line :x1="0" :y1="MID" :x2="W" :y2="MID" stroke="var(--scope-dash)" stroke-width="1" />
              <line :x1="0" :y1="normToY(0.25)" :x2="W" :y2="normToY(0.25)" stroke="var(--scope-grid)" stroke-dasharray="3 4" />
              <line :x1="0" :y1="normToY(-0.25)" :x2="W" :y2="normToY(-0.25)" stroke="var(--scope-grid)" stroke-dasharray="3 4" />

              <template v-if="snapbackFilter.enabled">
                <line :x1="0" :y1="normToY(snapbackEffective.maxRebound)" :x2="W" :y2="normToY(snapbackEffective.maxRebound)" stroke="var(--ok)" stroke-width="1" stroke-opacity="0.55" />
                <line :x1="0" :y1="normToY(-snapbackEffective.maxRebound)" :x2="W" :y2="normToY(-snapbackEffective.maxRebound)" stroke="var(--ok)" stroke-width="1" stroke-opacity="0.55" />
                <line :x1="0" :y1="normToY(snapbackEffective.releaseThr)" :x2="W" :y2="normToY(snapbackEffective.releaseThr)" stroke="var(--warn)" stroke-width="1" stroke-dasharray="4 4" stroke-opacity="0.5" />
                <line :x1="0" :y1="normToY(-snapbackEffective.releaseThr)" :x2="W" :y2="normToY(-snapbackEffective.releaseThr)" stroke="var(--warn)" stroke-width="1" stroke-dasharray="4 4" stroke-opacity="0.5" />
              </template>

              <polyline :points="rawXLine" fill="none" stroke="var(--coral)" stroke-opacity="0.3" stroke-width="1.2" />
              <polyline :points="rawYLine" fill="none" stroke="var(--ice)" stroke-opacity="0.3" stroke-width="1.2" />
              <polyline :points="filtXLine" fill="none" stroke="var(--coral)" stroke-width="1.9" />
              <polyline :points="filtYLine" fill="none" stroke="var(--ice)" stroke-width="1.9" />
            </g>

            <!-- Scale & Zoom Tags -->
            <text x="6" :y="normToY(0.25) + 3" fill="var(--muted)" font-size="8.2" class="mono">+25%</text>
            <text x="6" :y="MID - 3" fill="var(--scope-ink)" font-size="8.2" class="mono">0%</text>
            <text x="6" :y="normToY(-0.25) + 9" fill="var(--muted)" font-size="8.2" class="mono">-25%</text>
            <rect :x="W - 88" y="6" width="82" height="15" rx="3" fill="var(--scope-dish)" fill-opacity="0.88" stroke="var(--scope-grid)" />
            <text :x="W - 47" y="16.5" fill="var(--scope-ink)" font-size="8" text-anchor="middle" class="mono">
              {{ zoomMode === "center" ? "±50% FOCUS" : "±100% FULL" }}
            </text>
          </svg>

          <div class="scope-bar">
            <div class="scope-legend mono">
              <span style="color: var(--coral)">— X</span>
              <span style="color: var(--ice)">— Y</span>
              <span style="color: var(--muted)">Faint: Raw</span>
            </div>
            <div class="scope-actions">
              <button class="btn btn-sm" @click="zoomMode = zoomMode === 'center' ? 'full' : 'center'">
                {{ zoomMode === "center" ? "Zoom ±50%" : "Full ±100%" }}
              </button>
              <button v-if="interactive" class="btn btn-sm btn-primary" @click="emit('simulateFlick')">
                {{ t("filter.testFlick") }}
              </button>
              <button class="btn btn-sm" @click="resetView">{{ t("stickVis.reset") }}</button>
            </div>
          </div>

          <div class="scope-metrics-row mono">
            <div class="sm-cell">
              <span class="sm-k">{{ t("stick.rcFilter") }}</span>
              <span class="sm-v">{{ rcFilter.enabled ? (output.effective_rc_value >= 0 ? "+" : "") + Math.round(output.effective_rc_value) : "OFF" }}</span>
            </div>
            <div class="sm-cell">
              <span class="sm-k">Cutoff / Arm</span>
              <span class="sm-v">{{ snapbackEffective.cutoffMs.toFixed(0) }}ms · {{ Math.round(snapbackEffective.releaseThr * 100) }}%</span>
            </div>
            <div class="sm-cell">
              <span class="sm-k">Rebound Cap</span>
              <span class="sm-v" style="color: var(--ok)">≤{{ Math.round(snapbackEffective.maxRebound * 100) }}%</span>
            </div>
          </div>
        </div>

        <!-- Snapback Simple / Advanced Controls -->
        <div class="snap-controls">
          <div class="seg-group">
            <button
              class="seg-btn"
              :class="{ active: snapbackFilter.mode === 'simple' }"
              @click="snapbackFilter.mode = 'simple'; emit('sync', true)"
            >
              Simple
            </button>
            <button
              class="seg-btn"
              :class="{ active: snapbackFilter.mode === 'advanced' }"
              @click="snapbackFilter.mode = 'advanced'; emit('sync', true)"
            >
              Advanced
            </button>
          </div>

          <template v-if="snapbackFilter.mode === 'simple'">
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("filter.strength") }}</span>
                <ValStepper
                  :model-value="snapbackFilter.strength"
                  :min="0"
                  :max="100"
                  :step="1"
                  @update:model-value="(v) => { snapbackFilter.strength = v; if (v > 0) snapbackFilter.enabled = true; emit('sync', false); }"
                  @commit="emit('sync', true)"
                >
                  <input
                    type="number"
                    class="num-input mono"
                    min="0"
                    max="100"
                    step="1"
                    :value="snapbackFilter.strength"
                    @change="
                      snapbackFilter.strength = clampInt(Number(($event.target as HTMLInputElement).value), 0, 100);
                      if (snapbackFilter.strength > 0) snapbackFilter.enabled = true;
                      emit('sync', true);
                    "
                  />
                </ValStepper>
              </div>
              <input
                type="range"
                min="0"
                max="100"
                step="1"
                v-model.number="snapbackFilter.strength"
                @input="
                  if (snapbackFilter.strength > 0) snapbackFilter.enabled = true;
                  emit('sync', false);
                "
                @change="emit('sync', true)"
              />
              <div class="brand-sub mono">
                Cutoff {{ snapbackEffective.cutoffMs.toFixed(0) }} ms · Arm ≥{{ Math.round(snapbackEffective.releaseThr * 100) }}% · Cap ≤{{ Math.round(snapbackEffective.maxRebound * 100) }}%
              </div>
            </div>
          </template>

          <template v-else>
            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("filter.sensitivity") }}</span>
                <ValStepper
                  :model-value="snapbackFilter.sensitivity"
                  :min="1"
                  :max="100"
                  :step="1"
                  @update:model-value="(v) => { snapbackFilter.sensitivity = v; snapbackFilter.enabled = true; emit('sync', false); }"
                  @commit="emit('sync', true)"
                >
                  <input
                    type="number"
                    class="num-input mono"
                    min="1"
                    max="100"
                    step="1"
                    :value="snapbackFilter.sensitivity"
                    @change="
                      snapbackFilter.sensitivity = clampInt(Number(($event.target as HTMLInputElement).value), 1, 100);
                      snapbackFilter.enabled = true;
                      emit('sync', true);
                    "
                  />
                </ValStepper>
              </div>
              <input
                type="range"
                min="1"
                max="100"
                step="1"
                v-model.number="snapbackFilter.sensitivity"
                @input="snapbackFilter.enabled = true; emit('sync', false)"
                @change="emit('sync', true)"
              />
            </div>

            <div class="field">
              <div class="field-row">
                <span class="field-label">Time ({{ snapbackFilter.time_ticks * 3 }} ms cutoff)</span>
                <ValStepper
                  :model-value="snapbackFilter.time_ticks"
                  :min="1"
                  :max="50"
                  :step="1"
                  @update:model-value="(v) => { snapbackFilter.time_ticks = v; snapbackFilter.enabled = true; emit('sync', false); }"
                  @commit="emit('sync', true)"
                >
                  <input
                    type="number"
                    class="num-input mono"
                    min="1"
                    max="50"
                    step="1"
                    :value="snapbackFilter.time_ticks"
                    @change="
                      snapbackFilter.time_ticks = clampInt(Number(($event.target as HTMLInputElement).value), 1, 50);
                      snapbackFilter.enabled = true;
                      emit('sync', true);
                    "
                  />
                </ValStepper>
              </div>
              <input
                type="range"
                min="1"
                max="50"
                step="1"
                v-model.number="snapbackFilter.time_ticks"
                @input="snapbackFilter.enabled = true; emit('sync', false)"
                @change="emit('sync', true)"
              />
            </div>

            <div class="field">
              <div class="field-row">
                <span class="field-label">{{ t("filter.rcFilter") }}</span>
                <ValStepper
                  :model-value="snapbackFilter.rc_filter"
                  :min="0"
                  :max="100"
                  :step="1"
                  @update:model-value="(v) => { snapbackFilter.rc_filter = v; snapbackFilter.enabled = true; emit('sync', false); }"
                  @commit="emit('sync', true)"
                >
                  <input
                    type="number"
                    class="num-input mono"
                    min="0"
                    max="100"
                    step="1"
                    :value="snapbackFilter.rc_filter"
                    @change="
                      snapbackFilter.rc_filter = clampInt(Number(($event.target as HTMLInputElement).value), 0, 100);
                      snapbackFilter.enabled = true;
                      emit('sync', true);
                    "
                  />
                </ValStepper>
              </div>
              <input
                type="range"
                min="0"
                max="100"
                step="1"
                v-model.number="snapbackFilter.rc_filter"
                @input="snapbackFilter.enabled = true; emit('sync', false)"
                @change="emit('sync', true)"
              />
            </div>
          </template>
        </div>
      </div>
    </div>

    <div style="display: flex; justify-content: flex-end">
      <button class="btn" @click="emit('resetAllFilters')">Reset Filter Settings</button>
    </div>
  </div>
</template>

<style scoped>
.filter-workspace {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.filter-box {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 13px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.filter-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.filter-title-row {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.rc-adv-split {
  display: grid;
  grid-template-columns: 300px 1fr;
  gap: 14px;
  align-items: start;
}

.vel-graph-col {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.vel-svg {
  width: 100%;
  height: auto;
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  display: block;
  touch-action: none;
  user-select: none;
}

.vel-meter-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.vel-bar-track {
  flex: 1;
  height: 4px;
  background: var(--slider-track);
  border-radius: 99px;
  overflow: hidden;
}

.vel-bar-fill {
  height: 100%;
  background: var(--coral);
  transition: transform 0.06s linear;
}

.vel-ctrl-col {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.vel-row {
  display: grid;
  grid-template-columns: 76px 14px 1fr auto;
  align-items: center;
  gap: 6px;
}

.vel-row-xy {
  grid-template-columns: 76px 1fr 1.15fr;
}

.xy-pair {
  display: grid;
  grid-template-columns: 14px 1fr 56px;
  align-items: center;
  gap: 5px;
}

.vel-tag {
  font-family: var(--mono);
  font-size: 10.5px;
  font-weight: 500;
  padding: 2px 6px;
  border-radius: var(--radius-ctrl);
  text-align: center;
  border: 1px solid var(--line);
  background: var(--well);
}

.tag-idle {
  color: var(--coral);
}
.tag-p1 {
  color: var(--ice);
}
.tag-p2 {
  color: var(--text);
}
.tag-max {
  color: var(--warn);
}

.vel-axis-lbl {
  font-size: 11px;
  color: var(--muted);
  text-align: center;
}

.dsp-mini-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
  margin-top: 2px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
}

.snap-split {
  display: grid;
  grid-template-columns: 1.15fr 1fr;
  gap: 12px;
  align-items: start;
}

.scope-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.scope-svg {
  width: 100%;
  height: auto;
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  display: block;
}

.scope-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  flex-wrap: wrap;
}

.scope-legend {
  display: flex;
  gap: 10px;
  font-size: 10px;
}

.scope-actions {
  display: flex;
  gap: 6px;
}

.scope-metrics-row {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 6px;
  padding-top: 4px;
}

.sm-cell {
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  padding: 6px 8px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.sm-k {
  font-size: 9.5px;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.sm-v {
  font-size: 11px;
  font-weight: 600;
  color: var(--text);
}

.snap-controls {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.num-input,
.num-input-sm {
  width: 64px;
  background: var(--panel);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 3px 6px;
  text-align: right;
  font-size: 11.5px;
  color: var(--text);
}

.num-input-sm {
  width: 52px;
}

.btn-sm {
  padding: 3px 8px;
  font-size: 11px;
}

@media (max-width: 1120px) {
  .rc-adv-split,
  .snap-split {
    grid-template-columns: 1fr;
  }
}
</style>
