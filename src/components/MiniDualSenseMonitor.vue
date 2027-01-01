<script setup lang="ts">
import { computed } from "vue";
import { t as tr } from "../i18n";
import { decodeDs5Buttons } from "../ds5Buttons";
import type { TelemetryFrame } from "../types";

const props = defineProps<{
  telemetry?: TelemetryFrame | null;
}>();

const STICK_MAX_OFFSET = 7.0;
const TRIG_Y_BOT = 24.0;
const TRIG_HEIGHT = 17.0;

const state = computed(() => {
  const t = props.telemetry;
  const rx = t ? (t.raw_rx - 128) / 128 : 0;
  const ry = t ? (t.raw_ry - 128) / 128 : 0;
  const lx = t ? (t.raw_lx - 128) / 128 : 0;
  const ly = t ? (t.raw_ly - 128) / 128 : 0;
  const l2Norm = t ? Math.min(1, Math.max(0, t.raw_l2 / 255)) : 0;
  const r2Norm = t ? Math.min(1, Math.max(0, t.raw_r2 / 255)) : 0;

  // Prefer raw HID button bitmask so zero stabilization delay affects button visual feedback.
  const btn = decodeDs5Buttons(t?.raw_buttons ?? 0x0008, t?.raw_special ?? 0);
  const l1Active = btn.l1 || !!t?.left_bumper_out?.out_pressed;
  const r1Active = btn.r1 || !!t?.right_bumper_out?.out_pressed;
  const l2Active = l2Norm > 0.03 || btn.l2Btn || !!t?.left_trigger_out?.actuated;
  const r2Active = r2Norm > 0.03 || btn.r2Btn || !!t?.right_trigger_out?.actuated;

  const rgb = t?.lightbar_rgb;
  const ledCss =
    rgb && (rgb[0] > 0 || rgb[1] > 0 || rgb[2] > 0)
      ? `rgb(${rgb[0]},${rgb[1]},${rgb[2]})`
      : "var(--ice)";
  const ledOn = !rgb || rgb[0] > 0 || rgb[1] > 0 || rgb[2] > 0;

  const labels = [...btn.activeLabels];
  if (l1Active && !labels.includes("L1")) labels.unshift("L1");
  if (r1Active && !labels.includes("R1")) labels.unshift("R1");
  if (l2Norm > 0.03 && !btn.l2Btn) labels.push(`L2 ${Math.round(l2Norm * 100)}%`);
  if (r2Norm > 0.03 && !btn.r2Btn) labels.push(`R2 ${Math.round(r2Norm * 100)}%`);

  return {
    lxPx: Math.max(-STICK_MAX_OFFSET, Math.min(STICK_MAX_OFFSET, lx * STICK_MAX_OFFSET)),
    lyPx: Math.max(-STICK_MAX_OFFSET, Math.min(STICK_MAX_OFFSET, ly * STICK_MAX_OFFSET)),
    rxPx: Math.max(-STICK_MAX_OFFSET, Math.min(STICK_MAX_OFFSET, rx * STICK_MAX_OFFSET)),
    ryPx: Math.max(-STICK_MAX_OFFSET, Math.min(STICK_MAX_OFFSET, ry * STICK_MAX_OFFSET)),
    lMoved: Math.hypot(lx, ly) > 0.04,
    rMoved: Math.hypot(rx, ry) > 0.04,
    l2Norm,
    r2Norm,
    l1Active,
    r1Active,
    l2Active,
    r2Active,
    btn,
    ledCss,
    ledOn,
    statusLabel: labels.length ? labels.slice(0, 3).join(" · ") : t?.connected ? tr("mon.ready") : tr("mon.idle"),
    anyActive: labels.length > 0,
  };
});
</script>

<template>
  <div class="mini-ds5-dock" aria-label="Live DualSense front input monitor">
    <div class="mini-ds5-head">
      <span class="mini-ds5-title">{{ tr("mon.liveInput") }}</span>
      <span class="mini-ds5-badge mono" :class="{ hot: state.anyActive }">
        {{ state.statusLabel }}
      </span>
    </div>

    <svg class="mini-ds5-svg" viewBox="8 2 224 157" aria-hidden="true">
      <defs>
        <linearGradient id="mini-chassis-grad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--chassis)" />
          <stop offset="100%" stop-color="var(--well)" />
        </linearGradient>
        <linearGradient id="mini-wing-grad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--panel)" />
        </linearGradient>
        <linearGradient id="mini-pad-grad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--panel)" />
        </linearGradient>
        <linearGradient id="mini-trig-grad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="100%" stop-color="var(--chassis)" />
        </linearGradient>
        <linearGradient id="mini-trig-hot" x1="0" y1="1" x2="0" y2="0">
          <stop offset="0%" stop-color="var(--coral)" stop-opacity="0.88" />
          <stop offset="100%" stop-color="var(--coral)" stop-opacity="0.35" />
        </linearGradient>
        <radialGradient id="mini-stick-grad" cx="42%" cy="38%" r="62%">
          <stop offset="0%" stop-color="var(--panel-2)" />
          <stop offset="72%" stop-color="var(--chassis)" />
          <stop offset="100%" stop-color="var(--well)" />
        </radialGradient>
        <clipPath id="mini-l2-clip">
          <path d="M 40.5 24.0 C 42.2 14.5 47.4 9.0 54.8 7.5 C 63.0 5.9 70.6 7.5 74.2 12.0 L 75.0 20.5 C 62.5 20.5 50.8 22.4 40.5 24.0 Z" />
        </clipPath>
        <clipPath id="mini-r2-clip">
          <path d="M 199.5 24.0 C 197.8 14.5 192.6 9.0 185.2 7.5 C 177.0 5.9 169.4 7.5 165.8 12.0 L 165.0 20.5 C 177.5 20.5 189.2 22.4 199.5 24.0 Z" />
        </clipPath>
      </defs>

      <!-- L2 & R2 Sculpted Shoulder Triggers (Flush Behind Bumpers + Clipped Analog Travel) -->
      <g>
        <path
          d="M 40.5 24.0 C 42.2 14.5 47.4 9.0 54.8 7.5 C 63.0 5.9 70.6 7.5 74.2 12.0 L 75.0 20.5 C 62.5 20.5 50.8 22.4 40.5 24.0 Z"
          class="m-trig-base"
        />
        <rect
          v-if="state.l2Norm > 0.015"
          x="39"
          :y="TRIG_Y_BOT - state.l2Norm * TRIG_HEIGHT"
          width="38"
          :height="state.l2Norm * TRIG_HEIGHT"
          clip-path="url(#mini-l2-clip)"
          fill="url(#mini-trig-hot)"
        />
        <path
          d="M 40.5 24.0 C 42.2 14.5 47.4 9.0 54.8 7.5 C 63.0 5.9 70.6 7.5 74.2 12.0 L 75.0 20.5 C 62.5 20.5 50.8 22.4 40.5 24.0 Z"
          class="m-trig-rim"
          :class="{ 'm-trig-rim-on': state.l2Active }"
        />
        <text x="58" y="13.8" transform="rotate(-9 58 13.8)" class="m-cap-txt" :class="{ 'm-cap-txt-on': state.l2Active }">L2</text>

        <path
          d="M 199.5 24.0 C 197.8 14.5 192.6 9.0 185.2 7.5 C 177.0 5.9 169.4 7.5 165.8 12.0 L 165.0 20.5 C 177.5 20.5 189.2 22.4 199.5 24.0 Z"
          class="m-trig-base"
        />
        <rect
          v-if="state.r2Norm > 0.015"
          x="163"
          :y="TRIG_Y_BOT - state.r2Norm * TRIG_HEIGHT"
          width="38"
          :height="state.r2Norm * TRIG_HEIGHT"
          clip-path="url(#mini-r2-clip)"
          fill="url(#mini-trig-hot)"
        />
        <path
          d="M 199.5 24.0 C 197.8 14.5 192.6 9.0 185.2 7.5 C 177.0 5.9 169.4 7.5 165.8 12.0 L 165.0 20.5 C 177.5 20.5 189.2 22.4 199.5 24.0 Z"
          class="m-trig-rim"
          :class="{ 'm-trig-rim-on': state.r2Active }"
        />
        <text x="182" y="13.8" transform="rotate(9 182 13.8)" class="m-cap-txt" :class="{ 'm-cap-txt-on': state.r2Active }">R2</text>
      </g>

      <!-- L1 & R1 Contoured Shoulder Bumpers (Tight 0.9px Parting Seam Against DualSense Wings) -->
      <g>
        <path
          d="M 38.0 27.6 C 39.2 24.8 43.2 21.8 48.5 19.6 C 56.2 16.5 65.5 15.7 74.8 16.2 C 76.1 16.3 76.6 17.8 76.0 20.9 C 63.0 23.0 49.0 26.2 39.2 30.3 C 38.0 30.7 37.5 29.2 38.0 27.6 Z"
          class="m-bumper"
          :class="{ 'm-active': state.l1Active }"
        />
        <text x="58" y="21.2" transform="rotate(-10 58 21.2)" class="m-cap-txt" :class="{ 'm-cap-txt-on': state.l1Active }">L1</text>

        <path
          d="M 202.0 27.6 C 200.8 24.8 196.8 21.8 191.5 19.6 C 183.8 16.5 174.5 15.7 165.2 16.2 C 163.9 16.3 163.4 17.8 164.0 20.9 C 177.0 23.0 191.0 26.2 200.8 30.3 C 202.0 30.7 202.5 29.2 202.0 27.6 Z"
          class="m-bumper"
          :class="{ 'm-active': state.r1Active }"
        />
        <text x="182" y="21.2" transform="rotate(10 182 21.2)" class="m-cap-txt" :class="{ 'm-cap-txt-on': state.r1Active }">R1</text>
      </g>

      <!-- DualSense CFI-ZCT1W Outer Chassis & Lower Dark Center Fascia -->
      <path
        d="M 120 19.8 C 142 19.8 156 20.4 163.5 21.8 C 176.5 23.8 191.5 27.0 201.5 31.6 C 208.5 35.0 213.8 46.8 217.6 64.5 C 221.2 81.8 223.0 103.5 222.2 125.0 C 221.5 142.8 215.0 154.5 202.0 155.6 C 190.5 156.6 184.0 148.5 179.0 135.0 C 173.6 120.4 169.5 107.6 159.5 105.8 C 147.0 105.8 134.0 106.0 120 106.0 C 106.0 106.0 93.0 105.8 80.5 105.8 C 70.5 107.6 66.4 120.4 61.0 135.0 C 56.0 148.5 49.5 156.6 38.0 155.6 C 25.0 154.5 18.5 142.8 17.8 125.0 C 17.0 103.5 18.8 81.8 22.4 64.5 C 26.2 46.8 31.5 35.0 38.5 31.6 C 48.5 27.0 63.5 23.8 76.5 21.8 C 84.0 20.4 98.0 19.8 120 19.8 Z"
        class="m-chassis"
      />

      <!-- Signature DualSense Two-Tone Faceplate Wings (Left & Right S-Curve Seam) -->
      <path
        d="M 79.2 21.4 C 66.5 23.2 50.2 26.5 39.2 31.4 C 31.8 35.0 26.4 47.0 22.6 64.5 C 19.0 81.8 17.2 103.5 18.0 125.0 C 18.6 140.5 23.5 151.0 33.4 154.4 C 37.2 151.5 39.2 141.0 42.2 128.0 C 46.5 110.5 55.2 94.5 64.8 82.0 C 72.2 72.2 79.8 64.5 82.6 55.2 C 83.2 47.5 81.4 33.2 79.2 21.4 Z"
        class="m-wing"
      />
      <path
        d="M 160.8 21.4 C 173.5 23.2 189.8 26.5 200.8 31.4 C 208.2 35.0 213.6 47.0 217.4 64.5 C 221.0 81.8 222.8 103.5 222.0 125.0 C 221.4 140.5 216.5 151.0 206.6 154.4 C 202.8 151.5 200.8 141.0 197.8 128.0 C 193.5 110.5 184.8 94.5 175.2 82.0 C 167.8 72.2 160.2 64.5 157.4 55.2 C 156.8 47.5 158.6 33.2 160.8 21.4 Z"
        class="m-wing"
      />

      <!-- Wide Trapezoid Touchpad & Signature Wrap-Around Lightbar Slits -->
      <path
        d="M 80.2 20.1 L 159.8 20.1 C 161.0 20.1 161.3 21.2 161.1 23.0 L 155.8 55.8 C 155.1 59.0 153.0 60.5 149.2 60.8 Q 120 62.2 90.8 60.8 C 87.0 60.5 84.9 59.0 84.2 55.8 L 78.9 23.0 C 78.7 21.2 79.0 20.1 80.2 20.1 Z"
        class="m-pad"
        :class="{ 'm-active': state.btn.touchpad }"
      />
      <path
        d="M 78.4 22.0 L 83.6 56.2 C 84.3 59.8 86.5 61.6 90.5 61.9"
        fill="none"
        :stroke="state.ledCss"
        stroke-width="4.2"
        stroke-linecap="round"
        :opacity="state.ledOn ? 0.22 : 0"
      />
      <path
        d="M 161.6 22.0 L 156.4 56.2 C 155.7 59.8 153.5 61.6 149.5 61.9"
        fill="none"
        :stroke="state.ledCss"
        stroke-width="4.2"
        stroke-linecap="round"
        :opacity="state.ledOn ? 0.22 : 0"
      />
      <path
        d="M 78.4 22.0 L 83.6 56.2 C 84.3 59.8 86.5 61.6 90.5 61.9"
        fill="none"
        :stroke="state.ledCss"
        stroke-width="1.8"
        stroke-linecap="round"
        :opacity="state.ledOn ? 0.96 : 0.16"
      />
      <path
        d="M 161.6 22.0 L 156.4 56.2 C 155.7 59.8 153.5 61.6 149.5 61.9"
        fill="none"
        :stroke="state.ledCss"
        stroke-width="1.8"
        stroke-linecap="round"
        :opacity="state.ledOn ? 0.96 : 0.16"
      />
      <!-- Player Indicator LED Hairline Strip -->
      <line
        x1="103"
        y1="61.8"
        x2="137"
        y2="61.8"
        :stroke="state.ledCss"
        stroke-width="1.35"
        stroke-linecap="round"
        :opacity="state.ledOn ? 0.45 : 0.08"
      />

      <!-- Create & Options Angled Pills (Beside Upper Touchpad Corners) -->
      <rect x="70.2" y="28.0" width="4.4" height="9.2" rx="2.1" transform="rotate(-11 72.4 32.6)" class="m-key" :class="{ 'm-active': state.btn.create }" />
      <rect x="165.4" y="28.0" width="4.4" height="9.2" rx="2.1" transform="rotate(11 167.6 32.6)" class="m-key" :class="{ 'm-active': state.btn.options }" />

      <!-- Split 4-Petal Sony D-Pad (Left Cheek) -->
      <circle cx="56.7" cy="53.8" r="19.2" class="m-dpad-dish" />
      <path
        d="M 52.3 38.4 Q 56.7 37.3 61.1 38.4 L 61.4 46.8 Q 61.4 48.2 59.9 49.4 L 56.7 52.0 L 53.5 49.4 Q 52.0 48.2 52.0 46.8 Z"
        class="m-key"
        :class="{ 'm-active': state.btn.up }"
      />
      <path
        d="M 52.3 69.2 Q 56.7 70.3 61.1 69.2 L 61.4 60.8 Q 61.4 59.4 59.9 58.2 L 56.7 55.6 L 53.5 58.2 Q 52.0 59.4 52.0 60.8 Z"
        class="m-key"
        :class="{ 'm-active': state.btn.down }"
      />
      <path
        d="M 41.3 49.4 Q 40.2 53.8 41.3 58.2 L 49.7 58.5 Q 51.1 58.5 52.3 57.0 L 54.9 53.8 L 52.3 50.6 Q 51.1 49.1 49.7 49.1 Z"
        class="m-key"
        :class="{ 'm-active': state.btn.left }"
      />
      <path
        d="M 72.1 49.4 Q 73.2 53.8 72.1 58.2 L 63.7 58.5 Q 62.3 58.5 61.1 57.0 L 58.5 53.8 L 61.1 50.6 Q 62.3 49.1 63.7 49.1 Z"
        class="m-key"
        :class="{ 'm-active': state.btn.right }"
      />
      <path d="M 55.2 43.2 L 56.7 41.3 L 58.2 43.2" class="m-glyph" :class="{ 'm-glyph-on': state.btn.up }" />
      <path d="M 55.2 64.4 L 56.7 66.3 L 58.2 64.4" class="m-glyph" :class="{ 'm-glyph-on': state.btn.down }" />
      <path d="M 46.1 52.3 L 44.2 53.8 L 46.1 55.3" class="m-glyph" :class="{ 'm-glyph-on': state.btn.left }" />
      <path d="M 67.3 52.3 L 69.2 53.8 L 67.3 55.3" class="m-glyph" :class="{ 'm-glyph-on': state.btn.right }" />

      <!-- Face Action Buttons (Right Cheek: Full Sony Scale r=6.2) -->
      <g>
        <circle cx="183.1" cy="39.3" r="6.2" class="m-key" :class="{ 'm-active': state.btn.triangle }" />
        <path d="M 183.1 36.2 L 186.0 41.4 L 180.2 41.4 Z" class="m-glyph" :class="{ 'm-glyph-on': state.btn.triangle }" />

        <circle cx="198.0" cy="54.1" r="6.2" class="m-key" :class="{ 'm-active': state.btn.circle }" />
        <circle cx="198.0" cy="54.1" r="2.7" class="m-glyph" :class="{ 'm-glyph-on': state.btn.circle }" />

        <circle cx="183.1" cy="68.8" r="6.2" class="m-key" :class="{ 'm-active': state.btn.cross }" />
        <path d="M 180.7 66.4 L 185.5 71.2 M 185.5 66.4 L 180.7 71.2" class="m-glyph" :class="{ 'm-glyph-on': state.btn.cross }" />

        <circle cx="168.4" cy="53.9" r="6.2" class="m-key" :class="{ 'm-active': state.btn.square }" />
        <rect x="165.8" y="51.3" width="5.2" height="5.2" class="m-glyph" :class="{ 'm-glyph-on': state.btn.square }" />
      </g>

      <!-- Center Speaker Staggered Matrix, PS Home, Mute Bar -->
      <g class="m-dots" opacity="0.52">
        <circle cx="114.4" cy="67.0" r="0.72" />
        <circle cx="118.1" cy="67.0" r="0.72" />
        <circle cx="121.9" cy="67.0" r="0.72" />
        <circle cx="125.6" cy="67.0" r="0.72" />
        <circle cx="112.5" cy="70.1" r="0.72" />
        <circle cx="116.2" cy="70.1" r="0.72" />
        <circle cx="120.0" cy="70.1" r="0.72" />
        <circle cx="123.8" cy="70.1" r="0.72" />
        <circle cx="127.5" cy="70.1" r="0.72" />
      </g>
      <circle cx="120" cy="80.5" r="5.3" class="m-key" :class="{ 'm-active': state.btn.ps }" />
      <path d="M 119.5 77.7 V 83.1 M 119.5 77.9 C 121.4 77.9 122.0 78.7 122.0 79.6 C 122.0 80.5 121.2 81.1 119.5 81.0 M 116.7 82.0 L 118.5 81.4 M 121.2 81.5 L 123.3 82.2" class="m-glyph" :class="{ 'm-glyph-on': state.btn.ps }" />
      <rect x="114.9" y="91.8" width="10.2" height="3.1" rx="1.5" class="m-key" :class="{ 'm-active': state.btn.mute }" />

      <!-- Left Analog Stick (True DualSense 26.6mm Ratio Socket & Proportional Cap) -->
      <circle cx="87.8" cy="82.0" r="13.4" class="m-stick-well" :class="{ 'm-active': state.btn.l3 }" />
      <circle cx="87.8" cy="82.0" r="12.0" class="m-stick-ring" />
      <line x1="87.8" y1="82.0" :x2="87.8 + state.lxPx" :y2="82.0 + state.lyPx" class="m-stick-trace" v-if="state.lMoved" />
      <g :transform="`translate(${state.lxPx}, ${state.lyPx})`">
        <circle cx="87.8" cy="82.0" r="11.2" class="m-stick-cap" :class="{ 'm-stick-cap-on': state.btn.l3 || state.lMoved }" />
        <circle cx="87.8" cy="82.0" r="7.4" class="m-stick-dish" />
        <circle cx="87.8" cy="82.0" r="1.45" class="m-stick-dot" :class="{ 'm-dot-hot': state.btn.l3 || state.lMoved }" />
      </g>

      <!-- Right Analog Stick -->
      <circle cx="152.2" cy="82.0" r="13.4" class="m-stick-well" :class="{ 'm-active': state.btn.r3 }" />
      <circle cx="152.2" cy="82.0" r="12.0" class="m-stick-ring" />
      <line x1="152.2" y1="82.0" :x2="152.2 + state.rxPx" :y2="82.0 + state.ryPx" class="m-stick-trace" v-if="state.rMoved" />
      <g :transform="`translate(${state.rxPx}, ${state.ryPx})`">
        <circle cx="152.2" cy="82.0" r="11.2" class="m-stick-cap" :class="{ 'm-stick-cap-on': state.btn.r3 || state.rMoved }" />
        <circle cx="152.2" cy="82.0" r="7.4" class="m-stick-dish" />
        <circle cx="152.2" cy="82.0" r="1.45" class="m-stick-dot" :class="{ 'm-dot-hot': state.btn.r3 || state.rMoved }" />
      </g>
    </svg>
  </div>
</template>

<style scoped>
.mini-ds5-dock {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 7px 9px 6px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.mini-ds5-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.mini-ds5-title {
  font-size: 10.5px;
  font-weight: 500;
  color: var(--muted);
}

.mini-ds5-badge {
  font-size: 10px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 120px;
}

.mini-ds5-badge.hot {
  color: var(--coral);
  font-weight: 600;
}

.mini-ds5-svg {
  width: 100%;
  height: auto;
  display: block;
}

.m-chassis {
  fill: url(#mini-chassis-grad);
  stroke: var(--line-hi);
  stroke-width: 1.1;
}

.m-wing {
  fill: url(#mini-wing-grad);
  stroke: var(--line-hi);
  stroke-width: 0.95;
}

.m-pad {
  fill: url(#mini-pad-grad);
  stroke: var(--line-hi);
  stroke-width: 1;
}

.m-dpad-dish {
  fill: var(--well);
  fill-opacity: 0.48;
  stroke: var(--line);
  stroke-width: 0.8;
}

.m-trig-base {
  fill: url(#mini-trig-grad);
}

.m-trig-rim {
  fill: none;
  stroke: var(--line-hi);
  stroke-width: 1.05;
}

.m-trig-rim-on {
  stroke: var(--coral);
  stroke-width: 1.3;
}

.m-bumper {
  fill: url(#mini-pad-grad);
  stroke: var(--line-hi);
  stroke-width: 1.05;
}

.m-cap-txt {
  font-size: 3.9px;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-anchor: middle;
  dominant-baseline: middle;
  fill: var(--muted);
  opacity: 0.62;
  pointer-events: none;
  user-select: none;
}

.m-cap-txt-on {
  fill: var(--text);
  opacity: 1;
}

.m-key {
  fill: var(--panel);
  stroke: var(--line-hi);
  stroke-width: 1;
}

.m-stick-well {
  fill: var(--well);
  stroke: var(--line-hi);
  stroke-width: 1.05;
}

.m-stick-ring {
  fill: none;
  stroke: var(--line);
  stroke-width: 0.7;
  opacity: 0.65;
}

.m-stick-cap {
  fill: url(#mini-stick-grad);
  stroke: var(--text);
  stroke-opacity: 0.48;
  stroke-width: 1.05;
}

.m-stick-cap-on {
  stroke: var(--coral);
  stroke-opacity: 1;
  stroke-width: 1.25;
}

.m-stick-dish {
  fill: none;
  stroke: var(--muted);
  stroke-opacity: 0.42;
  stroke-width: 0.85;
}

.m-stick-trace {
  stroke: var(--ice);
  stroke-width: 1.2;
  stroke-linecap: round;
  opacity: 0.8;
}

.m-stick-dot {
  fill: var(--muted);
}

.m-dot-hot {
  fill: var(--coral);
}

.m-dots {
  fill: var(--muted);
}

.m-glyph {
  fill: none;
  stroke: var(--muted);
  stroke-width: 0.95;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.m-glyph-on {
  stroke: var(--coral);
}

.m-active {
  fill: var(--coral-soft);
  stroke: var(--coral);
  stroke-width: 1.3;
}

@media (max-height: 760px) {
  .mini-ds5-dock {
    padding: 6px 8px;
    gap: 3px;
  }
  .mini-ds5-svg {
    max-height: 102px;
  }
}
</style>
