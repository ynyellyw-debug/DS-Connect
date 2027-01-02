<script setup lang="ts">
import { computed, ref } from "vue";
import HairlineConsole from "./HairlineConsole.vue";
import { t } from "../i18n";
import {
  ACCENT_SWATCHES,
  DEFAULT_DESIGN_PREFS,
  THEME_CONCEPTS,
  type DesignPreferences,
  type LayoutMode,
  type MotionMode,
  type RadiusMode,
  type SurfaceMode,
  type ThemeConcept,
  type TypographyVoiceMode,
} from "../themes";
import type { TelemetryFrame } from "../types";

const props = defineProps<{
  prefs: DesignPreferences;
  telemetry?: TelemetryFrame | null;
}>();

const emit = defineEmits<{
  (e: "update:prefs", next: DesignPreferences): void;
  (e: "applied", message: string): void;
  (e: "inspect-zone", zone: "r-aim" | "l-stick" | "dsp" | "triggers" | "bumpers"): void;
}>();

const lockLayout = ref(false);
const flashKey = ref("");
let flashTimer: number | null = null;

function flash(key: string, message: string) {
  flashKey.value = key;
  if (flashTimer !== null) window.clearTimeout(flashTimer);
  flashTimer = window.setTimeout(() => {
    flashKey.value = "";
  }, 1200);
  emit("applied", message);
}

const activeConcept = computed(
  () => THEME_CONCEPTS.find((c) => c.id === props.prefs.themeId) ?? THEME_CONCEPTS[0]
);

function selectConcept(concept: ThemeConcept) {
  if (lockLayout.value) {
    emit("update:prefs", {
      ...props.prefs,
      themeId: concept.id,
      customAccent: null,
    });
    flash(`concept:${concept.id}`, `${t("studio.concepts")}: ${concept.name}`);
  } else {
    emit("update:prefs", {
      themeId: concept.id,
      layout: concept.recommended.layout,
      surface: concept.recommended.surface,
      radius: concept.recommended.radius,
      motion: props.prefs.motion,
      typographyVoice: props.prefs.typographyVoice ?? "auto",
      customAccent: null,
    });
    flash(`concept:${concept.id}`, `${t("studio.concepts")}: ${concept.name}`);
  }
}

function patchPref<K extends keyof DesignPreferences>(key: K, val: DesignPreferences[K], label: string) {
  emit("update:prefs", {
    ...props.prefs,
    [key]: val,
  });
  flash(`pref:${String(key)}`, label);
}

function resetStudio() {
  emit("update:prefs", { ...DEFAULT_DESIGN_PREFS });
  flash("reset-studio", "Reset to Obsidian Studio");
}

const layoutModes: Array<{ id: LayoutMode; label: string }> = [
  { id: "console", label: "Docked" },
  { id: "floating", label: "Floating" },
  { id: "compact", label: "Compact" },
  { id: "topbar", label: "Topbar" },
];

const surfaceModes: Array<{ id: SurfaceMode; label: string }> = [
  { id: "matte", label: "Matte" },
  { id: "elevated", label: "Tactile" },
  { id: "glass", label: "Frost" },
];

const radiusModes: Array<{ id: RadiusMode; label: string }> = [
  { id: "sharp", label: "4px" },
  { id: "precision", label: "8px" },
  { id: "soft", label: "12px" },
];

const typoVoices: Array<{ id: TypographyVoiceMode; labelKey: "studio.typoAuto" | "studio.typoSans" | "studio.typoMono" }> = [
  { id: "auto", labelKey: "studio.typoAuto" },
  { id: "sans", labelKey: "studio.typoSans" },
  { id: "mono", labelKey: "studio.typoMono" },
];

const motionModes: Array<{ id: MotionMode; label: string }> = [
  { id: "smooth", label: "Smooth" },
  { id: "snappy", label: "Snappy" },
  { id: "reduced", label: "Static" },
];
</script>

<template>
  <div class="studio-shell">
    <!-- Left Column: Authentic 3D Hairline DualSense + Direct Zone Jumps + Signal Accent -->
    <div class="studio-left">
      <HairlineConsole :telemetry="telemetry" @select-zone="(z) => emit('inspect-zone', z)" />

      <div class="zone-strip">
        <button type="button" class="zone-chip" @click="emit('inspect-zone', 'l-stick')">L-Stick</button>
        <button type="button" class="zone-chip" @click="emit('inspect-zone', 'r-aim')">R-Aim</button>
        <button type="button" class="zone-chip" @click="emit('inspect-zone', 'dsp')">DSP Curve</button>
        <button type="button" class="zone-chip" @click="emit('inspect-zone', 'triggers')">L2 / R2</button>
        <button type="button" class="zone-chip" @click="emit('inspect-zone', 'bumpers')">L1 / R1</button>
      </div>

      <div class="studio-block">
        <div class="field-row">
          <span class="field-label">Signal accent</span>
          <span class="mono muted-val">{{ prefs.customAccent ?? activeConcept.tokens.coral }}</span>
        </div>
        <div class="swatch-row">
          <button
            v-for="sw in ACCENT_SWATCHES"
            :key="sw.label"
            type="button"
            class="swatch-btn"
            :title="sw.label"
            :aria-label="sw.label"
            :class="{ active: (sw.hex === '' && !prefs.customAccent) || prefs.customAccent === sw.hex }"
            :style="{
              background: sw.hex || activeConcept.tokens.coral,
              borderStyle: sw.hex === '' ? 'dashed' : 'solid',
            }"
            @click="patchPref('customAccent', sw.hex || null, `Accent: ${sw.label}`)"
          />
          <label class="picker-pill">
            <span>Custom</span>
            <input
              type="color"
              aria-label="Custom accent color"
              :value="prefs.customAccent ?? activeConcept.tokens.coral"
              @input="patchPref('customAccent', ($event.target as HTMLInputElement).value, 'Custom accent applied')"
            />
          </label>
        </div>
      </div>
    </div>

    <!-- Right Column: Balanced Design Concepts + Workspace Architecture Switches -->
    <div class="studio-right">
      <div class="studio-right-head">
        <div>
          <h2 class="studio-title">{{ t("studio.concepts") }}</h2>
          <p class="studio-sub">
            Switch structural theme, typography voice, and canvas contrast without affecting DSP filters.
          </p>
        </div>
        <div class="studio-head-actions">
          <label class="checkbox-row" style="font-size: 11.5px; white-space: nowrap">
            <input type="checkbox" v-model="lockLayout" />
            <span>{{ t("studio.keepLayout") }}</span>
          </label>
          <button
            type="button"
            class="btn"
            :class="{ 'just-applied': flashKey === 'reset-studio' }"
            @click="resetStudio"
          >
            {{ flashKey === "reset-studio" ? t("studio.resetDone") : t("studio.reset") }}
          </button>
        </div>
      </div>

      <div class="concept-list" role="listbox" aria-label="Design concepts">
        <button
          v-for="concept in THEME_CONCEPTS"
          :key="concept.id"
          type="button"
          class="concept-row"
          :class="{
            active: prefs.themeId === concept.id,
            'just-applied': flashKey === `concept:${concept.id}`,
          }"
          @click="selectConcept(concept)"
        >
          <span class="swatch-trio" aria-hidden="true">
            <span :style="{ background: concept.tokens.chassis }"></span>
            <span :style="{ background: concept.tokens.panel }"></span>
            <span :style="{ background: concept.tokens.coral }"></span>
          </span>

          <span class="concept-copy">
            <span class="concept-name-row">
              <strong>{{ concept.name }}</strong>
              <span class="concept-arch">{{ concept.archKey ? t(concept.archKey) : concept.architectureNote }}</span>
            </span>
            <span class="concept-desc">{{ concept.taglineKey ? t(concept.taglineKey) : concept.tagline }}</span>
          </span>

          <span class="concept-state mono">
            {{
              flashKey === `concept:${concept.id}`
                ? "✓"
                : prefs.themeId === concept.id
                  ? t("settings.langActive")
                  : ""
            }}
          </span>
        </button>
      </div>

      <div class="studio-arch-grid">
        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("studio.shellLayout") }}</span>
            <span class="mono muted-val">{{ prefs.layout }}</span>
          </div>
          <div class="seg-group seg-4" role="radiogroup" aria-label="Workspace layout">
            <button
              v-for="mode in layoutModes"
              :key="mode.id"
              type="button"
              class="seg-btn"
              :class="{ active: prefs.layout === mode.id }"
              @click="patchPref('layout', mode.id, `Layout: ${mode.label}`)"
            >
              {{ mode.label }}
            </button>
          </div>
        </div>

        <div class="studio-triple-controls">
          <div class="field">
            <span class="field-label">{{ t("studio.surface") }}</span>
            <div class="seg-group seg-3">
              <button
                v-for="s in surfaceModes"
                :key="s.id"
                type="button"
                class="seg-btn"
                :class="{ active: prefs.surface === s.id }"
                @click="patchPref('surface', s.id, `Surface: ${s.label}`)"
              >
                {{ s.label }}
              </button>
            </div>
          </div>

          <div class="field">
            <span class="field-label">{{ t("studio.radius") }}</span>
            <div class="seg-group seg-3">
              <button
                v-for="r in radiusModes"
                :key="r.id"
                type="button"
                class="seg-btn"
                :class="{ active: prefs.radius === r.id }"
                @click="patchPref('radius', r.id, `Radius: ${r.label}`)"
              >
                {{ r.label }}
              </button>
            </div>
          </div>

          <div class="field">
            <span class="field-label">{{ t("studio.motion") }}</span>
            <div class="seg-group seg-3">
              <button
                v-for="m in motionModes"
                :key="m.id"
                type="button"
                class="seg-btn"
                :class="{ active: prefs.motion === m.id }"
                @click="patchPref('motion', m.id, `Motion: ${m.label}`)"
              >
                {{ m.label }}
              </button>
            </div>
          </div>
        </div>

        <div class="field">
          <div class="field-row">
            <span class="field-label">{{ t("studio.typography") }}</span>
            <span class="mono muted-val">{{ prefs.typographyVoice ?? "auto" }}</span>
          </div>
          <div class="seg-group seg-3" role="radiogroup" :aria-label="t('studio.typography')">
            <button
              v-for="tv in typoVoices"
              :key="tv.id"
              type="button"
              class="seg-btn"
              :class="{ active: (prefs.typographyVoice ?? 'auto') === tv.id }"
              @click="patchPref('typographyVoice', tv.id, `Typography: ${t(tv.labelKey)}`)"
            >
              {{ t(tv.labelKey) }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.studio-shell {
  display: grid;
  grid-template-columns: minmax(340px, 0.96fr) minmax(380px, 1.04fr);
  gap: 22px;
  align-items: start;
}

.studio-left {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
}

.zone-strip {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 6px;
}

.zone-chip {
  padding: 5px 6px;
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  color: var(--muted);
  font-size: 11px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  text-align: center;
  transition:
    color var(--dur-fast) var(--ease-ui),
    border-color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui),
    transform var(--dur-fast) var(--ease-ui);
}

.zone-chip:hover {
  color: var(--text);
  border-color: var(--line-hi);
  background: var(--panel-2);
}

.zone-chip:active {
  transform: scale(0.97);
}

.studio-block {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 12px;
  border-top: 1px solid var(--line);
}

.muted-val {
  font-size: 11px;
  color: var(--muted);
}

.seg-4 {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.seg-3 {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

.studio-right {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.studio-right-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--line);
}

.studio-title {
  margin: 0;
  font-size: 15.5px;
  font-weight: 500;
  color: var(--text);
}

.studio-sub {
  margin: 3px 0 0;
  font-size: 12px;
  color: var(--muted);
  line-height: 1.45;
}

.studio-head-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-shrink: 0;
}

.concept-list {
  display: flex;
  flex-direction: column;
  border-top: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}

.concept-row {
  display: grid;
  grid-template-columns: 42px minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  padding: 10px 8px;
  background: transparent;
  border: none;
  border-bottom: 1px solid var(--line);
  text-align: left;
  cursor: pointer;
  color: var(--text);
  transition:
    background-color var(--dur-fast) var(--ease-ui),
    transform var(--dur-fast) var(--ease-ui);
}

.concept-row:last-child {
  border-bottom: none;
}

.concept-row:hover {
  background: var(--panel);
}

.concept-row.active {
  background: var(--panel-2);
}

.swatch-trio {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  height: 26px;
  border-radius: var(--radius-ctrl);
  overflow: hidden;
  border: 1px solid var(--line-hi);
}

.concept-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.concept-name-row {
  display: flex;
  align-items: baseline;
  gap: 8px;
  flex-wrap: wrap;
}

.concept-name-row strong {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--text);
}

.concept-arch {
  font-size: 11px;
  color: var(--muted);
}

.concept-desc {
  font-size: 11.5px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.concept-state {
  font-size: 11px;
  color: var(--muted);
  padding: 4px 10px;
  border-radius: var(--radius-ctrl);
  border: 1px solid transparent;
}

.concept-row.active .concept-state {
  color: var(--text);
  border-color: var(--line-hi);
  background: var(--well);
  font-weight: 500;
}

.studio-arch-grid {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 4px;
}

.studio-triple-controls {
  display: grid;
  grid-template-columns: minmax(0, 1.14fr) minmax(0, 0.8fr) minmax(0, 1.06fr);
  gap: 8px;
}

.studio-triple-controls .seg-btn {
  padding: 5px 4px;
  font-size: 11px;
}

.swatch-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.swatch-btn {
  width: 20px;
  height: 20px;
  border-radius: 50%;
  border: 2px solid var(--line-hi);
  cursor: pointer;
  padding: 0;
  transition: transform var(--dur-fast) var(--ease-ui), border-color var(--dur-fast) var(--ease-ui);
}

.swatch-btn:hover {
  transform: scale(1.1);
}

.swatch-btn.active {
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

@media (max-width: 1080px) {
  .studio-shell,
  .studio-triple-controls {
    grid-template-columns: 1fr;
  }
}
</style>
