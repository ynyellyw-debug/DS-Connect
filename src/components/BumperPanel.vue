<script setup lang="ts">
import TurboControlBlock from "./TurboControlBlock.vue";
import ValStepper from "./ValStepper.vue";
import type { BumperConfig, BumperOutput, StickSide } from "../types";

const emit = defineEmits<{
  (e: "update:side", side: StickSide): void;
  (e: "sync", side: StickSide, immediate: boolean): void;
  (e: "simulate", side: StickSide, pressed: boolean): void;
}>();

defineProps<{
  side: StickSide;
  leftBumper: BumperConfig;
  rightBumper: BumperConfig;
  leftOut: BumperOutput;
  rightOut: BumperOutput;
  interactive: boolean;
}>();
</script>

<template>
  <div class="bump-workspace">
    <div class="seg-group">
      <button class="seg-btn" :class="{ active: side === 'left' }" @click="emit('update:side', 'left')">
        L1 Bumper (Left)
      </button>
      <button class="seg-btn" :class="{ active: side === 'right' }" @click="emit('update:side', 'right')">
        R1 Bumper (Right)
      </button>
    </div>

    <!-- Both L1 & R1 live status cards clearly visible -->
    <div class="bump-grid">
      <div
        class="bump-card"
        :class="{ active: leftOut.out_pressed, selected: side === 'left' }"
        @click="emit('update:side', 'left')"
      >
        <div class="bump-head">
          <span>L1 BUMPER</span>
          <span class="pill" :class="leftBumper.turbo_enabled ? 'warn' : leftBumper.stabilizer_enabled ? 'ok' : 'info'">
            {{
              leftBumper.turbo_enabled
                ? `Turbo ${Math.round(leftBumper.turbo_rate_hz ?? 20)} Hz${leftBumper.continuous_trigger ? " · Cont" : ""}`
                : leftBumper.stabilizer_enabled
                  ? `DZ ${leftBumper.press_deadzone_ms}ms · Anti-DZ ${leftBumper.anti_deadzone_ms}ms`
                  : "Pure Raw 0ms"
            }}
          </span>
        </div>
        <div class="bump-state mono">
          {{
            leftOut.turbo_active
              ? `TURBO ${Math.round(leftBumper.turbo_rate_hz ?? 20)} Hz`
              : leftOut.out_pressed
                ? "PRESSED"
                : "RELEASED"
          }}
        </div>
        <div class="bump-meta mono">
          Raw: {{ leftOut.raw_pressed ? "1" : "0" }} · Dropouts: {{ leftOut.dropouts_bridged }} (Max {{ leftOut.max_dropout_ms.toFixed(1) }} ms)
        </div>
        <button
          v-if="interactive"
          class="btn"
          style="margin-top: 6px"
          @pointerdown.stop="emit('simulate', 'left', true)"
          @pointerup.stop="emit('simulate', 'left', false)"
          @pointerleave.stop="emit('simulate', 'left', false)"
        >
          Test Hold L1
        </button>
      </div>

      <div
        class="bump-card"
        :class="{ active: rightOut.out_pressed, selected: side === 'right' }"
        @click="emit('update:side', 'right')"
      >
        <div class="bump-head">
          <span>R1 BUMPER</span>
          <span class="pill" :class="rightBumper.turbo_enabled ? 'warn' : rightBumper.stabilizer_enabled ? 'ok' : 'info'">
            {{
              rightBumper.turbo_enabled
                ? `Turbo ${Math.round(rightBumper.turbo_rate_hz ?? 20)} Hz${rightBumper.continuous_trigger ? " · Cont" : ""}`
                : rightBumper.stabilizer_enabled
                  ? `DZ ${rightBumper.press_deadzone_ms}ms · Anti-DZ ${rightBumper.anti_deadzone_ms}ms`
                  : "Pure Raw 0ms"
            }}
          </span>
        </div>
        <div class="bump-state mono">
          {{
            rightOut.turbo_active
              ? `TURBO ${Math.round(rightBumper.turbo_rate_hz ?? 20)} Hz`
              : rightOut.out_pressed
                ? "PRESSED"
                : "RELEASED"
          }}
        </div>
        <div class="bump-meta mono">
          Raw: {{ rightOut.raw_pressed ? "1" : "0" }} · Dropouts: {{ rightOut.dropouts_bridged }} (Max {{ rightOut.max_dropout_ms.toFixed(1) }} ms)
        </div>
        <button
          v-if="interactive"
          class="btn"
          style="margin-top: 6px"
          @pointerdown.stop="emit('simulate', 'right', true)"
          @pointerup.stop="emit('simulate', 'right', false)"
          @pointerleave.stop="emit('simulate', 'right', false)"
        >
          Test Hold R1
        </button>
      </div>
    </div>

    <!-- Active Bumper Controls -->
    <div class="bump-panel" v-for="cfg in [side === 'left' ? leftBumper : rightBumper]" :key="side">
      <div class="card-title">
        <span>{{ side === "left" ? "L1" : "R1" }} Bumper Deadzone, Anti-Deadzone &amp; Stabilizer</span>
      </div>

      <label class="checkbox-row">
        <input
          type="checkbox"
          v-model="cfg.stabilizer_enabled"
          @change="emit('sync', side, true)"
        />
        <span>Aktifkan Bumper Tuning (Deadzone · Anti-Deadzone · Anti-Drop)</span>
      </label>

      <div class="brand-sub" v-if="!cfg.stabilizer_enabled">
        Mode <strong>Pure Raw</strong>: sinyal switch digital L1/R1 diteruskan mentah 0 ms tanpa filter.
      </div>
      <div class="brand-sub" v-else>
        Karena L1/R1 DualSense adalah switch digital (on/off), Deadzone &amp; Anti-Deadzone bekerja presisi pada domain waktu (milidetik).
      </div>

      <template v-if="cfg.stabilizer_enabled">
        <div class="field">
          <div class="field-row">
            <span class="field-label">Bumper Deadzone (Filter sentuhan tipis / noise)</span>
            <ValStepper
              :model-value="Math.round(cfg.press_deadzone_ms)"
              :min="0"
              :max="30"
              :step="1"
              :display="`${cfg.press_deadzone_ms.toFixed(0)} ms`"
              @update:model-value="(v) => { cfg.press_deadzone_ms = v; emit('sync', side, false); }"
              @commit="emit('sync', side, true)"
            />
          </div>
          <input
            type="range"
            min="0"
            max="30"
            step="1"
            v-model.number="cfg.press_deadzone_ms"
            @input="emit('sync', side, false)"
            @change="emit('sync', side, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Bumper Anti-Deadzone (Jamin pulsa min agar tap selalu hit)</span>
            <ValStepper
              :model-value="Math.round(cfg.anti_deadzone_ms)"
              :min="0"
              :max="60"
              :step="1"
              :display="`${cfg.anti_deadzone_ms.toFixed(0)} ms`"
              @update:model-value="(v) => { cfg.anti_deadzone_ms = v; emit('sync', side, false); }"
              @commit="emit('sync', side, true)"
            />
          </div>
          <input
            type="range"
            min="0"
            max="60"
            step="1"
            v-model.number="cfg.anti_deadzone_ms"
            @input="emit('sync', side, false)"
            @change="emit('sync', side, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Release Hold (Jembatani putus switch saat spray)</span>
            <ValStepper
              :model-value="Math.round(cfg.release_hold_ms)"
              :min="0"
              :max="60"
              :step="1"
              :display="`${cfg.release_hold_ms.toFixed(0)} ms`"
              @update:model-value="(v) => { cfg.release_hold_ms = v; emit('sync', side, false); }"
              @commit="emit('sync', side, true)"
            />
          </div>
          <input
            type="range"
            min="0"
            max="60"
            step="1"
            v-model.number="cfg.release_hold_ms"
            @input="emit('sync', side, false)"
            @change="emit('sync', side, true)"
          />
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">Chatter Guard (Cegah double-tap pantul)</span>
            <ValStepper
              :model-value="Math.round(cfg.chatter_guard_ms)"
              :min="0"
              :max="20"
              :step="1"
              :display="`${cfg.chatter_guard_ms.toFixed(0)} ms`"
              @update:model-value="(v) => { cfg.chatter_guard_ms = v; emit('sync', side, false); }"
              @commit="emit('sync', side, true)"
            />
          </div>
          <input
            type="range"
            min="0"
            max="20"
            step="1"
            v-model.number="cfg.chatter_guard_ms"
            @input="emit('sync', side, false)"
            @change="emit('sync', side, true)"
          />
        </div>
      </template>

      <TurboControlBlock :cfg="cfg" @sync="(immediate) => emit('sync', side, immediate)" />
    </div>
  </div>
</template>

<style scoped>
.bump-workspace {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.bump-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.bump-card {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  cursor: pointer;
  transition: border-color var(--dur-fast) var(--ease-ui), background-color var(--dur-fast) var(--ease-ui);
}

.bump-card.selected {
  border-color: var(--ice);
}

.bump-card.active {
  background: var(--accent-soft);
  border-color: var(--coral);
}

.bump-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 11.5px;
  font-weight: 600;
  color: var(--muted);
}

.bump-state {
  font-size: 17px;
  font-weight: 700;
  color: var(--text);
}

.bump-meta {
  font-size: 11px;
  color: var(--muted);
}

.bump-panel {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 13px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}
</style>
