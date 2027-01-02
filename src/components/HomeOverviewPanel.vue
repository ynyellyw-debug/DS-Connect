<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { t } from "../i18n";
import type { GyroConfig, OutputMode, ProfileState, ProfileStoreSnapshot, TelemetryFrame } from "../types";
import { GAME_SUGGESTIONS, getProfileGame, type ProfileGameMeta } from "../utils/profileGameMeta";
import { clampNorm, computeTriggerFillPct } from "../utils/heroStageGeometry";
import DualSenseHeroStage from "./DualSenseHeroStage.vue";

const props = defineProps<{
  store: ProfileStoreSnapshot;
  profile: ProfileState;
  activeIndex: number;
  telemetry: TelemetryFrame | null;
  gameMap: Record<string, ProfileGameMeta>;
  appliedFlashKey?: string;
}>();

const emit = defineEmits<{
  "select-profile": [idx: number];
  "clone-profile": [idx: number];
  "configure-profile": [idx: number];
  "create-profile": [];
  "update-game": [profileName: string, gameTag: string];
  "set-output-mode": [mode: OutputMode];
  "navigate-tool": [
    target:
      | { tab: "sticks"; side: "left" | "right"; section?: "curve" | "filters" | "bitzones" }
      | { tab: "triggers" | "bumpers" | "gyro" | "lightbar" | "settings" }
  ];
}>();

const editingGameProfile = ref<string | null>(null);
const draftGameTag = ref("");
const gameInputRef = ref<HTMLInputElement | null>(null);

function setGameInputRef(el: unknown) {
  if (el instanceof HTMLInputElement) {
    gameInputRef.value = el;
  } else if (editingGameProfile.value === null) {
    gameInputRef.value = null;
  }
}

function beginEditGame(profileName: string) {
  editingGameProfile.value = profileName;
  draftGameTag.value = getProfileGame(props.gameMap, profileName);
  void nextTick(() => {
    gameInputRef.value?.focus();
    gameInputRef.value?.select();
  });
}

function formatTriggerHairLabel(mode: ProfileState["left_trigger"]["hair_mode"]): string {
  if (mode === "fixed") return t("trig.modeFixed");
  if (mode === "adaptive") return t("trig.modeRapid");
  return t("trig.modeOff");
}

function formatGyroModeLabel(enabled: boolean | undefined, mode: GyroConfig["output_mode"] | undefined): string {
  if (!enabled) return t("nav.offTag");
  if (mode === "mouse_direct") return t("nav.mouseTag");
  if (mode === "stick_fusion") return t("nav.fusionTag");
  if (mode === "hybrid_ads_stick") return t("nav.hybridTag");
  return t("nav.offTag");
}

function commitEditGame(profileName: string) {
  if (editingGameProfile.value !== profileName) return;
  emit("update-game", profileName, draftGameTag.value);
  editingGameProfile.value = null;
}

function cancelEditGame() {
  editingGameProfile.value = null;
}

function formatPct(norm: number | undefined): string {
  const v = Math.round((norm ?? 0) * 100);
  return `${v}%`;
}

function formatCurve(p: ProfileState["right_stick"]["curve_mode"]): string {
  if (p.type === "linear") return t("stick.curveLinear");
  if (p.type === "concave") return `${t("stick.curveConcave")} ${Math.round(p.curvature * 100)}%`;
  if (p.type === "convex") return `${t("stick.curveConvex")} ${Math.round(p.curvature * 100)}%`;
  return t("stick.curveCustom");
}

function formatRcSummary(st: ProfileState["right_stick"]): string {
  if (!st.rc_filter.enabled) return t("home.bitZonesOff");
  return `${Math.round(st.rc_filter.idle_value)} → ${Math.round(st.rc_filter.max_speed_value)}`;
}

const leftLive = computed(() => ({
  x: (clampNorm(props.telemetry?.left_out?.out_norm_x) * 100).toFixed(1),
  y: (clampNorm(props.telemetry?.left_out?.out_norm_y) * 100).toFixed(1),
  l2Pct: computeTriggerFillPct(props.telemetry?.left_trigger_out?.out_norm),
}));

const rightLive = computed(() => ({
  x: (clampNorm(props.telemetry?.right_out?.out_norm_x) * 100).toFixed(1),
  y: (clampNorm(props.telemetry?.right_out?.out_norm_y) * 100).toFixed(1),
  r2Pct: computeTriggerFillPct(props.telemetry?.right_trigger_out?.out_norm),
}));

const activeGameTag = computed(() => getProfileGame(props.gameMap, props.profile.name));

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
</script>

<template>
  <div class="home-shell">
    <!-- UPPER 3-COLUMN LIVE TELEMETRY HERO -->
    <section class="home-hero-grid">
      <!-- LEFT STICK & TRIGGER SNAPSHOT -->
      <div class="ctrl-card home-side-card">
        <div class="card-title">
          <span>{{ t("home.leftColTitle") }}</span>
          <span class="pill">
            <span class="status-dot" :class="telemetry?.connected ? 'ok' : ''"></span>
            L {{ formatPct(profile.left_stick.deadzone.inner) }} DZ
          </span>
        </div>

        <div class="home-kv-list">
          <div class="home-kv-row">
            <span class="home-kv-k">LX / LY</span>
            <span class="home-kv-v mono">{{ leftLive.x }}%, {{ leftLive.y }}%</span>
          </div>
          <div class="home-kv-row">
            <span class="home-kv-k">{{ t("home.deadzoneLabel") }}</span>
            <span class="home-kv-v">{{ formatPct(profile.left_stick.deadzone.inner) }} – {{ formatPct(profile.left_stick.deadzone.outer) }}</span>
          </div>
          <div class="home-kv-row">
            <span class="home-kv-k">{{ t("home.curveLabel") }}</span>
            <span class="home-kv-v">{{ formatCurve(profile.left_stick.curve_mode) }}</span>
          </div>
          <div class="home-kv-row">
            <span class="home-kv-k">L2</span>
            <span class="home-kv-v">{{ leftLive.l2Pct }}% · {{ formatTriggerHairLabel(profile.left_trigger.hair_mode) }}</span>
          </div>
        </div>

        <div class="home-side-actions">
          <button
            type="button"
            class="btn btn-sm"
            @click="emit('navigate-tool', { tab: 'sticks', side: 'left', section: 'curve' })"
          >
            {{ t("home.configureLeft") }}
          </button>
          <button
            type="button"
            class="btn btn-sm btn-ghost"
            @click="emit('navigate-tool', { tab: 'triggers' })"
          >
            {{ t("home.configureTriggers") }}
          </button>
        </div>
      </div>

      <!-- CENTER SCULPTED DUALSENSE STAGE -->
      <div class="oled-stage home-center-stage">
        <div class="home-center-head">
          <div class="home-center-id">
            <span class="home-eyebrow">{{ t("home.centerActiveLabel") }}</span>
            <div class="home-active-name-row">
              <strong class="home-active-title">{{ profile.name }}</strong>
              <span class="pill">
                <span class="status-dot coral"></span>
                {{ activeGameTag }}
              </span>
            </div>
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

      <!-- RIGHT STICK, RECOIL & GYRO SNAPSHOT -->
      <div class="ctrl-card home-side-card">
        <div class="card-title">
          <span>{{ t("home.rightColTitle") }}</span>
          <span class="pill">
            <span class="status-dot coral"></span>
            R {{ formatPct(profile.right_stick.deadzone.inner) }} DZ
          </span>
        </div>

        <div class="home-kv-list">
          <div class="home-kv-row">
            <span class="home-kv-k">RX / RY</span>
            <span class="home-kv-v mono">{{ rightLive.x }}%, {{ rightLive.y }}%</span>
          </div>
          <div class="home-kv-row">
            <span class="home-kv-k">{{ t("home.rcLabel") }}</span>
            <span class="home-kv-v">{{ formatRcSummary(profile.right_stick) }}</span>
          </div>
          <div class="home-kv-row">
            <span class="home-kv-k">{{ t("home.bitZonesLabel") }}</span>
            <span class="home-kv-v">
              {{ profile.right_stick.bit_zones?.enabled ? t("home.bitZonesOn") : t("home.bitZonesOff") }}
            </span>
          </div>
          <div class="home-kv-row">
            <span class="home-kv-k">{{ t("home.gyroLabel") }} / R2</span>
            <span class="home-kv-v">
              {{ formatGyroModeLabel(profile.gyro?.enabled, profile.gyro?.output_mode) }} · {{ rightLive.r2Pct }}%
            </span>
          </div>
        </div>

        <div class="home-side-actions">
          <button
            type="button"
            class="btn btn-sm"
            @click="emit('navigate-tool', { tab: 'sticks', side: 'right', section: 'curve' })"
          >
            {{ t("home.configureRight") }}
          </button>
          <button
            type="button"
            class="btn btn-sm btn-ghost"
            @click="emit('navigate-tool', { tab: 'gyro' })"
          >
            {{ t("home.configureGyro") }}
          </button>
        </div>
      </div>
    </section>

    <!-- LOWER PER-GAME PROFILE CARDS -->
    <section class="home-profiles-section">
      <div class="home-profiles-head">
        <div>
          <h2 class="home-sec-title">{{ t("home.gamesTitle") }}</h2>
          <p class="home-sec-sub">{{ t("home.gamesSubtitle") }}</p>
        </div>
        <div class="home-profiles-head-actions">
          <span class="pill">{{ store.profiles.length === 1 ? t("home.profileCountSingular") : t("home.profilesCount", { count: store.profiles.length }) }}</span>
          <button
            type="button"
            class="btn btn-sm"
            @click="emit('navigate-tool', { tab: 'settings' })"
          >
            {{ t("home.openProfileManager") }}
          </button>
          <button
            type="button"
            class="btn btn-sm btn-primary"
            :class="{ 'just-applied': appliedFlashKey === 'home-new-profile' }"
            @click="emit('create-profile')"
          >
            + {{ t("home.newProfile") }}
          </button>
        </div>
      </div>

      <div class="home-profiles-grid">
        <article
          v-for="(prof, idx) in store.profiles"
          :key="`${idx}-${prof.name}`"
          class="home-profile-card"
          :class="{ active: idx === activeIndex }"
        >
          <div class="hpc-top">
            <span class="hpc-slot">P{{ idx + 1 }}</span>

            <div class="hpc-game-wrap" v-if="editingGameProfile === prof.name">
              <input
                :ref="setGameInputRef"
                v-model="draftGameTag"
                type="text"
                maxlength="36"
                :list="`game-suggest-${idx}`"
                class="hpc-game-input"
                @keydown.enter.prevent="commitEditGame(prof.name)"
                @keydown.esc.prevent="cancelEditGame"
                @blur="commitEditGame(prof.name)"
              />
              <datalist :id="`game-suggest-${idx}`">
                <option v-for="sug in GAME_SUGGESTIONS" :key="sug" :value="sug" />
              </datalist>
            </div>
            <button
              v-else
              type="button"
              class="hpc-game-chip"
              :title="t('home.editGame')"
              @click="beginEditGame(prof.name)"
            >
              <span class="status-dot" :class="idx === activeIndex ? 'ok' : ''"></span>
              <span>{{ getProfileGame(gameMap, prof.name) }}</span>
            </button>
          </div>

          <h3 class="hpc-title" :title="prof.name">{{ prof.name }}</h3>

          <div class="hpc-specs">
            <div class="hpc-spec">
              <span class="hpc-k">{{ t("home.deadzoneLabel") }}</span>
              <span class="hpc-v">
                R {{ formatPct(prof.right_stick.deadzone.inner) }} / L {{ formatPct(prof.left_stick.deadzone.inner) }}
              </span>
            </div>
            <div class="hpc-spec">
              <span class="hpc-k">{{ t("home.rcLabel") }}</span>
              <span class="hpc-v">{{ formatRcSummary(prof.right_stick) }}</span>
            </div>
            <div class="hpc-spec">
              <span class="hpc-k">{{ t("home.outputLabel") }}</span>
              <span class="hpc-v">
                {{ prof.output_mode === "virtual_ds4" ? t("profile.virtualDs4") : t("profile.passThru") }}
              </span>
            </div>
          </div>

          <div class="hpc-actions">
            <button
              type="button"
              class="btn btn-sm"
              :class="{ 'btn-selected': idx === activeIndex }"
              :disabled="idx === activeIndex"
              @click="emit('select-profile', idx)"
            >
              {{ idx === activeIndex ? t("home.activeBadge") : t("home.activate") }}
            </button>
            <button
              type="button"
              class="btn btn-sm btn-ghost"
              @click="emit('clone-profile', idx)"
            >
              {{ t("home.clone") }}
            </button>
            <button
              type="button"
              class="btn btn-sm"
              @click="emit('configure-profile', idx)"
            >
              {{ t("home.configure") }}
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
  gap: 14px;
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  padding-right: 4px;
  font-variant-numeric: tabular-nums;
}

.home-hero-grid {
  display: grid;
  grid-template-columns: minmax(220px, 0.85fr) minmax(300px, 1.3fr) minmax(220px, 0.85fr);
  gap: 12px;
  align-items: stretch;
}

.home-side-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
}

.home-kv-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.home-kv-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 12px;
  padding: 6px 0 8px;
  border-bottom: 1px solid var(--line);
}

.home-kv-row:last-child {
  border-bottom: none;
  padding-bottom: 0;
}

.home-kv-k {
  color: var(--muted);
}

.home-kv-v {
  color: var(--text);
  font-weight: 500;
  text-align: right;
  white-space: nowrap;
}

.home-side-actions {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.home-center-stage {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
  padding: 12px 16px;
}

.home-center-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.home-center-id {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.home-eyebrow {
  font-size: 11px;
  color: var(--muted);
}

.home-active-name-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.home-active-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 240px;
}

.home-profiles-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.home-profiles-head {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  padding-top: 4px;
  border-top: 1px solid var(--line);
}

.home-sec-title {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
  color: var(--text);
}

.home-sec-sub {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--muted);
}

.home-profiles-head-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.home-profiles-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
}

@media (max-width: 980px) {
  .home-profiles-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 600px) {
  .home-profiles-grid {
    grid-template-columns: 1fr;
  }
}

.home-profile-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
  padding: 12px;
  border-radius: var(--radius-card);
  background: var(--panel);
  border: 1px solid var(--line);
  transition:
    border-color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui);
}

.home-profile-card:hover {
  border-color: var(--line-hi);
}

.home-profile-card.active {
  background: var(--panel-2);
  border-color: var(--line-hi);
  box-shadow: inset 0 2px 0 var(--coral);
}

.hpc-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.hpc-slot {
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
}

.hpc-game-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--well);
  border: 1px solid var(--line);
  color: var(--text-2);
  font-size: 11px;
  font-weight: 500;
  cursor: pointer;
  max-width: 170px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hpc-game-chip:hover {
  border-color: var(--line-hi);
  color: var(--text);
}

.hpc-game-input {
  width: 140px;
  height: 24px;
  padding: 2px 8px;
  font-size: 11px;
  border-radius: var(--radius-ctrl);
  border: 1px solid var(--coral);
  background: var(--well);
  color: var(--text);
}

.hpc-title {
  margin: 0;
  font-size: 13.5px;
  font-weight: 600;
  color: var(--text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.hpc-specs {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.hpc-spec {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 11.5px;
}

.hpc-k {
  color: var(--muted);
}

.hpc-v {
  color: var(--text-2);
  font-weight: 500;
}

.hpc-actions {
  display: grid;
  grid-template-columns: auto auto 1fr;
  gap: 6px;
}

@media (max-width: 960px) {
  .home-hero-grid {
    grid-template-columns: 1fr;
  }
}
</style>
