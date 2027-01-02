<script setup lang="ts">
import { computed, useId } from "vue";
import { t } from "../i18n";
import type { TelemetryFrame } from "../types";
import {
  buildHeroPressedState,
  clampNorm,
  computeStickCapOffset,
  computeTriggerFillPct,
  resolveHeroLedHex,
} from "../utils/heroStageGeometry";

const uid = useId();

const props = withDefaults(
  defineProps<{
    telemetry: TelemetryFrame | null;
    connected?: boolean;
  }>(),
  {
    connected: false,
  }
);

const emit = defineEmits<{
  "inspect-zone": [zone: "l-stick" | "r-aim" | "triggers" | "bumpers" | "lightbar"];
}>();

const stageState = computed(() => {
  const frame = props.telemetry;
  const lx = clampNorm(frame?.left_out?.out_norm_x);
  const ly = clampNorm(frame?.left_out?.out_norm_y);
  const rx = clampNorm(frame?.right_out?.out_norm_x);
  const ry = clampNorm(frame?.right_out?.out_norm_y);
  const lOff = computeStickCapOffset(lx, ly, 7.5);
  const rOff = computeStickCapOffset(rx, ry, 7.5);
  const l2Pct = computeTriggerFillPct(frame?.left_trigger_out?.out_norm);
  const r2Pct = computeTriggerFillPct(frame?.right_trigger_out?.out_norm);
  const btn = buildHeroPressedState(frame?.raw_buttons ?? 0x0008, frame?.raw_special ?? 0);
  const ledCss = resolveHeroLedHex(frame?.lightbar_rgb, "#e5484d");
  const ledOn = !!frame?.lightbar_rgb && frame.lightbar_rgb.some((c) => c > 0);
  const lMoved = Math.hypot(lx, ly) > 0.04;
  const rMoved = Math.hypot(rx, ry) > 0.04;

  return {
    lxPx: lOff.dx,
    lyPx: lOff.dy,
    rxPx: rOff.dx,
    ryPx: rOff.dy,
    l2Pct,
    r2Pct,
    l2Active: l2Pct > 2 || btn.l2Btn,
    r2Active: r2Pct > 2 || btn.r2Btn,
    l1Active: btn.l1,
    r1Active: btn.r1,
    lMoved,
    rMoved,
    ledCss,
    ledOn,
    btn,
  };
});
</script>

<template>
  <div class="hero-stage-wrap">
    <svg
      class="hero-ds5-svg"
      viewBox="-8 -8 256 178"
      role="img"
      :aria-label="t('home.heroStageLabel')"
    >
      <defs>
        <linearGradient :id="`body-${uid}`" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="55%" stop-color="var(--panel)" />
          <stop offset="100%" stop-color="var(--well)" />
        </linearGradient>
        <linearGradient :id="`wing-l-${uid}`" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stop-color="var(--text)" stop-opacity="0.14" />
          <stop offset="55%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--well)" />
        </linearGradient>
        <linearGradient :id="`wing-r-${uid}`" x1="1" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--text)" stop-opacity="0.14" />
          <stop offset="55%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--well)" />
        </linearGradient>
        <radialGradient :id="`cap-${uid}`" cx="38%" cy="32%" r="65%">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--well)" />
        </radialGradient>
        <radialGradient :id="`pad-${uid}`" cx="50%" cy="20%" r="85%">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--well)" />
        </radialGradient>
      </defs>

      <!-- Subtle contact shadow directly anchored under controller grips -->
      <ellipse cx="44" cy="156" rx="22" ry="4.5" fill="rgba(0,0,0,0.28)" />
      <ellipse cx="196" cy="156" rx="22" ry="4.5" fill="rgba(0,0,0,0.28)" />

      <!-- L2 / R2 Sculpted Shoulder Triggers + Live Travel Progress Slits -->
      <g
        class="zone-target"
        role="button"
        tabindex="0"
        :aria-label="t('home.configureTriggers')"
        @click="emit('inspect-zone', 'triggers')"
        @keydown.enter.prevent="emit('inspect-zone', 'triggers')"
        @keydown.space.prevent="emit('inspect-zone', 'triggers')"
      >
        <path
          d="M 40.5 24.0 C 42.2 14.5 47.4 9.0 54.8 7.5 C 63.0 5.9 70.6 7.5 74.2 12.0 L 75.0 20.5 C 62.5 20.5 50.8 22.4 40.5 24.0 Z"
          class="ds-trigger-shell"
          :class="{ active: stageState.l2Active }"
        />
        <line
          x1="46"
          y1="8"
          :x2="46 + (26 * stageState.l2Pct) / 100"
          y2="4.5"
          class="ds-trigger-fill"
          v-if="stageState.l2Pct > 1"
        />
        <text x="58" y="14.2" transform="rotate(-9 58 14.2)" class="ds-lbl" :class="{ hot: stageState.l2Active }">
          L2
        </text>

        <path
          d="M 199.5 24.0 C 197.8 14.5 192.6 9.0 185.2 7.5 C 177.0 5.9 169.4 7.5 165.8 12.0 L 165.0 20.5 C 177.5 20.5 189.2 22.4 199.5 24.0 Z"
          class="ds-trigger-shell"
          :class="{ active: stageState.r2Active }"
        />
        <line
          x1="194"
          y1="8"
          :x2="194 - (26 * stageState.r2Pct) / 100"
          y2="4.5"
          class="ds-trigger-fill"
          v-if="stageState.r2Pct > 1"
        />
        <text x="182" y="14.2" transform="rotate(9 182 14.2)" class="ds-lbl" :class="{ hot: stageState.r2Active }">
          R2
        </text>
      </g>

      <!-- L1 / R1 Shoulder Bumpers -->
      <g
        class="zone-target"
        role="button"
        tabindex="0"
        :aria-label="t('nav.bumpers')"
        @click="emit('inspect-zone', 'bumpers')"
        @keydown.enter.prevent="emit('inspect-zone', 'bumpers')"
        @keydown.space.prevent="emit('inspect-zone', 'bumpers')"
      >
        <path
          d="M 38.0 27.6 C 39.2 24.8 43.2 21.8 48.5 19.6 C 56.2 16.5 65.5 15.7 74.8 16.2 C 76.1 16.3 76.6 17.8 76.0 20.9 C 63.0 23.0 49.0 26.2 39.2 30.3 C 38.0 30.7 37.5 29.2 38.0 27.6 Z"
          class="ds-bumper"
          :class="{ active: stageState.l1Active }"
        />
        <text x="58" y="21.5" transform="rotate(-10 58 21.5)" class="ds-lbl" :class="{ hot: stageState.l1Active }">
          L1
        </text>

        <path
          d="M 202.0 27.6 C 200.8 24.8 196.8 21.8 191.5 19.6 C 183.8 16.5 174.5 15.7 165.2 16.2 C 163.9 16.3 163.4 17.8 164.0 20.9 C 177.0 23.0 191.0 26.2 200.8 30.3 C 202.0 30.7 202.5 29.2 202.0 27.6 Z"
          class="ds-bumper"
          :class="{ active: stageState.r1Active }"
        />
        <text x="182" y="21.5" transform="rotate(10 182 21.5)" class="ds-lbl" :class="{ hot: stageState.r1Active }">
          R1
        </text>
      </g>

      <!-- DualSense CFI-ZCT1W Sculpted Outer Silhouette -->
      <path
        d="M 120 19.8 C 142 19.8 156 20.4 163.5 21.8 C 176.5 23.8 191.5 27.0 201.5 31.6 C 208.5 35.0 213.8 46.8 217.6 64.5 C 221.2 81.8 223.0 103.5 222.2 125.0 C 221.5 142.8 215.0 154.5 202.0 155.6 C 190.5 156.6 184.0 148.5 179.0 135.0 C 173.6 120.4 169.5 107.6 159.5 105.8 C 147.0 105.8 134.0 106.0 120 106.0 C 106.0 106.0 93.0 105.8 80.5 105.8 C 70.5 107.6 66.4 120.4 61.0 135.0 C 56.0 148.5 49.5 156.6 38.0 155.6 C 25.0 154.5 18.5 142.8 17.8 125.0 C 17.0 103.5 18.8 81.8 22.4 64.5 C 26.2 46.8 31.5 35.0 38.5 31.6 C 48.5 27.0 63.5 23.8 76.5 21.8 C 84.0 20.4 98.0 19.8 120 19.8 Z"
        :fill="`url(#body-${uid})`"
        class="ds-chassis"
      />

      <!-- Two-Tone Sculpted Faceplate Wings with Soft Bevel Seam -->
      <path
        d="M 79.2 21.4 C 66.5 23.2 50.2 26.5 39.2 31.4 C 31.8 35.0 26.4 47.0 22.6 64.5 C 19.0 81.8 17.2 103.5 18.0 125.0 C 18.6 140.5 23.5 151.0 33.4 154.4 C 37.2 151.5 39.2 141.0 42.2 128.0 C 46.5 110.5 55.2 94.5 64.8 82.0 C 72.2 72.2 79.8 64.5 82.6 55.2 C 83.2 47.5 81.4 33.2 79.2 21.4 Z"
        :fill="`url(#wing-l-${uid})`"
        class="ds-wing"
      />
      <path
        d="M 160.8 21.4 C 173.5 23.2 189.8 26.5 200.8 31.4 C 208.2 35.0 213.6 47.0 217.4 64.5 C 221.0 81.8 222.8 103.5 222.0 125.0 C 221.4 140.5 216.5 151.0 206.6 154.4 C 202.8 151.5 200.8 141.0 197.8 128.0 C 193.5 110.5 184.8 94.5 175.2 82.0 C 167.8 72.2 160.2 64.5 157.4 55.2 C 156.8 47.5 158.6 33.2 160.8 21.4 Z"
        :fill="`url(#wing-r-${uid})`"
        class="ds-wing"
      />

      <!-- Touchpad & DualSense Lightbar Slits -->
      <g
        class="zone-target"
        role="button"
        tabindex="0"
        :aria-label="t('nav.lightbar')"
        @click="emit('inspect-zone', 'lightbar')"
        @keydown.enter.prevent="emit('inspect-zone', 'lightbar')"
        @keydown.space.prevent="emit('inspect-zone', 'lightbar')"
      >
        <path
          d="M 80.2 20.1 L 159.8 20.1 C 161.0 20.1 161.3 21.2 161.1 23.0 L 155.8 55.8 C 155.1 59.0 153.0 60.5 149.2 60.8 Q 120 62.2 90.8 60.8 C 87.0 60.5 84.9 59.0 84.2 55.8 L 78.9 23.0 C 78.7 21.2 79.0 20.1 80.2 20.1 Z"
          :fill="`url(#pad-${uid})`"
          class="ds-pad"
          :class="{ active: stageState.btn.touchpad }"
        />
        <path
          d="M 78.5 22.0 L 83.7 56.2 C 84.4 59.7 86.6 61.5 90.6 61.8"
          fill="none"
          :stroke="stageState.ledCss"
          stroke-width="2"
          stroke-linecap="round"
          :opacity="stageState.ledOn ? 0.92 : 0.22"
        />
        <path
          d="M 161.5 22.0 L 156.3 56.2 C 155.6 59.7 153.4 61.5 149.4 61.8"
          fill="none"
          :stroke="stageState.ledCss"
          stroke-width="2"
          stroke-linecap="round"
          :opacity="stageState.ledOn ? 0.92 : 0.22"
        />
        <line
          x1="103"
          y1="61.9"
          x2="137"
          y2="61.9"
          :stroke="stageState.ledCss"
          stroke-width="1.35"
          stroke-linecap="round"
          :opacity="stageState.ledOn ? 0.55 : 0.14"
        />
      </g>

      <!-- Create / Options -->
      <rect x="70.2" y="28.0" width="4.4" height="9.2" rx="2.1" transform="rotate(-11 72.4 32.6)" class="ds-key" :class="{ active: stageState.btn.create }" />
      <rect x="165.4" y="28.0" width="4.4" height="9.2" rx="2.1" transform="rotate(11 167.6 32.6)" class="ds-key" :class="{ active: stageState.btn.options }" />

      <!-- 4-Petal Sony D-Pad -->
      <circle cx="56.7" cy="53.8" r="19.2" class="ds-dish" />
      <path d="M 52.3 38.4 Q 56.7 37.3 61.1 38.4 L 61.4 46.8 Q 61.4 48.2 59.9 49.4 L 56.7 52.0 L 53.5 49.4 Q 52.0 48.2 52.0 46.8 Z" class="ds-key" :class="{ active: stageState.btn.up }" />
      <path d="M 52.3 69.2 Q 56.7 70.3 61.1 69.2 L 61.4 60.8 Q 61.4 59.4 59.9 58.2 L 56.7 55.6 L 53.5 58.2 Q 52.0 59.4 52.0 60.8 Z" class="ds-key" :class="{ active: stageState.btn.down }" />
      <path d="M 41.3 49.4 Q 40.2 53.8 41.3 58.2 L 49.7 58.5 Q 51.1 58.5 52.3 57.0 L 54.9 53.8 L 52.3 50.6 Q 51.1 49.1 49.7 49.1 Z" class="ds-key" :class="{ active: stageState.btn.left }" />
      <path d="M 72.1 49.4 Q 73.2 53.8 72.1 58.2 L 63.7 58.5 Q 62.3 58.5 61.1 57.0 L 58.5 53.8 L 61.1 50.6 Q 62.3 49.1 63.7 49.1 Z" class="ds-key" :class="{ active: stageState.btn.right }" />
      <path d="M 55.2 43.2 L 56.7 41.3 L 58.2 43.2" class="ds-glyph" :class="{ hot: stageState.btn.up }" />
      <path d="M 55.2 64.4 L 56.7 66.3 L 58.2 64.4" class="ds-glyph" :class="{ hot: stageState.btn.down }" />
      <path d="M 46.1 52.3 L 44.2 53.8 L 46.1 55.3" class="ds-glyph" :class="{ hot: stageState.btn.left }" />
      <path d="M 67.3 52.3 L 69.2 53.8 L 67.3 55.3" class="ds-glyph" :class="{ hot: stageState.btn.right }" />

      <!-- Face Action Buttons -->
      <circle cx="183.1" cy="39.3" r="6.2" class="ds-key" :class="{ active: stageState.btn.triangle }" />
      <path d="M 183.1 36.2 L 186.0 41.4 L 180.2 41.4 Z" class="ds-glyph" :class="{ hot: stageState.btn.triangle }" />

      <circle cx="198.0" cy="54.1" r="6.2" class="ds-key" :class="{ active: stageState.btn.circle }" />
      <circle cx="198.0" cy="54.1" r="2.7" class="ds-glyph" :class="{ hot: stageState.btn.circle }" />

      <circle cx="183.1" cy="68.8" r="6.2" class="ds-key" :class="{ active: stageState.btn.cross }" />
      <path d="M 180.7 66.4 L 185.5 71.2 M 185.5 66.4 L 180.7 71.2" class="ds-glyph" :class="{ hot: stageState.btn.cross }" />

      <circle cx="168.4" cy="53.9" r="6.2" class="ds-key" :class="{ active: stageState.btn.square }" />
      <rect x="165.8" y="51.3" width="5.2" height="5.2" class="ds-glyph" :class="{ hot: stageState.btn.square }" />

      <!-- Speaker Dots, PS, Mute -->
      <g class="ds-dots">
        <circle cx="114.4" cy="67.0" r="0.7" />
        <circle cx="118.1" cy="67.0" r="0.7" />
        <circle cx="121.9" cy="67.0" r="0.7" />
        <circle cx="125.6" cy="67.0" r="0.7" />
        <circle cx="112.5" cy="70.1" r="0.7" />
        <circle cx="116.2" cy="70.1" r="0.7" />
        <circle cx="120.0" cy="70.1" r="0.7" />
        <circle cx="123.8" cy="70.1" r="0.7" />
        <circle cx="127.5" cy="70.1" r="0.7" />
      </g>
      <circle cx="120" cy="80.5" r="5.3" class="ds-key" :class="{ active: stageState.btn.ps }" />
      <path d="M 119.5 77.7 V 83.1 M 119.5 77.9 C 121.4 77.9 122.0 78.7 122.0 79.6 C 122.0 80.5 121.2 81.1 119.5 81.0 M 116.7 82.0 L 118.5 81.4 M 121.2 81.5 L 123.3 82.2" class="ds-glyph" :class="{ hot: stageState.btn.ps }" />
      <rect x="114.9" y="91.8" width="10.2" height="3.1" rx="1.5" class="ds-key" :class="{ active: stageState.btn.mute }" />

      <!-- Sculpted Left Analog Thumbstick -->
      <g
        class="zone-target"
        role="button"
        tabindex="0"
        :aria-label="t('home.configureLeft')"
        @click="emit('inspect-zone', 'l-stick')"
        @keydown.enter.prevent="emit('inspect-zone', 'l-stick')"
        @keydown.space.prevent="emit('inspect-zone', 'l-stick')"
      >
        <circle cx="87.8" cy="82.0" r="14.2" class="ds-well" :class="{ active: stageState.btn.l3 }" />
        <circle cx="87.8" cy="82.0" r="12.2" class="ds-well-rim" />
        <line
          v-if="stageState.lMoved"
          x1="87.8"
          y1="82.0"
          :x2="87.8 + stageState.lxPx"
          :y2="82.0 + stageState.lyPx"
          class="ds-vector"
        />
        <g :transform="`translate(${stageState.lxPx}, ${stageState.lyPx})`">
          <circle
            cx="87.8"
            cy="82.0"
            r="11.4"
            :fill="`url(#cap-${uid})`"
            class="ds-stick-cap"
            :class="{ moved: stageState.btn.l3 || stageState.lMoved }"
          />
          <circle cx="87.8" cy="82.0" r="7.5" class="ds-stick-dish" />
          <circle cx="87.8" cy="82.0" r="1.5" class="ds-stick-dot" :class="{ hot: stageState.btn.l3 || stageState.lMoved }" />
        </g>
      </g>

      <!-- Sculpted Right Analog Thumbstick -->
      <g
        class="zone-target"
        role="button"
        tabindex="0"
        :aria-label="t('home.configureRight')"
        @click="emit('inspect-zone', 'r-aim')"
        @keydown.enter.prevent="emit('inspect-zone', 'r-aim')"
        @keydown.space.prevent="emit('inspect-zone', 'r-aim')"
      >
        <circle cx="152.2" cy="82.0" r="14.2" class="ds-well" :class="{ active: stageState.btn.r3 }" />
        <circle cx="152.2" cy="82.0" r="12.2" class="ds-well-rim" />
        <line
          v-if="stageState.rMoved"
          x1="152.2"
          y1="82.0"
          :x2="152.2 + stageState.rxPx"
          :y2="82.0 + stageState.ryPx"
          class="ds-vector"
        />
        <g :transform="`translate(${stageState.rxPx}, ${stageState.ryPx})`">
          <circle
            cx="152.2"
            cy="82.0"
            r="11.4"
            :fill="`url(#cap-${uid})`"
            class="ds-stick-cap"
            :class="{ moved: stageState.btn.r3 || stageState.rMoved }"
          />
          <circle cx="152.2" cy="82.0" r="7.5" class="ds-stick-dish" />
          <circle cx="152.2" cy="82.0" r="1.5" class="ds-stick-dot" :class="{ hot: stageState.btn.r3 || stageState.rMoved }" />
        </g>
      </g>
    </svg>

    <div class="hero-status-bar">
      <span class="pill" :class="connected ? 'ok' : ''">
        {{ connected ? t("home.liveConnected") : t("hw.simulator") }}
      </span>
      <div class="hero-btn-tokens" v-if="stageState.btn.activeLabels.length > 0">
        <span v-for="lbl in stageState.btn.activeLabels.slice(0, 6)" :key="lbl" class="hero-keycap">
          {{ lbl }}
        </span>
      </div>
      <span v-else class="hero-idle-note">{{ t("home.idleInputHint") }}</span>
    </div>
  </div>
</template>

<style scoped>
.hero-stage-wrap {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.hero-ds5-svg {
  width: 100%;
  max-width: 344px;
  height: auto;
  display: block;
}

.zone-target {
  cursor: pointer;
}

.zone-target:focus-visible {
  outline: 2px solid var(--coral);
  outline-offset: 2px;
}

.ds-chassis {
  stroke: var(--line-hi);
  stroke-width: 1.25;
}

.ds-wing {
  stroke: var(--line-hi);
  stroke-opacity: 0.5;
  stroke-width: 0.85;
}

.ds-pad {
  stroke: var(--line-hi);
  stroke-width: 0.9;
  transition: fill var(--dur-fast) var(--ease-ui), stroke var(--dur-fast) var(--ease-ui);
}

.ds-pad.active {
  stroke: var(--coral);
}

.ds-trigger-shell,
.ds-bumper {
  fill: var(--panel-2);
  stroke: var(--line-hi);
  stroke-width: 0.9;
  transition: fill var(--dur-fast) var(--ease-ui), stroke var(--dur-fast) var(--ease-ui);
}

.ds-trigger-shell.active,
.ds-bumper.active {
  fill: var(--coral-soft);
  stroke: var(--coral);
}

.ds-trigger-fill {
  stroke: var(--coral);
  stroke-width: 2.2;
  stroke-linecap: round;
}

.ds-lbl {
  fill: var(--text-2);
  font-size: 6.4px;
  font-weight: 600;
  text-anchor: middle;
  pointer-events: none;
  font-family: var(--ui-font);
}

.ds-lbl.hot {
  fill: var(--text);
}

.ds-dish {
  fill: var(--well);
  stroke: var(--line);
  stroke-width: 0.75;
}

.ds-key {
  fill: var(--panel);
  stroke: var(--line-hi);
  stroke-width: 0.75;
  transition: fill var(--dur-fast) var(--ease-ui), stroke var(--dur-fast) var(--ease-ui);
}

.ds-key.active {
  fill: var(--coral-soft);
  stroke: var(--coral);
}

.ds-glyph {
  fill: none;
  stroke: var(--muted);
  stroke-width: 1;
  stroke-linecap: round;
  stroke-linejoin: round;
  pointer-events: none;
}

.ds-glyph.hot {
  stroke: var(--text);
}

.ds-dots {
  fill: var(--muted);
  opacity: 0.45;
}

.ds-well {
  fill: var(--well);
  stroke: var(--line);
  stroke-width: 0.85;
}

.ds-well.active {
  stroke: var(--coral);
}

.ds-well-rim {
  fill: none;
  stroke: var(--line);
  stroke-width: 0.6;
}

.ds-vector {
  stroke: var(--coral);
  stroke-width: 1.4;
  stroke-linecap: round;
  opacity: 0.75;
}

.ds-stick-cap {
  stroke: var(--line-hi);
  stroke-width: 1;
  transition: stroke var(--dur-fast) var(--ease-ui);
}

.ds-stick-cap.moved {
  stroke: var(--coral);
}

.ds-stick-dish {
  fill: none;
  stroke: var(--line);
  stroke-width: 0.75;
}

.ds-stick-dot {
  fill: var(--muted);
}

.ds-stick-dot.hot {
  fill: var(--coral);
}

.hero-status-bar {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 24px;
  flex-wrap: wrap;
}

.hero-btn-tokens {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.hero-keycap {
  padding: 2px 7px;
  border-radius: var(--radius-ctrl);
  background: var(--panel-2);
  border: 1px solid var(--line-hi);
  color: var(--text);
  font-size: 11px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.hero-idle-note {
  font-size: 11.5px;
  color: var(--muted);
}
</style>
