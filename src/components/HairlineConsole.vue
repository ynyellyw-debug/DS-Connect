<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { t } from "../i18n";
import {
  CAMERA_PRESETS,
  DualSenseStage,
  readDS5ThemeLook,
  type CameraPreset,
  type CameraPresetId,
  type DS5Zone,
} from "../hairline/ds5ThreeStage";
import type { TelemetryFrame } from "../types";

const props = defineProps<{
  telemetry?: TelemetryFrame | null;
  lightbarRgb?: [number, number, number] | null;
}>();

const emit = defineEmits<{
  (e: "select-zone", zone: "r-aim" | "l-stick" | "dsp" | "triggers" | "bumpers"): void;
}>();

const stageRef = ref<HTMLDivElement | null>(null);
const canvasRef = ref<HTMLCanvasElement | null>(null);
const readoutText = ref("loading 3d...");
const activePreset = ref<CameraPresetId | "custom">("hero");
const isLoaded = ref(false);
const webglError = ref("");

let stageCtrl: DualSenseStage | null = null;
let themeObserver: MutationObserver | null = null;

const ZONE_LABELS: Record<DS5Zone, string> = {
  none: "360° drag to orbit",
  l2: "l2 trigger",
  r2: "r2 trigger",
  l1: "l1 bumper",
  r1: "r1 bumper",
  "l-stick": "l3 move stick",
  "r-aim": "r3 aim stick",
  touchpad: "touchpad / dsp",
  dpad: "d-pad",
  buttons: "action keys",
};

function pushTelemetry() {
  if (!stageCtrl) return;
  stageCtrl.setLightbarRgb(props.lightbarRgb ?? props.telemetry?.lightbar_rgb ?? null);
  const t = props.telemetry;
  if (!t || !t.connected) {
    stageCtrl.setLiveInput({ lx: 0, ly: 0, rx: 0, ry: 0, l2: 0, r2: 0, l1: false, r1: false, rawButtons: 0x0008, rawSpecial: 0 });
    return;
  }
  const nlx = (t.raw_lx - 128) / 128;
  const nly = (t.raw_ly - 128) / 128;
  const nrx = (t.raw_rx - 128) / 128;
  const nry = (t.raw_ry - 128) / 128;
  stageCtrl.setLiveInput({
    lx: Math.abs(nlx) > 0.03 ? nlx : 0,
    ly: Math.abs(nly) > 0.03 ? nly : 0,
    rx: Math.abs(nrx) > 0.03 ? nrx : 0,
    ry: Math.abs(nry) > 0.03 ? nry : 0,
    l2: (t.raw_l2 ?? 0) / 255,
    r2: (t.raw_r2 ?? 0) / 255,
    l1: !!t.left_bumper_out?.out_pressed,
    r1: !!t.right_bumper_out?.out_pressed,
    rawButtons: t.raw_buttons ?? 0x0008,
    rawSpecial: t.raw_special ?? 0,
  });
}

watch(
  () => [props.lightbarRgb, props.telemetry?.lightbar_rgb],
  () => {
    stageCtrl?.setLightbarRgb(props.lightbarRgb ?? props.telemetry?.lightbar_rgb ?? null);
  },
  { deep: true }
);

watch(
  () => [
    props.telemetry?.connected,
    props.telemetry?.raw_lx,
    props.telemetry?.raw_ly,
    props.telemetry?.raw_rx,
    props.telemetry?.raw_ry,
    props.telemetry?.raw_l2,
    props.telemetry?.raw_r2,
    props.telemetry?.left_bumper_out?.out_pressed,
    props.telemetry?.right_bumper_out?.out_pressed,
    props.telemetry?.raw_buttons,
    props.telemetry?.raw_special,
  ],
  pushTelemetry
);

function selectPreset(preset: CameraPreset) {
  activePreset.value = preset.id;
  stageCtrl?.flyToPreset(preset);
  readoutText.value = `${preset.label.toLowerCase()} view`;
}

onMounted(() => {
  const container = stageRef.value;
  const canvas = canvasRef.value;
  if (!container || !canvas) return;

  try {
    stageCtrl = new DualSenseStage(container, canvas, readDS5ThemeLook(container), {
      onLoaded: () => {
        isLoaded.value = true;
        readoutText.value = "3/4 view · drag to rotate";
        pushTelemetry();
      },
      onError: () => {
        webglError.value = "3D model unavailable";
        readoutText.value = "load error";
      },
      onHoverZone: (z) => {
        readoutText.value = z === "none" ? (activePreset.value === "custom" ? "360° drag to orbit" : `${activePreset.value} view`) : ZONE_LABELS[z];
      },
      onOrbitChange: (yaw, pitch) => {
        activePreset.value = "custom";
        readoutText.value = `orbit ${yaw}° / ${pitch}°`;
      },
      onClickZone: (z) => {
        if (z === "r-aim") emit("select-zone", "r-aim");
        else if (z === "l-stick") emit("select-zone", "l-stick");
        else if (z === "touchpad") emit("select-zone", "dsp");
        else if (z === "l2" || z === "r2") emit("select-zone", "triggers");
        else if (z === "l1" || z === "r1") emit("select-zone", "bumpers");
      },
    });

    themeObserver = new MutationObserver(() => {
      if (stageCtrl && container) {
        stageCtrl.setThemeLook(readDS5ThemeLook(container));
      }
    });
    themeObserver.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-theme", "data-surface", "style", "class"],
    });
  } catch {
    webglError.value = "WebGL unavailable";
    readoutText.value = "webgl unavailable";
  }
});

onUnmounted(() => {
  if (themeObserver) themeObserver.disconnect();
  if (stageCtrl) stageCtrl.dispose();
  stageCtrl = null;
});
</script>

<template>
  <figure class="hl-stage-wrap">
    <div
      ref="stageRef"
      data-hairline
      class="hl-canvas"
      tabindex="0"
      aria-label="Interactive 3D PS5 DualSense hardware viewer (drag to rotate)"
      @dblclick="selectPreset(CAMERA_PRESETS[0])"
    >
      <canvas ref="canvasRef" class="ds5-canvas-el" aria-hidden="true" />
      <div v-if="!isLoaded && !webglError" class="ds5-status mono">Loading 3D DualSense...</div>
      <div v-else-if="webglError" class="ds5-status mono">{{ webglError }}</div>
      <div class="cam-strip" @pointerdown.stop>
        <button
          v-for="p in CAMERA_PRESETS"
          :key="p.id"
          type="button"
          class="cam-chip"
          :class="{ active: activePreset === p.id }"
          @click="selectPreset(p)"
        >
          {{ p.label }}
        </button>
      </div>
    </div>
    <figcaption class="hl-caption mono">
      <span title="Model: PS5 Controller by Taohid Animation (CC BY 4.0)">{{ t("hl.dragOrbit") }}</span>
      <span class="hl-readout">{{ readoutText }}</span>
    </figcaption>
  </figure>
</template>

<style scoped>
.hl-stage-wrap {
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.hl-canvas {
  position: relative;
  width: 100%;
  aspect-ratio: 10 / 7;
  background: radial-gradient(ellipse 68% 48% at 50% 6%, var(--line-hi), transparent 72%), var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  cursor: grab;
  overflow: hidden;
  touch-action: none;
  user-select: none;
}

.hl-canvas:active {
  cursor: grabbing;
}

.ds5-canvas-el {
  display: block;
  width: 100%;
  height: 100%;
}

.ds5-status {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 11px;
  color: var(--muted);
  pointer-events: none;
}

.cam-strip {
  position: absolute;
  right: 8px;
  bottom: 8px;
  display: inline-flex;
  gap: 4px;
  padding: 3px;
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
}

.cam-chip {
  background: transparent;
  border: none;
  color: var(--muted);
  font-size: 10.5px;
  font-weight: 500;
  padding: 3px 7px;
  border-radius: calc(var(--radius-ctrl) - 2px);
  cursor: pointer;
  transition: color var(--dur-fast) var(--ease-ui), background-color var(--dur-fast) var(--ease-ui);
}

.cam-chip:hover {
  color: var(--text);
}

.cam-chip.active {
  background: var(--coral-soft);
  color: var(--coral);
}

.hl-caption {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 11px;
  color: var(--muted);
  padding: 0 2px;
}

.hl-readout {
  color: var(--coral);
  font-weight: 500;
}
</style>
