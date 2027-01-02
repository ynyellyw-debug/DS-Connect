<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { t } from "../i18n";
import HairlineConsole from "./HairlineConsole.vue";
import ValStepper from "./ValStepper.vue";
import type { LightbarConfig, LightbarMode, TelemetryFrame } from "../types";

const props = defineProps<{
  config: LightbarConfig;
  telemetry?: TelemetryFrame | null;
  appliedFlashKey: string;
}>();

const emit = defineEmits<{
  (e: "sync", immediate: boolean): void;
  (e: "notify", message: string, flashKey?: string): void;
  (e: "inspect-zone", zone: "r-aim" | "l-stick" | "dsp" | "triggers" | "bumpers"): void;
}>();

const MODES: Array<{ id: LightbarMode; labelKey: "lb.modeStatic" | "lb.modeBreathing" | "lb.modeRainbow" | "lb.modeDualPulse" | "lb.modeReactive" | "lb.modeOff"; group: "Static" | "Dynamic" | "Off" }> = [
  { id: "static", labelKey: "lb.modeStatic", group: "Static" },
  { id: "breathing", labelKey: "lb.modeBreathing", group: "Dynamic" },
  { id: "rainbow", labelKey: "lb.modeRainbow", group: "Dynamic" },
  { id: "dual_pulse", labelKey: "lb.modeDualPulse", group: "Dynamic" },
  { id: "reactive_aim", labelKey: "lb.modeReactive", group: "Dynamic" },
  { id: "off", labelKey: "lb.modeOff", group: "Off" },
];

const SWATCHES: Array<{ label: string; rgb: [number, number, number]; hex: string }> = [
  { label: "Ice Cyan", rgb: [56, 189, 248], hex: "#38bdf8" },
  { label: "PS5 Blue", rgb: [0, 85, 255], hex: "#0055ff" },
  { label: "Crimson", rgb: [252, 87, 94], hex: "#fc575e" },
  { label: "Emerald", rgb: [34, 197, 94], hex: "#22c55e" },
  { label: "Amber", rgb: [245, 158, 11], hex: "#f59e0b" },
  { label: "Violet", rgb: [139, 92, 246], hex: "#8b5cf6" },
  { label: "Magenta", rgb: [236, 72, 153], hex: "#ec4899" },
  { label: "Snow White", rgb: [248, 250, 252], hex: "#f8fafc" },
];

const LED_BITS = [
  { label: "P1", bit: 0x01 },
  { label: "P2", bit: 0x02 },
  { label: "Ctr", bit: 0x04 },
  { label: "P4", bit: 0x08 },
  { label: "P5", bit: 0x10 },
];

function rgbToHex(rgb: [number, number, number]): string {
  return (
    "#" +
    rgb
      .map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, "0"))
      .join("")
  );
}

function hexToRgb(hex: string): [number, number, number] {
  const n = parseInt(hex.replace("#", "").slice(0, 6), 16);
  if (!Number.isFinite(n)) return [56, 189, 248];
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function hsvToRgb(hueDeg: number, s: number, v: number): [number, number, number] {
  const h = (((hueDeg % 360) + 360) % 360) / 60;
  const c = v * s;
  const x = c * (1 - Math.abs((h % 2) - 1));
  const m = v - c;
  let r1 = 0, g1 = 0, b1 = 0;
  if (h < 1) [r1, g1, b1] = [c, x, 0];
  else if (h < 2) [r1, g1, b1] = [x, c, 0];
  else if (h < 3) [r1, g1, b1] = [0, c, x];
  else if (h < 4) [r1, g1, b1] = [0, x, c];
  else if (h < 5) [r1, g1, b1] = [x, 0, c];
  else [r1, g1, b1] = [c, 0, x];
  return [Math.round((r1 + m) * 255), Math.round((g1 + m) * 255), Math.round((b1 + m) * 255)];
}

const clockSecs = ref(0);
let previewRaf = 0;
let startMs = performance.now();
let lastTickMs = 0;

function isDynamicMode(mode: LightbarMode): boolean {
  return mode === "breathing" || mode === "rainbow" || mode === "dual_pulse";
}

function stopPreviewRaf() {
  if (previewRaf) {
    cancelAnimationFrame(previewRaf);
    previewRaf = 0;
  }
}

function tickPreview(now: number) {
  previewRaf = 0;
  if (document.hidden || !isDynamicMode(props.config.mode)) return;
  if (now - lastTickMs >= 32) {
    lastTickMs = now;
    clockSecs.value = (now - startMs) / 1000;
  }
  previewRaf = requestAnimationFrame(tickPreview);
}

function syncPreviewRaf() {
  if (!document.hidden && isDynamicMode(props.config.mode)) {
    if (!previewRaf) {
      lastTickMs = 0;
      previewRaf = requestAnimationFrame(tickPreview);
    }
  } else {
    stopPreviewRaf();
  }
}

watch(() => props.config.mode, syncPreviewRaf);

onMounted(() => {
  startMs = performance.now();
  document.addEventListener("visibilitychange", syncPreviewRaf);
  syncPreviewRaf();
});

onUnmounted(() => {
  document.removeEventListener("visibilitychange", syncPreviewRaf);
  stopPreviewRaf();
});

const livePreviewRgb = computed<[number, number, number]>(() => {
  const c = props.config;
  const bright = Math.max(10, Math.min(100, c.brightness_pct)) / 100;
  const speed = Math.max(10, Math.min(100, c.speed_pct)) / 100;
  const t = clockSecs.value;
  if (c.mode === "off") return [0, 0, 0];
  if (c.mode === "static") {
    return [Math.round(c.color[0] * bright), Math.round(c.color[1] * bright), Math.round(c.color[2] * bright)];
  }
  if (c.mode === "breathing") {
    const hz = 0.22 + speed * 0.95;
    const wave = 0.5 - 0.5 * Math.cos(Math.PI * 2 * hz * t);
    const f = bright * (0.12 + 0.88 * wave);
    return [Math.round(c.color[0] * f), Math.round(c.color[1] * f), Math.round(c.color[2] * f)];
  }
  if (c.mode === "dual_pulse") {
    const hz = 0.25 + speed * 1.1;
    const wave = 0.5 - 0.5 * Math.cos(Math.PI * 2 * hz * t);
    return [
      Math.round((c.color[0] * (1 - wave) + c.secondary[0] * wave) * bright),
      Math.round((c.color[1] * (1 - wave) + c.secondary[1] * wave) * bright),
      Math.round((c.color[2] * (1 - wave) + c.secondary[2] * wave) * bright),
    ];
  }
  if (c.mode === "rainbow") {
    const deg = t * (24 + speed * 150);
    return hsvToRgb(deg, 0.92, bright);
  }
  const fire = !!props.telemetry?.right_trigger_out?.held_actuated || !!props.telemetry?.right_bumper_out?.held_pressed;
  const ads = !!props.telemetry?.left_trigger_out?.held_actuated || !!props.telemetry?.left_bumper_out?.held_pressed;
  if (fire) return [Math.round(c.secondary[0] * bright), Math.round(c.secondary[1] * bright), Math.round(c.secondary[2] * bright)];
  const f = ads ? bright : bright * 0.42;
  return [Math.round(c.color[0] * f), Math.round(c.color[1] * f), Math.round(c.color[2] * f)];
});

const primaryHex = computed(() => rgbToHex(props.config.color));
const secondaryHex = computed(() => rgbToHex(props.config.secondary));
const previewHex = computed(() => rgbToHex(livePreviewRgb.value));
const isDynamic = computed(() => props.config.mode !== "static" && props.config.mode !== "off");
const hasSpeed = computed(() => props.config.mode === "breathing" || props.config.mode === "rainbow" || props.config.mode === "dual_pulse");

function setMode(mode: LightbarMode) {
  props.config.mode = mode;
  emit("sync", true);
  const found = MODES.find((m) => m.id === mode);
  emit("notify", `${t("lb.modeTitle")}: ${found ? t(found.labelKey) : mode}`);
}

function setPrimaryRgb(rgb: [number, number, number], immediate: boolean) {
  props.config.color = rgb;
  if (props.config.mode === "off") props.config.mode = "static";
  emit("sync", immediate);
}

function setSecondaryRgb(rgb: [number, number, number], immediate: boolean) {
  props.config.secondary = rgb;
  emit("sync", immediate);
}

function togglePlayerBit(bit: number) {
  props.config.player_leds ^= bit;
  emit("sync", true);
}

function applyPreset(
  id: "ps5_blue" | "crimson" | "ice_cyan" | "rainbow" | "breathing" | "dual_pulse" | "reactive" | "off"
) {
  const c = props.config;
  if (id === "ps5_blue") {
    c.mode = "static";
    c.color = [0, 85, 255];
    c.brightness_pct = 90;
    c.player_leds = 0x04;
  } else if (id === "crimson") {
    c.mode = "static";
    c.color = [252, 87, 94];
    c.brightness_pct = 90;
    c.player_leds = 0x04;
  } else if (id === "ice_cyan") {
    c.mode = "static";
    c.color = [56, 189, 248];
    c.brightness_pct = 85;
    c.player_leds = 0x04;
  } else if (id === "rainbow") {
    c.mode = "rainbow";
    c.brightness_pct = 85;
    c.speed_pct = 55;
    c.player_leds = 0x1F;
  } else if (id === "breathing") {
    c.mode = "breathing";
    c.color = [56, 189, 248];
    c.brightness_pct = 90;
    c.speed_pct = 45;
  } else if (id === "dual_pulse") {
    c.mode = "dual_pulse";
    c.color = [56, 189, 248];
    c.secondary = [236, 72, 153];
    c.brightness_pct = 90;
    c.speed_pct = 50;
  } else if (id === "reactive") {
    c.mode = "reactive_aim";
    c.color = [56, 189, 248];
    c.secondary = [252, 87, 94];
    c.brightness_pct = 95;
  } else {
    c.mode = "off";
    c.player_leds = 0x00;
  }
  emit("sync", true);
  emit("notify", `Lightbar Preset Applied`, `lightbar-preset:${id}`);
}
</script>

<template>
  <div class="bench-workspace">
    <section class="strip">
      <div class="strip-block">
        <div class="card-title">
          <span>{{ t("lb.modeTitle") }}</span>
          <span class="field-val" :style="{ color: isDynamic ? 'var(--ice)' : 'var(--coral)' }">
            {{ config.mode === "off" ? t("lb.offTag") : isDynamic ? t("lb.dynamicTag") : t("lb.staticTag") }}
          </span>
        </div>
        <div class="mode-grid">
          <button
            v-for="m in MODES"
            :key="m.id"
            type="button"
            class="seg-btn"
            :class="{ active: config.mode === m.id }"
            @click="setMode(m.id)"
          >
            {{ t(m.labelKey) }}
          </button>
        </div>
        <div class="brand-sub" v-if="config.mode === 'reactive_aim'">
          {{ t("lb.reactiveDesc") }}
        </div>
      </div>

      <div class="strip-block" v-if="config.mode !== 'off' && config.mode !== 'rainbow'">
        <div class="card-title">
          <span>{{ config.mode === "reactive_aim" ? t("lb.idleAdsColor") : t("lb.colorTitle") }}</span>
          <span class="field-val mono">{{ primaryHex }}</span>
        </div>
        <div class="led-swatch-row">
          <button
            v-for="sw in SWATCHES"
            :key="sw.label"
            type="button"
            class="led-swatch"
            :title="sw.label"
            :class="{ active: primaryHex === sw.hex }"
            :style="{ background: sw.hex }"
            @click="setPrimaryRgb([...sw.rgb], true)"
          />
          <label class="picker-pill">
            <span>Custom</span>
            <input
              type="color"
              aria-label="Primary DualSense lightbar color"
              :value="primaryHex"
              @input="setPrimaryRgb(hexToRgb(($event.target as HTMLInputElement).value), false)"
              @change="emit('sync', true)"
            />
          </label>
        </div>
      </div>

      <div class="strip-block" v-if="config.mode === 'dual_pulse' || config.mode === 'reactive_aim'">
        <div class="card-title">
          <span>{{ config.mode === "reactive_aim" ? t("lb.firingColor") : t("lb.secondaryPulseColor") }}</span>
          <span class="field-val mono">{{ secondaryHex }}</span>
        </div>
        <div class="led-swatch-row">
          <button
            v-for="sw in SWATCHES"
            :key="sw.label"
            type="button"
            class="led-swatch"
            :title="sw.label"
            :class="{ active: secondaryHex === sw.hex }"
            :style="{ background: sw.hex }"
            @click="setSecondaryRgb([...sw.rgb], true)"
          />
          <label class="picker-pill">
            <span>Custom</span>
            <input
              type="color"
              aria-label="Secondary DualSense lightbar color"
              :value="secondaryHex"
              @input="setSecondaryRgb(hexToRgb(($event.target as HTMLInputElement).value), false)"
              @change="emit('sync', true)"
            />
          </label>
        </div>
      </div>

      <div class="strip-block" v-if="config.mode !== 'off'">
        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("lb.brightness") }}</span>
            <ValStepper
              :model-value="Math.round(config.brightness_pct)"
              :min="10"
              :max="100"
              :step="1"
              :display="`${Math.round(config.brightness_pct)}%`"
              @update:model-value="(v) => { config.brightness_pct = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="10"
            max="100"
            step="1"
            v-model.number="config.brightness_pct"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>

        <div class="field" v-if="hasSpeed">
          <div class="field-row">
            <span class="field-label">{{ t("lb.speed") }}</span>
            <ValStepper
              :model-value="Math.round(config.speed_pct)"
              :min="10"
              :max="100"
              :step="1"
              :display="`${Math.round(config.speed_pct)}%`"
              @update:model-value="(v) => { config.speed_pct = v; emit('sync', false); }"
              @commit="emit('sync', true)"
            />
          </div>
          <input
            type="range"
            min="10"
            max="100"
            step="1"
            v-model.number="config.speed_pct"
            @input="emit('sync', false)"
            @change="emit('sync', true)"
          />
        </div>
      </div>

      <div class="strip-block">
        <div class="card-title">
          <span>{{ t("lb.playerLedsTitle") }}</span>
          <span class="field-val mono">0x{{ config.player_leds.toString(16).padStart(2, "0") }}</span>
        </div>
        <div class="player-dots">
          <button
            v-for="dot in LED_BITS"
            :key="dot.bit"
            type="button"
            class="seg-btn"
            :class="{ active: (config.player_leds & dot.bit) !== 0 }"
            @click="togglePlayerBit(dot.bit)"
          >
            {{ dot.label }}
          </button>
        </div>
        <div class="preset-chips" style="margin-top: 4px">
          <button type="button" class="btn" @click="config.player_leds = 0x04; emit('sync', true)">{{ t("lb.center1p") }}</button>
          <button type="button" class="btn" @click="config.player_leds = 0x1F; emit('sync', true)">{{ t("lb.all5") }}</button>
          <button type="button" class="btn" @click="config.player_leds = 0x00; emit('sync', true)">{{ t("lb.modeOff") }}</button>
        </div>
      </div>
    </section>

    <section class="oled-stage">
      <div class="card-title">
        <span>{{ t("lb.previewTitle") }} ({{ telemetry?.connected ? "USB/BT" : "Preview" }})</span>
        <span class="live-rgb-pill mono">
          <span class="live-rgb-dot" :style="{ background: config.mode === 'off' ? 'transparent' : previewHex }"></span>
          {{ config.mode === "off" ? "OFF" : previewHex.toUpperCase() }}
        </span>
      </div>

      <HairlineConsole
        :telemetry="telemetry"
        :lightbar-rgb="livePreviewRgb"
        @select-zone="(z) => emit('inspect-zone', z)"
      />

      <div class="preset-bar">
        <span class="field-label" style="font-weight: 600">{{ t("lb.presetsTitle") }}</span>
        <div class="preset-chips">
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'static' && primaryHex === '#0055ff', 'just-applied': appliedFlashKey === 'lightbar-preset:ps5_blue' }" @click="applyPreset('ps5_blue')">PS5 Classic Blue</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'static' && primaryHex === '#fc575e', 'just-applied': appliedFlashKey === 'lightbar-preset:crimson' }" @click="applyPreset('crimson')">Static Crimson</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'static' && primaryHex === '#38bdf8', 'just-applied': appliedFlashKey === 'lightbar-preset:ice_cyan' }" @click="applyPreset('ice_cyan')">Static Ice Cyan</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'rainbow', 'just-applied': appliedFlashKey === 'lightbar-preset:rainbow' }" @click="applyPreset('rainbow')">Dynamic Rainbow</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'breathing', 'just-applied': appliedFlashKey === 'lightbar-preset:breathing' }" @click="applyPreset('breathing')">Dynamic Breathing</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'dual_pulse', 'just-applied': appliedFlashKey === 'lightbar-preset:dual_pulse' }" @click="applyPreset('dual_pulse')">Dynamic Dual Pulse</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'reactive_aim', 'just-applied': appliedFlashKey === 'lightbar-preset:reactive' }" @click="applyPreset('reactive')">Reactive ADS/Fire</button>
          <button type="button" class="btn" :class="{ 'btn-primary': config.mode === 'off', 'just-applied': appliedFlashKey === 'lightbar-preset:off' }" @click="applyPreset('off')">LED Off</button>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.mode-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px;
}

.led-swatch-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.led-swatch {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 2px solid var(--line-hi);
  cursor: pointer;
  padding: 0;
  transition: transform var(--dur-fast) var(--ease-ui), border-color var(--dur-fast) var(--ease-ui);
}

.led-swatch:hover {
  transform: scale(1.1);
}

.led-swatch.active {
  border-color: var(--text);
  transform: scale(1.12);
}

.picker-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 3px 8px;
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  background: var(--panel);
  color: var(--muted);
  font-size: 11px;
  cursor: pointer;
}

.picker-pill input[type="color"] {
  width: 16px;
  height: 16px;
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
}

.player-dots {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 6px;
}

.live-rgb-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 3px 9px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: var(--well);
  font-size: 11px;
  color: var(--text);
}

.live-rgb-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  border: 1px solid var(--line-hi);
}
</style>
