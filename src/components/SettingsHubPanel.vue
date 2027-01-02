<script setup lang="ts">
import { computed, defineAsyncComponent, ref, watch } from "vue";
import NavIcon from "./NavIcon.vue";
import { LOCALE_OPTIONS, locale, setLocale, t } from "../i18n";
import { findThemeConcept, type DesignPreferences } from "../themes";
import { GAME_SUGGESTIONS, getProfileGame, type ProfileGameMeta } from "../utils/profileGameMeta";
import type { DecodedSharePayload } from "../utils/profileShareCode";
import type { HardwareSubTabId, SettingsTabId } from "../utils/settingsRoute";
import ProfileShareBar from "./ProfileShareBar.vue";
import type {
  DualStickModuleConfig,
  DualTriggerHardwareConfig,
  HardwareSwitchConfig,
  ModulePresetInfo,
  ModuleProbeResult,
  OutputMode,
  ProfileStoreSnapshot,
  StickSide,
  SwitchPresetInfo,
  TelemetryFrame,
  TriggerPresetInfo,
  UsbPollingStatus,
} from "../types";

const ThemeStudioPanel = defineAsyncComponent(() => import("./ThemeStudioPanel.vue"));
const AnalogModulePanel = defineAsyncComponent(() => import("./AnalogModulePanel.vue"));
const UsbPollingPanel = defineAsyncComponent(() => import("./UsbPollingPanel.vue"));

const props = defineProps<{
  subTab: SettingsTabId;
  hardwareSubTab: HardwareSubTabId;
  prefs: DesignPreferences;
  store: ProfileStoreSnapshot;
  telemetry: TelemetryFrame | null;
  usbStatus: UsbPollingStatus | null;
  modulePresets: ModulePresetInfo[];
  triggerPresets: TriggerPresetInfo[];
  switchPresets: SwitchPresetInfo[];
  hardwareModules: DualStickModuleConfig;
  hardwareTriggers: DualTriggerHardwareConfig;
  hardwareSwitches: HardwareSwitchConfig;
  lastProbeResult: ModuleProbeResult | null;
  appliedFlashKey: string;
  gameMap?: Record<string, ProfileGameMeta>;
  saveStatus?: "saved" | "saving";
}>();

const emit = defineEmits<{
  (e: "update:subTab", tab: SettingsTabId): void;
  (e: "update:hardwareSubTab", tab: HardwareSubTabId): void;
  (e: "update:prefs", next: DesignPreferences): void;
  (e: "switch-profile", idx: number): void;
  (e: "quick-profile", kind: string): void;
  (e: "create-profile"): void;
  (e: "rename-profile", name: string): void;
  (e: "delete-profile"): void;
  (
    e: "import-profile",
    payload: DecodedSharePayload,
    opts: { profileName: string; replaceActive: boolean },
  ): void;
  (e: "set-output-mode", mode: OutputMode): void;
  (e: "update-game", profileName: string, gameTag: string): void;
  (e: "update-hardware-modules", config: DualStickModuleConfig, immediate: boolean): void;
  (e: "update-hardware-triggers", config: DualTriggerHardwareConfig, immediate: boolean): void;
  (e: "update-hardware-switches", config: HardwareSwitchConfig, immediate: boolean): void;
  (e: "reset-switch-stats"): void;
  (e: "start-probe", side: StickSide): void;
  (e: "advance-probe"): void;
  (e: "finish-probe"): void;
  (e: "cancel-probe"): void;
  (e: "usb-status-updated", status: UsbPollingStatus): void;
  (e: "inspect-zone", zone: "r-aim" | "l-stick" | "dsp" | "triggers" | "bumpers"): void;
  (e: "notify", msg: string, flashKey?: string): void;
}>();

const activeProfile = computed(() => {
  const idx = Math.min(Math.max(props.store.active_index, 0), Math.max(0, props.store.profiles.length - 1));
  return props.store.profiles[idx] ?? null;
});

const analogSubTab = computed<"sticks" | "triggers" | "switches">(() =>
  props.hardwareSubTab === "usb" ? "sticks" : props.hardwareSubTab
);

const editingInlineName = ref(false);
const draftInlineName = ref("");
const copiedPath = ref(false);

watch(activeProfile, (p) => {
  if (p && !editingInlineName.value) {
    draftInlineName.value = p.name;
  }
});

function beginRename() {
  if (!activeProfile.value) return;
  draftInlineName.value = activeProfile.value.name;
  editingInlineName.value = true;
}

function submitRename() {
  editingInlineName.value = false;
  const clean = draftInlineName.value.trim();
  if (!clean) return;
  emit("rename-profile", clean);
}

async function copyStoragePath() {
  const p = props.store.storage_path;
  if (!p) return;
  try {
    await navigator.clipboard.writeText(p);
    copiedPath.value = true;
    emit("notify", `${t("settings.copied")}: ${p}`, "copy-store-path");
    window.setTimeout(() => {
      copiedPath.value = false;
    }, 1500);
  } catch {
    emit("notify", p);
  }
}

function onSelectLocale(code: "en" | "id" | "ja", label: string) {
  setLocale(code);
  emit("notify", `${t("settings.langTitle")}: ${label}`, `lang:${code}`);
}

const activeThemeName = computed(() => findThemeConcept(props.prefs.themeId).name);
</script>

<template>
  <div class="settings-hub">
    <!-- TAB 1: GENERAL & LANGUAGE -->
    <div v-if="subTab === 'general'" class="settings-grid">
      <section class="ctrl-card settings-card">
        <div class="settings-head">
          <div>
            <h2 class="settings-title">{{ t("settings.langTitle") }}</h2>
            <p class="settings-sub">{{ t("settings.langDesc") }}</p>
          </div>
          <span class="pill info mono">
            <NavIcon name="globe" />
            <span>{{ locale.toUpperCase() }}</span>
          </span>
        </div>

        <div class="lang-grid" role="radiogroup" :aria-label="t('settings.langTitle')">
          <button
            v-for="opt in LOCALE_OPTIONS"
            :key="opt.code"
            type="button"
            class="lang-card"
            :class="{ active: locale === opt.code, 'just-applied': appliedFlashKey === `lang:${opt.code}` }"
            :aria-checked="locale === opt.code"
            role="radio"
            @click="onSelectLocale(opt.code, opt.nativeLabel)"
          >
            <div class="lang-card-top">
              <span class="lang-name">{{ opt.nativeLabel }}</span>
              <span class="lang-badge mono">{{ locale === opt.code ? t("settings.langActive") : opt.shortLabel }}</span>
            </div>
            <span class="lang-sample">{{ opt.sample }}</span>
          </button>
        </div>
      </section>

      <section class="ctrl-card settings-card" v-if="activeProfile">
        <div class="settings-head">
          <div>
            <h2 class="settings-title">{{ t("settings.profileSection") }}</h2>
            <p class="settings-sub">{{ t("settings.profileSectionDesc") }}</p>
          </div>
          <button type="button" class="btn btn-sm" @click="emit('update:subTab', 'appearance')">
            {{ activeThemeName }}
          </button>
        </div>

        <div class="settings-row">
          <div class="settings-row-label">
            <span>{{ t("profile.activeLabel") }}</span>
            <span class="field-label">{{ activeProfile.name }}</span>
          </div>
          <div class="settings-row-ctrl">
            <select
              v-if="!editingInlineName"
              :aria-label="t('settings.selectProfileAria')"
              :value="String(store.active_index)"
              @change="emit('switch-profile', Number(($event.target as HTMLSelectElement).value))"
            >
              <option v-for="(p, idx) in store.profiles" :key="idx" :value="String(idx)">
                {{ p.name }}
              </option>
            </select>
            <div v-else class="field-row">
              <input
                v-model="draftInlineName"
                class="settings-input"
                :aria-label="t('settings.profileNameAria')"
                @keyup.enter="submitRename"
                @keyup.esc="editingInlineName = false"
              />
              <button type="button" class="btn btn-primary btn-sm" @click="submitRename">{{ t("profile.confirmOk") }}</button>
              <button type="button" class="btn btn-sm" @click="editingInlineName = false">{{ t("profile.cancel") }}</button>
            </div>
          </div>
        </div>

        <div class="settings-actions-row">
          <button
            type="button"
            class="btn btn-sm"
            :class="{ 'just-applied': appliedFlashKey === 'profile-new' }"
            @click="emit('create-profile')"
          >
            {{ t("profile.cloneActive") }}
          </button>
          <button type="button" class="btn btn-sm" @click="emit('quick-profile', 'casual')">
            {{ t("profile.quickCasual") }}
          </button>
          <button type="button" class="btn btn-sm" @click="emit('quick-profile', 'fps_aa')">
            {{ t("profile.quickFpsAa") }}
          </button>
          <button
            type="button"
            class="btn btn-sm"
            :class="{ 'just-applied': appliedFlashKey === 'profile-rename' }"
            @click="beginRename"
          >
            {{ t("profile.rename") }}
          </button>
          <button
            type="button"
            class="btn btn-sm"
            :disabled="store.profiles.length <= 1"
            @click="emit('delete-profile')"
          >
            {{ t("profile.delete") }}
          </button>
        </div>

        <div class="settings-row">
          <div class="settings-row-label">
            <span>{{ t("share.title") }}</span>
            <span class="field-label">{{ t("share.calPreservedHint") }}</span>
          </div>
          <div class="settings-row-ctrl settings-share-ctrl">
            <ProfileShareBar
              :profile="activeProfile"
              :game-tag="getProfileGame(gameMap ?? {}, activeProfile.name)"
              :applied-flash-key="appliedFlashKey"
              @import-profile="(payload, opts) => emit('import-profile', payload, opts)"
              @notify="(msg, fk) => emit('notify', msg, fk)"
            />
          </div>
        </div>

        <div class="settings-row">
          <div class="settings-row-label">
            <span>{{ t("home.gameLabel") }}</span>
            <span class="field-label">{{ activeProfile.name }}</span>
          </div>
          <div class="settings-row-ctrl">
            <input
              type="text"
              class="settings-input"
              maxlength="36"
              list="settings-profile-game-suggest"
              :aria-label="t('home.gameLabel')"
              :value="getProfileGame(gameMap ?? {}, activeProfile.name)"
              @change="emit('update-game', activeProfile.name, ($event.target as HTMLInputElement).value)"
            />
            <datalist id="settings-profile-game-suggest">
              <option v-for="sug in GAME_SUGGESTIONS" :key="sug" :value="sug" />
            </datalist>
          </div>
        </div>

        <div class="settings-row">
          <div class="settings-row-label">
            <span>{{ t("settings.outputModeLabel") }}</span>
          </div>
          <div class="seg-group">
            <button
              type="button"
              class="seg-btn"
              :class="{ active: activeProfile.output_mode === 'virtual_ds4' }"
              @click="emit('set-output-mode', 'virtual_ds4')"
            >
              {{ t("profile.virtualDs4") }}
            </button>
            <button
              type="button"
              class="seg-btn"
              :class="{ active: activeProfile.output_mode === 'native_pass_through' }"
              @click="emit('set-output-mode', 'native_pass_through')"
            >
              {{ t("profile.passThru") }}
            </button>
          </div>
        </div>

        <div class="settings-row">
          <div class="settings-row-label">
            <span>{{ t("settings.storagePathLabel") }}</span>
            <span class="field-label mono path-trunc" :title="store.storage_path">{{ store.storage_path }}</span>
          </div>
          <button
            type="button"
            class="btn btn-sm"
            :class="{ 'just-applied': copiedPath }"
            @click="copyStoragePath"
          >
            {{ copiedPath ? t("settings.copied") : t("settings.copyPath") }}
          </button>
        </div>
      </section>

      <section class="ctrl-card settings-card">
        <div class="settings-head">
          <div>
            <h2 class="settings-title">{{ t("home.outputLabel") }} & ViGEmBus</h2>
            <p class="settings-sub">{{ telemetry?.connected ? telemetry.device_name : t("hw.simulator") }}</p>
          </div>
          <span class="pill">
            <span class="status-dot" :class="saveStatus === 'saving' ? 'warn' : 'ok'"></span>
            {{ saveStatus === "saving" ? t("profile.saving") : t("profile.saved") }}
          </span>
        </div>

        <div class="diag-grid-2">
          <div class="tel-cell">
            <span class="tel-k">ViGEmBus</span>
            <span class="tel-v diag-dot-val">
              <span class="status-dot" :class="telemetry?.vigem_available ? 'ok' : 'warn'"></span>
              {{ telemetry?.vigem_available ? t("hw.vigemOk") : t("hw.vigemOff") }}
            </span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">HidHide</span>
            <span class="tel-v diag-dot-val">
              <span class="status-dot" :class="telemetry?.hidhide_detected ? 'ok' : 'info'"></span>
              {{ telemetry?.hidhide_detected ? t("hw.hidhideOk") : t("hw.hidhideOff") }}
            </span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">{{ t("home.gameLabel") }}</span>
            <span class="tel-v">{{ getProfileGame(gameMap ?? {}, activeProfile.name) }}</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">{{ t("settings.outputModeLabel") }}</span>
            <span class="tel-v">
              {{ activeProfile.output_mode === "virtual_ds4" ? t("profile.virtualDs4") : t("profile.passThru") }}
            </span>
          </div>
        </div>
      </section>

      <section class="ctrl-card settings-card">
        <div class="settings-head">
          <h2 class="settings-title">{{ t("settings.diagnosticsTitle") }}</h2>
          <button type="button" class="btn btn-sm" @click="emit('update:subTab', 'hardware'); emit('update:hardwareSubTab', 'usb')">
            {{ t("settings.hwTabUsb") }}
          </button>
        </div>

        <div class="diag-grid-2">
          <div class="tel-cell">
            <span class="tel-k">{{ t("settings.hostPoll") }}</span>
            <span class="tel-v diag-dot-val">
              <span class="status-dot info"></span>
              {{ telemetry?.polling_hz ?? 0 }} Hz
            </span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">{{ t("settings.mcuRate") }}</span>
            <span class="tel-v diag-dot-val">
              <span class="status-dot ok"></span>
              {{ telemetry?.mcu_hz ?? 0 }} Hz
            </span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">{{ t("settings.monitorHz") }}</span>
            <span class="tel-v">{{ telemetry?.monitor_hz ?? 60 }} Hz</span>
          </div>
          <div class="tel-cell">
            <span class="tel-k">{{ t("settings.firmware") }}</span>
            <span class="tel-v">
              {{
                telemetry?.firmware_info
                  ? `FW ${telemetry.firmware_info.fw_version}`
                  : telemetry?.connected
                    ? "DualSense"
                    : t("settings.notAvailable")
              }}
            </span>
          </div>
        </div>
      </section>
    </div>

    <!-- TAB 2: APPEARANCE (DESIGN STUDIO) -->
    <section v-else-if="subTab === 'appearance'" class="oled-stage settings-scroll-stage">
      <ThemeStudioPanel
        :prefs="prefs"
        :telemetry="telemetry"
        @update:prefs="(n) => emit('update:prefs', n)"
        @applied="(msg) => emit('notify', msg)"
        @inspect-zone="(z) => emit('inspect-zone', z)"
      />
    </section>

    <!-- TAB 3: HARDWARE & USB (4 FLAT SUB-TABS) -->
    <div v-else class="settings-hw-wrap">
      <div class="settings-hw-bar">
        <div class="seg-group seg-4" role="tablist" :aria-label="t('settings.tabHardware')">
          <button
            type="button"
            class="seg-btn"
            :class="{ active: hardwareSubTab === 'sticks' }"
            @click="emit('update:hardwareSubTab', 'sticks')"
          >
            {{ t("settings.hwTabSticks") }}
          </button>
          <button
            type="button"
            class="seg-btn"
            :class="{ active: hardwareSubTab === 'triggers' }"
            @click="emit('update:hardwareSubTab', 'triggers')"
          >
            {{ t("settings.hwTabTriggers") }}
          </button>
          <button
            type="button"
            class="seg-btn"
            :class="{ active: hardwareSubTab === 'switches' }"
            @click="emit('update:hardwareSubTab', 'switches')"
          >
            {{ t("settings.hwTabSwitches") }}
          </button>
          <button
            type="button"
            class="seg-btn"
            :class="{ active: hardwareSubTab === 'usb' }"
            @click="emit('update:hardwareSubTab', 'usb')"
          >
            {{ t("settings.hwTabUsb") }}
          </button>
        </div>
      </div>

      <section v-if="hardwareSubTab === 'usb'" class="oled-stage settings-scroll-stage">
        <UsbPollingPanel
          :telemetry="telemetry"
          @status-updated="(s) => emit('usb-status-updated', s)"
          @applied="(msg) => emit('notify', msg)"
        />
      </section>

      <AnalogModulePanel
        v-else
        :config="hardwareModules"
        :trigger-config="hardwareTriggers"
        :switch-config="hardwareSwitches"
        :presets="modulePresets"
        :trigger-presets="triggerPresets"
        :switch-presets="switchPresets"
        :telemetry="telemetry"
        :last-probe-result="lastProbeResult"
        :applied-flash-key="appliedFlashKey"
        :initial-sub-tab="analogSubTab"
        :hide-sub-tab-nav="true"
        @update-config="(c, imm) => emit('update-hardware-modules', c, imm)"
        @update-triggers="(c, imm) => emit('update-hardware-triggers', c, imm)"
        @update-switches="(c, imm) => emit('update-hardware-switches', c, imm)"
        @reset-switch-stats="emit('reset-switch-stats')"
        @start-probe="(s) => emit('start-probe', s)"
        @advance-probe="emit('advance-probe')"
        @finish-probe="emit('finish-probe')"
        @cancel-probe="emit('cancel-probe')"
        @notify="(msg, fk) => emit('notify', msg, fk ?? '')"
      />
    </div>
  </div>
</template>

<style scoped>
.settings-hub {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}

.settings-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
  align-content: start;
  overflow-y: auto;
  padding-right: 4px;
}

.settings-card {
  gap: 12px;
  padding: 16px;
}

.settings-span-2 {
  grid-column: 1 / -1;
}

.settings-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.settings-title {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
  color: var(--text);
}

.settings-sub {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--muted);
  line-height: 1.45;
}

.lang-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

.lang-card {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 6px;
  padding: 12px;
  border-radius: var(--radius-card);
  border: 1px solid var(--line);
  background: var(--panel);
  color: var(--text);
  cursor: pointer;
  text-align: left;
  transition:
    border-color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui),
    transform var(--dur-fast) var(--ease-ui);
}

.lang-card:hover {
  border-color: var(--line-hi);
  background: var(--panel-2);
}

.lang-card.active {
  border-color: var(--line-hi);
  background: var(--panel-2);
  box-shadow: inset 0 1px 0 var(--bevel-hi), inset 0 -2px 0 var(--coral);
}

.diag-grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  overflow: hidden;
  background: var(--panel);
}

.diag-grid-2 .tel-cell {
  padding: 10px 12px;
  border-right: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}

.diag-grid-2 .tel-cell:nth-child(2n) {
  border-right: none;
}

.diag-grid-2 .tel-cell:nth-last-child(-n + 2) {
  border-bottom: none;
}

.diag-dot-val {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.lang-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.lang-name {
  font-weight: 600;
  font-size: 13px;
}

.lang-badge {
  font-size: 10.5px;
  color: var(--muted);
}

.lang-card.active .lang-badge {
  color: var(--coral);
  font-weight: 600;
}

.lang-sample {
  font-size: 11.5px;
  color: var(--muted);
}

.settings-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-top: 10px;
  border-top: 1px solid var(--line);
  flex-wrap: wrap;
}

.settings-row-label {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--text-2);
}

.settings-row-ctrl {
  min-width: 200px;
}

.settings-share-ctrl {
  flex: 1 1 320px;
  max-width: 520px;
}

.settings-row-ctrl select,
.settings-input {
  width: 100%;
  background: var(--panel);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 5px 10px;
}

.settings-actions-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.path-trunc {
  max-width: 340px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.settings-scroll-stage {
  flex: 1;
  min-height: 0;
  min-width: 0;
  overflow-y: auto;
  overflow-x: hidden;
}

.settings-hw-wrap {
  display: flex;
  flex-direction: column;
  gap: 12px;
  flex: 1;
  min-height: 0;
  min-width: 0;
}

.settings-hw-bar {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  flex-shrink: 0;
}

.seg-4 {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

@media (max-width: 860px) {
  .settings-grid,
  .lang-grid {
    grid-template-columns: 1fr;
  }
}
</style>
