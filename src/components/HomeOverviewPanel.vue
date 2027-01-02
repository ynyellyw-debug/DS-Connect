<script setup lang="ts">
import { computed } from "vue";
import { t } from "../i18n";
import type { OutputMode, ProfileState, ProfileStoreSnapshot, TelemetryFrame } from "../types";
import { clampNorm } from "../utils/heroStageGeometry";
import { resolveGameArtwork } from "../utils/gameArtwork";
import { type GameSlotEntry, type SlotId } from "../utils/profileSlotMeta";
import DualSenseHeroStage from "./DualSenseHeroStage.vue";
import NavIcon from "./NavIcon.vue";
import StickDotMatrixScope from "./StickDotMatrixScope.vue";

const props = defineProps<{
  store: ProfileStoreSnapshot;
  profile: ProfileState;
  slots: readonly GameSlotEntry[];
  activeSlotId: SlotId | null;
  telemetry: TelemetryFrame | null;
}>();

const emit = defineEmits<{
  "activate-slot": [slotId: SlotId];
  "open-slot-modal": [slotId: SlotId, gameIdx?: number];
  "set-output-mode": [mode: OutputMode];
  "navigate-tool": [
    target:
      | { tab: "sticks"; side: "left" | "right"; section?: "curve" | "filters" | "bitzones" }
      | { tab: "triggers" | "bumpers" | "gyro" | "lightbar" | "settings" }
  ];
}>();

const activeSlotObj = computed(
  () => props.slots.find((s) => s.slotId === props.activeSlotId) ?? null
);

const centerHeadline = computed(() => {
  if (activeSlotObj.value) {
    return t("slots.youreOn", { slot: activeSlotObj.value.slotId });
  }
  return t("slots.unslottedTitle");
});

const centerGameLabel = computed(() => {
  const s = activeSlotObj.value;
  if (!s) return props.profile.name;
  return s.games[s.activeGameIndex] ?? s.games[0] ?? props.profile.name;
});

const leftVec = computed(() => ({
  x: clampNorm(props.telemetry?.left_out?.out_norm_x),
  y: clampNorm(props.telemetry?.left_out?.out_norm_y),
  dz: Math.round((props.profile.left_stick.deadzone.inner ?? 0) * 100),
}));

const rightVec = computed(() => {
  const rc = props.profile.right_stick.rc_filter;
  const rcMeta = rc.enabled
    ? rc.mode === "advanced"
      ? t("slots.rcBadge", { val: `${Math.round(rc.idle_value)}→${Math.round(rc.max_speed_value)}` })
      : t("slots.rcBadge", { val: `${Math.round(rc.filter_value)}` })
    : "";
  return {
    x: clampNorm(props.telemetry?.right_out?.out_norm_x),
    y: clampNorm(props.telemetry?.right_out?.out_norm_y),
    dz: Math.round((props.profile.right_stick.deadzone.inner ?? 0) * 100),
    rcMeta,
  };
});

function onHeroInspectZone(zone: "l-stick" | "r-aim" | "triggers" | "bumpers" | "lightbar") {
  if (zone === "l-stick") {
    emit("navigate-tool", { tab: "sticks", side: "left", section: "curve" });
  } else if (zone === "r-aim") {
    emit("navigate-tool", { tab: "sticks", side: "right", section: "curve" });
  } else if (zone === "triggers") {
    emit("navigate-tool", { tab: "triggers" });
  } else if (zone === "bumpers") {
    emit("navigate-tool", { tab: "bumpers" });
  } else {
    emit("navigate-tool", { tab: "lightbar" });
  }
}

function onClickSlotCard(slot: GameSlotEntry) {
  if (props.activeSlotId !== slot.slotId) {
    emit("activate-slot", slot.slotId);
    return;
  }
  emit("open-slot-modal", slot.slotId, slot.activeGameIndex);
}

function onClickGameRow(slot: GameSlotEntry, gameIdx: number, evt: MouseEvent) {
  evt.stopPropagation();
  if (props.activeSlotId !== slot.slotId) {
    emit("activate-slot", slot.slotId);
    return;
  }
  emit("open-slot-modal", slot.slotId, gameIdx);
}
</script>

<template>
  <div class="home-shell">
    <!-- UPPER 3-COLUMN STICK LABS HERO STAGE -->
    <section class="home-hero-stage">
      <StickDotMatrixScope
        :title="t('slots.leftWing')"
        side="left"
        :norm-x="leftVec.x"
        :norm-y="leftVec.y"
        :deadzone-inner-pct="leftVec.dz"
        accent-color="coral"
        @open-stick="emit('navigate-tool', { tab: 'sticks', side: 'left', section: 'curve' })"
      />

      <div class="home-center-stage">
        <div class="home-center-head">
          <div class="home-center-titles">
            <h2 class="home-center-headline">{{ centerHeadline }}</h2>
            <p class="home-center-sub">
              <span>{{ centerGameLabel }}</span>
              <span class="dot-sep" aria-hidden="true">·</span>
              <span class="muted">{{ profile.name }}</span>
            </p>
          </div>

          <div class="seg-group" style="width: auto">
            <button
              type="button"
              class="seg-btn"
              style="padding: 4px 10px"
              :class="{ active: profile.output_mode === 'virtual_ds4' }"
              @click="emit('set-output-mode', 'virtual_ds4')"
            >
              {{ t("profile.virtualDs4") }}
            </button>
            <button
              type="button"
              class="seg-btn"
              style="padding: 4px 10px"
              :class="{ active: profile.output_mode === 'native_pass_through' }"
              @click="emit('set-output-mode', 'native_pass_through')"
            >
              {{ t("profile.passThru") }}
            </button>
          </div>
        </div>

        <DualSenseHeroStage
          :telemetry="telemetry"
          :connected="!!telemetry?.connected"
          @inspect-zone="onHeroInspectZone"
        />
      </div>

      <StickDotMatrixScope
        :title="t('slots.rightWing')"
        side="right"
        :norm-x="rightVec.x"
        :norm-y="rightVec.y"
        :deadzone-inner-pct="rightVec.dz"
        :secondary-meta="rightVec.rcMeta"
        accent-color="coral"
        @open-stick="emit('navigate-tool', { tab: 'sticks', side: 'right', section: 'curve' })"
      />
    </section>

    <!-- LOWER STICK LABS 4-SLOT DOCK (P1..P4) -->
    <section class="slots-dock-section">
      <div class="slots-dock-head">
        <span class="slots-dock-hint">{{ t("slots.clickGameHint") }}</span>
        <button
          type="button"
          class="slots-manage-link"
          @click="emit('navigate-tool', { tab: 'settings' })"
        >
          {{ t("slots.manageAll", { count: String(store.profiles.length) }) }}
        </button>
      </div>

      <div class="slots-grid-4">
        <article
          v-for="slot in slots"
          :key="slot.slotId"
          class="slot-card"
          :class="{ active: activeSlotId === slot.slotId }"
          @click="onClickSlotCard(slot)"
        >
          <button
            type="button"
            class="slot-card-top"
            @click.stop="onClickSlotCard(slot)"
          >
            <span class="slot-id-label">{{ slot.slotId }}</span>
            <span
              v-if="activeSlotId === slot.slotId"
              class="slot-state-txt on"
            >
              {{ t("slots.onNow") }}
            </span>
            <span v-else class="slot-state-txt">
              {{ t("slots.switchTo", { slot: slot.slotId }) }}
            </span>
          </button>

          <div class="slot-games-list">
            <button
              v-for="(gameName, gIdx) in slot.games"
              :key="`${slot.slotId}-${gIdx}-${gameName}`"
              type="button"
              class="slot-game-row"
              :class="{ current: activeSlotId === slot.slotId && gIdx === slot.activeGameIndex }"
              @click="onClickGameRow(slot, gIdx, $event)"
            >
              <span class="slot-art-frame">
                <img
                  class="slot-art-img"
                  :src="resolveGameArtwork(gameName).src"
                  alt=""
                  width="64"
                  height="30"
                />
              </span>
              <span class="slot-game-title" :title="gameName">{{ gameName }}</span>
              <span
                class="status-dot"
                :class="activeSlotId === slot.slotId && gIdx === slot.activeGameIndex ? 'ok' : ''"
              ></span>
            </button>
          </div>

          <div class="slot-card-foot">
            <span class="slot-profile-ref" :title="slot.profileName">{{ slot.profileName }}</span>
            <button
              type="button"
              class="slot-cfg-icon"
              :title="t('slots.editSlotTip', { slot: slot.slotId })"
              :aria-label="t('slots.editSlotTip', { slot: slot.slotId })"
              @click.stop="emit('open-slot-modal', slot.slotId, slot.activeGameIndex)"
            >
              <NavIcon name="settings" />
            </button>
          </div>
        </article>
      </div>
    </section>
  </div>
</template>

<style scoped>
.home-shell {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 14px;
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  padding-right: 4px;
  font-variant-numeric: tabular-nums;
}

.home-hero-stage {
  display: grid;
  grid-template-columns: minmax(190px, 0.85fr) minmax(300px, 1.3fr) minmax(190px, 0.85fr);
  gap: 12px;
  align-items: center;
  flex: 1;
  min-height: 0;
}

.home-center-stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 12px;
}

.home-center-head {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.home-center-titles {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.home-center-headline {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--text);
  letter-spacing: -0.015em;
}

.home-center-sub {
  margin: 0;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--text-2);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.home-center-sub .muted {
  color: var(--muted);
}

.slots-dock-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  flex-shrink: 0;
}

.slots-dock-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.slots-dock-hint {
  font-size: 11.5px;
  color: var(--muted);
}

.slots-manage-link {
  border: none;
  background: transparent;
  padding: 2px 6px;
  border-radius: var(--radius-ctrl);
  font-size: 11.5px;
  font-weight: 500;
  color: var(--text-2);
  cursor: pointer;
  transition: color var(--dur-fast) var(--ease-ui), background-color var(--dur-fast) var(--ease-ui);
}

.slots-manage-link:hover {
  color: var(--text);
  background: var(--panel-2);
}

.slots-grid-4 {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

@media (max-width: 920px) {
  .home-hero-stage {
    grid-template-columns: 1fr;
  }
  .slots-grid-4 {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.slot-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
  padding: 12px 12px 10px;
  border-radius: 12px;
  background: var(--panel);
  border: 1px solid var(--line);
  cursor: pointer;
  min-width: 0;
  transition:
    border-color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui);
}

.slot-card:hover {
  border-color: var(--line-hi);
  background: var(--panel-2);
}

.slot-card.active {
  background: var(--panel-2);
  border-color: var(--ok);
  box-shadow: inset 0 1px 0 var(--bevel-hi);
}

.slot-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  width: 100%;
  padding: 0;
  border: none;
  background: transparent;
  cursor: pointer;
  text-align: left;
}

.slot-id-label {
  font-size: 16px;
  font-weight: 600;
  color: var(--text);
  letter-spacing: -0.01em;
}

.slot-state-txt {
  font-size: 11px;
  font-weight: 500;
  color: var(--muted);
}

.slot-state-txt.on {
  color: var(--ok);
}

.slot-games-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.slot-game-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 4px 8px 4px 4px;
  border-radius: var(--radius-ctrl);
  background: var(--well);
  border: 1px solid var(--line);
  color: var(--text-2);
  cursor: pointer;
  text-align: left;
  transition:
    border-color var(--dur-fast) var(--ease-ui),
    color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui);
}

.slot-game-row:hover,
.slot-game-row.current {
  border-color: var(--line-hi);
  color: var(--text);
}

.slot-art-frame {
  position: relative;
  display: block;
  width: 64px;
  height: 30px;
  border-radius: 5px;
  overflow: hidden;
  border: 1px solid var(--line);
  background: var(--scope-bg);
  flex-shrink: 0;
}

.slot-art-img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.slot-game-title {
  font-size: 12.5px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.slot-card-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.slot-profile-ref {
  font-size: 10.5px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.slot-cfg-icon {
  border: none;
  background: transparent;
  padding: 2px 5px;
  border-radius: 4px;
  color: var(--muted);
  font-size: 12px;
  cursor: pointer;
  line-height: 1;
}

.slot-cfg-icon:hover {
  color: var(--text);
  background: var(--well);
}
</style>
