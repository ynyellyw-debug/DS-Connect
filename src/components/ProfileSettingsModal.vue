<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, useId, watch } from "vue";
import { t } from "../i18n";
import type { CurveMode, ProfileState } from "../types";
import { buildAreaFillPath, buildSmoothSplinePath, type Point2D } from "../utils/diagramGeometry";
import { resolveGameArtwork } from "../utils/gameArtwork";
import {
  applyDraftPatchToProfile,
  applyProfileSelectionToDraft,
  createModalDraft,
  isModalDraftDirty,
  parseGameTagsInput,
  SLOT_IDS,
  togglePointAdjInDraft,
  updateYRecoilInDraft,
  type GameSlotEntry,
  type ProfileSlotModalDraft,
  type SlotId,
} from "../utils/profileSlotMeta";
import type { DecodedSharePayload } from "../utils/profileShareCode";
import { syncAllRangeInputs } from "../utils/rangeTrackSync";
import ProfileShareBar from "./ProfileShareBar.vue";
import ValStepper from "./ValStepper.vue";

const uid = useId();

const props = defineProps<{
  open: boolean;
  slot: GameSlotEntry | null;
  slots: readonly GameSlotEntry[];
  profiles: readonly ProfileState[];
  activeSlotId: SlotId | null;
  saving?: boolean;
  importResult?: { seq: number; ok: boolean };
}>();

const emit = defineEmits<{
  close: [];
  "switch-modal-slot": [slotId: SlotId];
  "save-apply": [draft: ProfileSlotModalDraft, nextSlotId?: SlotId];
  "clone-profile": [sourceProfileName: string];
  "open-full-curve": [draft: ProfileSlotModalDraft | null];
  "import-profile": [
    payload: DecodedSharePayload,
    opts: { profileName: string; replaceActive: boolean; sourceProfileName?: string },
    slotId?: SlotId,
  ];
  notify: [msg: string, flashKey?: string];
}>();

const dialogRef = ref<HTMLElement | null>(null);
const initialSnapshot = ref<ProfileSlotModalDraft | null>(null);
const draft = ref<ProfileSlotModalDraft | null>(null);
const pendingSlotTarget = ref<SlotId | null>(null);
const pendingImportModalRefresh = ref(false);
let previousFocusedEl: HTMLElement | null = null;

function resolveProfileByName(name: string): ProfileState | null {
  return props.profiles.find((p) => p.name === name) ?? props.profiles[0] ?? null;
}

function hydrateDraftFromProps() {
  if (!props.open || !props.slot) {
    initialSnapshot.value = null;
    draft.value = null;
    pendingSlotTarget.value = null;
    return;
  }
  const bound = resolveProfileByName(props.slot.profileName);
  if (!bound) return;
  const fresh = createModalDraft(props.slot, bound);
  initialSnapshot.value = { ...fresh };
  draft.value = { ...fresh };
  pendingSlotTarget.value = null;
  void nextTick(() => {
    dialogRef.value?.focus();
    syncAllRangeInputs(dialogRef.value);
  });
}

watch(
  () => [props.open, props.slot?.slotId] as const,
  ([isOpen], oldPair) => {
    const wasOpen = oldPair?.[0] ?? false;
    hydrateDraftFromProps();
    if (isOpen && !wasOpen) {
      previousFocusedEl = document.activeElement as HTMLElement | null;
      void nextTick(() => {
        const focusables = getModalFocusableElements();
        (focusables[0] ?? dialogRef.value)?.focus();
      });
    } else if (!isOpen && wasOpen) {
      const target = previousFocusedEl;
      previousFocusedEl = null;
      if (target && target.isConnected) {
        void nextTick(() => target.focus());
      }
    }
  },
  { immediate: true }
);

watch(
  () => draft.value,
  () => {
    void nextTick(() => {
      syncAllRangeInputs(dialogRef.value);
    });
  },
  { deep: true }
);

const isDirty = computed(() => {
  if (!initialSnapshot.value || !draft.value) return false;
  return isModalDraftDirty(initialSnapshot.value, draft.value);
});

const selectedProfileObj = computed(() => {
  if (!draft.value) return null;
  return resolveProfileByName(draft.value.profileName);
});

const shareableProfile = computed<ProfileState | null>(() => {
  if (!selectedProfileObj.value) return null;
  const clone = JSON.parse(JSON.stringify(selectedProfileObj.value)) as ProfileState;
  if (draft.value) {
    applyDraftPatchToProfile(clone, draft.value);
  }
  return clone;
});

const activeGameTitle = computed(() => {
  if (!draft.value) return "";
  const list = parseGameTagsInput(draft.value.gamesText, draft.value.profileName);
  return list[Math.min(Math.max(draft.value.activeGameIndex, 0), list.length - 1)] ?? list[0];
});

const activeGameArtwork = computed(() => resolveGameArtwork(activeGameTitle.value));

const isCurrentSlotOnNow = computed(
  () => !!draft.value && props.activeSlotId === draft.value.slotId
);

const leftDzPct = computed(() =>
  Math.round((selectedProfileObj.value?.left_stick.deadzone.inner ?? 0) * 100)
);
const rightDzPct = computed(() =>
  Math.round((draft.value?.deadzoneInner ?? 0) * 100)
);

const rcReadout = computed(() => {
  if (!draft.value || !selectedProfileObj.value) return t("home.bitZonesOff");
  if (!draft.value.rcEnabled) return t("home.bitZonesOff");
  const rc = selectedProfileObj.value.right_stick.rc_filter;
  return rc.mode === "advanced"
    ? `${Math.round(rc.idle_value)} → ${Math.round(rc.max_speed_value)}`
    : `${Math.round(rc.filter_value)}`;
});

const snapReadout = computed(() => {
  if (!draft.value || !selectedProfileObj.value) return t("nav.offTag");
  if (!draft.value.snapEnabled) return t("nav.offTag");
  const sb = selectedProfileObj.value.right_stick.snapback_filter;
  return sb.mode === "advanced" ? `${sb.sensitivity} / ${sb.time_ticks * 3}ms` : `${sb.strength}`;
});

const gyroModeReadout = computed(() => {
  if (!draft.value || !draft.value.gyroEnabled) return t("nav.offTag");
  const mode = draft.value.gyroOutputMode === "off" ? "stick_fusion" : draft.value.gyroOutputMode;
  if (mode === "mouse_direct") return t("nav.mouseTag");
  if (mode === "hybrid_ads_stick") return t("nav.hybridTag");
  return t("nav.fusionTag");
});

// Live preview spark curve inside Left Visual Card driven directly from buffered draft
const PREVIEW_W = 260;
const PREVIEW_H = 88;
const previewSamples = computed<Point2D[]>(() => {
  if (!draft.value || !selectedProfileObj.value) return [];
  const dz = Math.max(0, Math.min(0.25, draft.value.deadzoneInner));
  const curve: CurveMode = selectedProfileObj.value.right_stick.curve_mode;
  const cType = draft.value.curveType;
  const curv = curve.type === "linear" ? 0.52 : Math.max(0.1, curve.curvature);
  const pts: Point2D[] = [];
  for (let i = 0; i <= 24; i++) {
    const x = i / 24;
    if (x <= dz) {
      pts.push({ x, y: 0 });
      continue;
    }
    const u = Math.max(0, Math.min(1, (x - dz) / Math.max(0.05, 1 - dz)));
    let y = u;
    if (cType === "concave") {
      y = Math.pow(u, 1 + curv * 1.45);
    } else if (cType === "convex") {
      y = 1 - Math.pow(1 - u, 1 + curv * 1.45);
    } else if (cType === "custom") {
      const cps = selectedProfileObj.value.right_stick.control_points;
      if (cps.length > 0) {
        const full = [{ x: 0, y: 0 }, ...cps, { x: 1, y: 1 }];
        let idx = 0;
        while (idx < full.length - 2 && full[idx + 1].x < u) idx++;
        const a = full[idx];
        const b = full[idx + 1];
        const span = Math.max(1e-6, b.x - a.x);
        y = Math.max(0, Math.min(1, a.y + ((u - a.x) / span) * (b.y - a.y)));
      } else {
        y = u;
      }
    }
    pts.push({ x, y: dz + (1 - dz) * y });
  }
  return pts;
});

const previewSplinePath = computed(() => {
  const linearOnly =
    draft.value?.curveType === "custom" &&
    selectedProfileObj.value?.right_stick.curve_mode.type === "custom" &&
    selectedProfileObj.value.right_stick.curve_mode.curvature < 0.05;
  return buildSmoothSplinePath(
    previewSamples.value,
    (nx) => 16 + nx * (PREVIEW_W - 32),
    (ny) => 12 + (1 - ny) * (PREVIEW_H - 24),
    { linearSegmentsOnly: linearOnly }
  );
});

const previewAreaPath = computed(() =>
  buildAreaFillPath(previewSamples.value, 16, PREVIEW_W - 32, 12, PREVIEW_H - 24)
);

function onSelectBoundProfile(name: string) {
  if (!draft.value) return;
  const found = props.profiles.find((p) => p.name === name);
  if (!found) return;
  draft.value = applyProfileSelectionToDraft(draft.value, found);
}

function onSlideDeadzone(pctVal: number) {
  if (!draft.value || !Number.isFinite(pctVal)) return;
  draft.value.deadzoneInner = Math.max(0, Math.min(0.25, pctVal / 100));
}

function onSlideYRecoil(pctVal: number) {
  if (!draft.value || !Number.isFinite(pctVal)) return;
  draft.value = updateYRecoilInDraft(draft.value, pctVal / 100);
}

function onTogglePointAdj(checked: boolean) {
  if (!draft.value) return;
  draft.value = togglePointAdjInDraft(draft.value, checked);
}

function onRequestClose() {
  if (props.saving) return;
  pendingSlotTarget.value = null;
  pendingImportModalRefresh.value = false;
  emit("close");
}

function onCycleSlot(delta: -1 | 1) {
  if (!draft.value || props.saving) return;
  const curIdx = SLOT_IDS.indexOf(draft.value.slotId);
  const nextSlot = SLOT_IDS[(curIdx + delta + SLOT_IDS.length) % SLOT_IDS.length];
  if (isDirty.value) {
    pendingSlotTarget.value = nextSlot;
    return;
  }
  emit("switch-modal-slot", nextSlot);
}

function confirmPendingSlot(saveFirst: boolean) {
  const target = pendingSlotTarget.value;
  if (!target || !draft.value || props.saving) return;
  pendingSlotTarget.value = null;
  if (saveFirst) {
    emit("save-apply", { ...draft.value }, target);
    return;
  }
  emit("switch-modal-slot", target);
}

function onSaveApply() {
  if (!draft.value || props.saving) return;
  emit("save-apply", { ...draft.value });
}

function onOpenFullCurve() {
  if (props.saving) return;
  if (!draft.value) {
    emit("open-full-curve", null);
    return;
  }
  emit("open-full-curve", isDirty.value ? { ...draft.value } : null);
}

function onCloneSourceProfile() {
  if (!draft.value || props.saving) return;
  emit("clone-profile", draft.value.profileName);
}

// Reset or rehydrate draft deterministically when modal import attempt settles
watch(
  () => props.importResult?.seq,
  () => {
    if (!pendingImportModalRefresh.value) return;
    pendingImportModalRefresh.value = false;
    if (props.importResult?.ok && props.open && props.slot) {
      hydrateDraftFromProps();
    }
  }
);

watch(
  () => props.profiles.length,
  (len, prev) => {
    if (pendingImportModalRefresh.value) return;
    if (props.open && len > prev && draft.value) {
      const newest = props.profiles[len - 1];
      if (newest) {
        draft.value = {
          ...draft.value,
          profileName: newest.name,
        };
      }
    }
  }
);

function getModalFocusableElements(): HTMLElement[] {
  if (!dialogRef.value) return [];
  const selectors = [
    "button:not(:disabled)",
    "[href]",
    "input:not(:disabled)",
    "select:not(:disabled)",
    "textarea:not(:disabled)",
    '[tabindex]:not([tabindex="-1"])',
  ].join(", ");
  return Array.from(dialogRef.value.querySelectorAll<HTMLElement>(selectors)).filter(
    (el) => el.offsetParent !== null || el === document.activeElement
  );
}

function onKeyDown(ev: KeyboardEvent) {
  if (!props.open) return;
  if (ev.key === "Escape") {
    ev.preventDefault();
    onRequestClose();
    return;
  }
  if (ev.key === "Tab") {
    const focusables = getModalFocusableElements();
    if (focusables.length === 0) {
      ev.preventDefault();
      dialogRef.value?.focus();
      return;
    }
    const first = focusables[0];
    const last = focusables[focusables.length - 1];
    const active = document.activeElement as HTMLElement | null;
    if (ev.shiftKey) {
      if (!active || active === first || !dialogRef.value?.contains(active)) {
        ev.preventDefault();
        last.focus();
      }
    } else if (!active || active === last || !dialogRef.value?.contains(active)) {
      ev.preventDefault();
      first.focus();
    }
  }
}

onMounted(() => window.addEventListener("keydown", onKeyDown));
onUnmounted(() => window.removeEventListener("keydown", onKeyDown));
</script>

<template>
  <Teleport to="body">
    <Transition name="modal-fade">
      <div
        v-if="open && draft"
        class="pawon-backdrop"
        @mousedown.self="onRequestClose"
      >
        <section
          ref="dialogRef"
          class="pawon-modal"
          role="dialog"
          aria-modal="true"
          :aria-label="activeGameTitle"
          tabindex="-1"
        >
          <!-- LEFT COLUMN: Omah Pawon Hero Cover + Mini Curve + 3-Stat Footer -->
          <aside class="pawon-left">
            <div class="pawon-hero-card">
              <div class="pawon-art-banner">
                <img
                  class="pawon-art-img"
                  :src="activeGameArtwork.src"
                  :alt="activeGameTitle"
                />
                <div class="pawon-art-scrim" aria-hidden="true"></div>
                <div class="pawon-hero-overlay">
                  <span class="pill pawon-float-pill" :class="isCurrentSlotOnNow ? 'ok' : ''">
                    <span class="status-dot" :class="isCurrentSlotOnNow ? 'ok' : ''"></span>
                    {{ isCurrentSlotOnNow ? t("slots.onNow") : draft.slotId }}
                  </span>
                  <span class="monogram-chip mono">{{ activeGameArtwork.monogram }}</span>
                </div>
              </div>

              <div class="pawon-hero-caption">
                <span class="pawon-game-display">{{ activeGameTitle }}</span>
                <span class="pawon-profile-sub">{{ draft.profileName }}</span>
              </div>

              <svg :viewBox="`0 0 ${PREVIEW_W} ${PREVIEW_H}`" class="pawon-spark-svg" aria-hidden="true">
                <defs>
                  <linearGradient :id="`pk-${uid}`" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="var(--ice)" stop-opacity="0.22" />
                    <stop offset="100%" stop-color="var(--ice)" stop-opacity="0.01" />
                  </linearGradient>
                </defs>
                <line
                  v-for="frac in [0.25, 0.5, 0.75]"
                  :key="'pgx' + frac"
                  :x1="16 + (PREVIEW_W - 32) * frac"
                  y1="10"
                  :x2="16 + (PREVIEW_W - 32) * frac"
                  :y2="PREVIEW_H - 10"
                  stroke="var(--scope-grid)"
                  stroke-opacity="0.35"
                  stroke-dasharray="2 3"
                  stroke-width="0.7"
                />
                <line
                  v-for="frac in [0.25, 0.5, 0.75]"
                  :key="'pgy' + frac"
                  x1="16"
                  :y1="10 + (PREVIEW_H - 20) * frac"
                  :x2="PREVIEW_W - 16"
                  :y2="10 + (PREVIEW_H - 20) * frac"
                  stroke="var(--scope-grid)"
                  stroke-opacity="0.35"
                  stroke-dasharray="2 3"
                  stroke-width="0.7"
                />
                <line x1="16" :y1="PREVIEW_H - 10" :x2="PREVIEW_W - 16" y2="10" stroke="var(--scope-dash)" stroke-dasharray="3 3" stroke-width="1" />
                <path v-if="previewAreaPath" :d="previewAreaPath" :fill="`url(#pk-${uid})`" />
                <path v-if="previewSplinePath" :d="previewSplinePath" fill="none" stroke="var(--scope-ink)" stroke-width="2" stroke-linecap="round" />
              </svg>
            </div>

            <div class="pawon-stats-trio">
              <div class="pawon-stat-cell">
                <strong>{{ rightDzPct }}% / {{ leftDzPct }}%</strong>
                <span>{{ t("modal.deadzoneShort") }}</span>
              </div>
              <div class="pawon-stat-cell">
                <strong>{{ rcReadout }}</strong>
                <span>{{ t("stick.rcFilter") }}</span>
              </div>
              <div class="pawon-stat-cell">
                <strong>{{ draft.outputMode === "virtual_ds4" ? t("profile.virtualDs4") : t("profile.passThru") }}</strong>
                <span>{{ t("home.outputLabel") }}</span>
              </div>
            </div>
          </aside>

          <!-- RIGHT COLUMN: Profile Selector, Mode Pills, Sliders, Checklist, Game Tags & Actions -->
          <div class="pawon-right">
            <header class="pawon-header">
              <div>
                <div class="pawon-eyebrow">{{ t("modal.titlePrefix", { slot: draft.slotId }) }}</div>
                <h2 class="pawon-title">{{ activeGameTitle }}</h2>
                <p class="pawon-sub">{{ draft.profileName }}</p>
              </div>
              <button
                type="button"
                class="pawon-close-btn"
                :aria-label="t('modal.closeAria')"
                @click="onRequestClose"
              >
                ×
              </button>
            </header>

            <div class="pawon-scroll-body">
              <!-- Assigned Backend Profile (<select> across all N profiles) -->
              <div class="pawon-section">
                <label class="pawon-sec-label" :for="`prof-${uid}`">
                  {{ t("modal.boundProfile", { count: String(profiles.length) }) }}
                </label>
                <select
                  :id="`prof-${uid}`"
                  class="pawon-select"
                  :value="draft.profileName"
                  @change="onSelectBoundProfile(($event.target as HTMLSelectElement).value)"
                >
                  <option v-for="(p, idx) in profiles" :key="`${idx}-${p.name}`" :value="p.name">
                    {{ p.name }}
                  </option>
                </select>
                <ProfileShareBar
                  :profile="shareableProfile"
                  :game-tag="activeGameTitle"
                  compact
                  :disabled="saving"
                  @import-profile="(payload, opts) => { pendingImportModalRefresh = true; emit('import-profile', payload, { ...opts, sourceProfileName: draft?.profileName }, draft?.slotId); }"
                  @notify="(msg, fk) => emit('notify', msg, fk)"
                />
              </div>

              <!-- Pills Row: Output Route + Curve Mode -->
              <div class="pawon-pills-split">
                <div class="pawon-section">
                  <span class="pawon-sec-label">{{ t("modal.outputRoute") }}</span>
                  <div class="seg-group">
                    <button
                      type="button"
                      class="seg-btn"
                      :class="{ active: draft.outputMode === 'virtual_ds4' }"
                      @click="draft.outputMode = 'virtual_ds4'"
                    >
                      {{ t("profile.virtualDs4") }}
                    </button>
                    <button
                      type="button"
                      class="seg-btn"
                      :class="{ active: draft.outputMode === 'native_pass_through' }"
                      @click="draft.outputMode = 'native_pass_through'"
                    >
                      {{ t("profile.passThru") }}
                    </button>
                  </div>
                </div>

                <div class="pawon-section">
                  <span class="pawon-sec-label">{{ t("modal.curveShape") }}</span>
                  <div class="seg-group seg-4">
                    <button
                      type="button"
                      class="seg-btn"
                      :class="{ active: draft.curveType === 'linear' }"
                      @click="draft.curveType = 'linear'"
                    >
                      {{ t("stick.curveLinear") }}
                    </button>
                    <button
                      type="button"
                      class="seg-btn"
                      :class="{ active: draft.curveType === 'concave' }"
                      @click="draft.curveType = 'concave'"
                    >
                      {{ t("stick.curveConcave") }}
                    </button>
                    <button
                      type="button"
                      class="seg-btn"
                      :class="{ active: draft.curveType === 'convex' }"
                      @click="draft.curveType = 'convex'"
                    >
                      {{ t("stick.curveConvex") }}
                    </button>
                    <button
                      type="button"
                      class="seg-btn"
                      :class="{ active: draft.curveType === 'custom' }"
                      @click="draft.curveType = 'custom'"
                    >
                      {{ t("stick.curveCustom") }}
                    </button>
                  </div>
                </div>
              </div>

              <!-- Quick-Tune Sliders (Deadzone Inner & Y-Recoil) -->
              <div class="pawon-sliders-grid">
                <div class="field">
                  <div class="field-row">
                    <span class="field-label">{{ t("modal.deadzoneInner") }}</span>
                    <ValStepper
                      :model-value="rightDzPct"
                      :min="0"
                      :max="25"
                      :step="1"
                      :display="`${rightDzPct}%`"
                      @update:model-value="onSlideDeadzone"
                    />
                  </div>
                  <input
                    type="range"
                    min="0"
                    max="25"
                    step="1"
                    :value="rightDzPct"
                    @input="onSlideDeadzone(Number(($event.target as HTMLInputElement).value))"
                  />
                </div>

                <div class="field">
                  <div class="field-row">
                    <span class="field-label">{{ t("modal.yRecoil") }}</span>
                    <ValStepper
                      :model-value="Math.round(draft.yOffset * 1000)"
                      :min="-200"
                      :max="200"
                      :step="2"
                      :display="`${draft.yOffset > 0 ? '+' : ''}${(draft.yOffset * 100).toFixed(1)}%`"
                      @update:model-value="(v) => { if (draft) draft = updateYRecoilInDraft(draft, v / 1000); }"
                    />
                  </div>
                  <input
                    type="range"
                    min="-20"
                    max="20"
                    step="0.2"
                    :value="(draft.yOffset * 100).toFixed(1)"
                    @input="onSlideYRecoil(Number(($event.target as HTMLInputElement).value))"
                  />
                </div>
              </div>

              <!-- 5 Bordered Interactive Hardware Checklist Rows (Omah Pawon Pelengkap) -->
              <div class="pawon-section">
                <span class="pawon-sec-label">{{ t("modal.featuresTitle") }}</span>
                <div class="pawon-checklist">
                  <label class="pawon-check-row" :class="{ checked: draft.rcEnabled }">
                    <span class="pawon-check-left">
                      <input type="checkbox" v-model="draft.rcEnabled" />
                      <span>{{ t("modal.rcFilter") }}</span>
                    </span>
                    <span class="pawon-check-meta mono">{{ rcReadout }}</span>
                  </label>

                  <label class="pawon-check-row" :class="{ checked: draft.snapEnabled }">
                    <span class="pawon-check-left">
                      <input type="checkbox" v-model="draft.snapEnabled" />
                      <span>{{ t("modal.snapbackGuard") }}</span>
                    </span>
                    <span class="pawon-check-meta mono">{{ snapReadout }}</span>
                  </label>

                  <label class="pawon-check-row" :class="{ checked: draft.pointAdjEnabled }">
                    <span class="pawon-check-left">
                      <input
                        type="checkbox"
                        :checked="draft.pointAdjEnabled"
                        @change="onTogglePointAdj(($event.target as HTMLInputElement).checked)"
                      />
                      <span>{{ t("modal.pointAdj") }}</span>
                    </span>
                    <span class="pawon-check-meta mono">
                      {{ draft.pointAdjEnabled ? `${draft.yOffset > 0 ? '+' : ''}${(draft.yOffset * 100).toFixed(1)}% Y` : t("nav.offTag") }}
                    </span>
                  </label>

                  <label class="pawon-check-row" :class="{ checked: draft.bitZonesEnabled }">
                    <span class="pawon-check-left">
                      <input type="checkbox" v-model="draft.bitZonesEnabled" />
                      <span>{{ t("modal.bitZones") }}</span>
                    </span>
                    <span class="pawon-check-meta mono">{{ draft.bitZonesEnabled ? t("home.bitZonesOn") : t("home.bitZonesOff") }}</span>
                  </label>

                  <label class="pawon-check-row" :class="{ checked: draft.gyroEnabled }">
                    <span class="pawon-check-left">
                      <input type="checkbox" v-model="draft.gyroEnabled" />
                      <span>{{ t("modal.gyroAa") }}</span>
                    </span>
                    <span class="pawon-check-meta mono">{{ gyroModeReadout }}</span>
                  </label>
                </div>
              </div>

              <!-- Game Slot Tags (Omah Pawon Catatan) -->
              <div class="pawon-section">
                <label class="pawon-sec-label" :for="`tags-${uid}`">{{ t("modal.gameTagsLabel") }}</label>
                <input
                  :id="`tags-${uid}`"
                  v-model="draft.gamesText"
                  type="text"
                  maxlength="110"
                  class="pawon-input"
                  :placeholder="t('modal.gameTagsHint')"
                />
              </div>
            </div>

            <!-- Inline Unsaved Warning Banner when Cycling Slot While Dirty -->
            <div v-if="pendingSlotTarget && isDirty" class="pawon-dirty-bar">
              <span>{{ t("modal.unsavedMsg", { slot: draft.slotId }) }}</span>
              <div class="pawon-dirty-actions">
                <button type="button" class="btn btn-sm btn-primary" :disabled="saving" @click="confirmPendingSlot(true)">
                  {{ t("modal.saveAndSwitch") }}
                </button>
                <button type="button" class="btn btn-sm" :disabled="saving" @click="confirmPendingSlot(false)">
                  {{ t("modal.discardAndSwitch") }}
                </button>
              </div>
            </div>

            <!-- Sticky Action Footer (Omah Pawon CAD cadence) -->
            <footer class="pawon-footer">
              <div class="pawon-slot-stepper">
                <button type="button" class="step-btn" :disabled="saving" :aria-label="t('modal.prevSlotAria')" @click="onCycleSlot(-1)">‹</button>
                <span class="mono pawon-slot-pill">{{ draft.slotId }}</span>
                <button type="button" class="step-btn" :disabled="saving" :aria-label="t('modal.nextSlotAria')" @click="onCycleSlot(1)">›</button>
              </div>

              <div class="pawon-footer-btns">
                <button type="button" class="btn btn-sm" :disabled="saving" @click="onCloneSourceProfile">
                  {{ t("modal.cloneSlot") }}
                </button>
                <button type="button" class="btn btn-sm" :disabled="saving" @click="onOpenFullCurve">
                  {{ isDirty ? t("modal.saveOpenCurve") : t("modal.openCurve") }}
                </button>
                <button type="button" class="btn btn-accent" :disabled="saving" @click="onSaveApply">
                  {{ t("modal.saveApply") }}
                </button>
              </div>
            </footer>
          </div>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.pawon-backdrop {
  position: fixed;
  inset: 0;
  z-index: 80;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 18px;
  background: rgba(8, 9, 12, 0.72);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}

.pawon-modal {
  display: grid;
  grid-template-columns: minmax(236px, 0.41fr) minmax(340px, 0.59fr);
  grid-template-rows: minmax(0, 1fr);
  width: min(820px, 100%);
  max-height: min(664px, calc(100vh - 20px));
  background: var(--panel);
  border: 1px solid var(--line-hi);
  border-radius: 16px;
  box-shadow: 0 24px 56px rgba(0, 0, 0, 0.48);
  overflow: hidden;
  outline: none;
}

.pawon-left {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  min-height: 0;
  gap: 10px;
  padding: 14px 16px;
  background: var(--well);
  border-right: 1px solid var(--line);
}

.pawon-hero-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  min-height: 0;
  gap: 10px;
  flex: 1;
  padding: 12px;
  border-radius: 12px;
  background: var(--panel);
  border: 1px solid var(--line-hi);
}

.pawon-art-banner {
  position: relative;
  width: 100%;
  aspect-ratio: 460 / 215;
  border-radius: 9px;
  overflow: hidden;
  border: 1px solid var(--line);
  background: var(--scope-bg);
  flex-shrink: 0;
}

.pawon-art-img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.pawon-art-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    to bottom,
    rgba(9, 12, 16, 0.55) 0%,
    rgba(9, 12, 16, 0) 45%,
    rgba(9, 12, 16, 0.72) 100%
  );
  pointer-events: none;
}

.pawon-hero-overlay {
  position: absolute;
  top: 8px;
  left: 8px;
  right: 8px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.pawon-float-pill {
  backdrop-filter: blur(6px);
  background: rgba(11, 14, 19, 0.78);
}

.monogram-chip {
  padding: 3px 8px;
  border-radius: var(--radius-ctrl);
  background: rgba(11, 14, 19, 0.78);
  backdrop-filter: blur(6px);
  border: 1px solid var(--line-hi);
  color: var(--text);
  font-size: 10.5px;
  font-weight: 600;
}

.pawon-spark-svg {
  width: 100%;
  height: auto;
  border-radius: 8px;
  background: var(--scope-dish);
  border: 1px solid var(--line);
}

.pawon-hero-caption {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  text-align: center;
}

.pawon-game-display {
  font-size: 15px;
  font-weight: 600;
  color: var(--text);
}

.pawon-profile-sub {
  font-size: 11.5px;
  color: var(--muted);
}

.pawon-stats-trio {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  padding-top: 6px;
}

.pawon-stat-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  text-align: center;
  font-variant-numeric: tabular-nums;
}

.pawon-stat-cell strong {
  font-size: 12px;
  font-weight: 600;
  color: var(--text);
  white-space: nowrap;
}

.pawon-stat-cell span {
  font-size: 10.5px;
  color: var(--muted);
}

.pawon-right {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 16px 20px 14px;
  gap: 9px;
}

.pawon-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.pawon-eyebrow {
  font-size: 11px;
  font-weight: 600;
  color: var(--coral);
}

.pawon-title {
  margin: 2px 0 0;
  font-size: 20px;
  font-weight: 600;
  line-height: 1.2;
  color: var(--text);
}

.pawon-sub {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--muted);
}

.pawon-close-btn {
  display: grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border-radius: 99px;
  border: 1px solid var(--line);
  background: var(--well);
  color: var(--text-2);
  font-size: 16px;
  line-height: 1;
  cursor: pointer;
  flex-shrink: 0;
}

.pawon-close-btn:hover {
  border-color: var(--line-hi);
  color: var(--text);
}

.pawon-scroll-body {
  display: flex;
  flex-direction: column;
  gap: 9px;
  overflow-y: auto;
  padding-right: 4px;
  min-height: 0;
  flex: 1;
}

.pawon-section {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.pawon-sec-label {
  font-size: 11px;
  font-weight: 500;
  color: var(--muted);
}

.pawon-select,
.pawon-input {
  width: 100%;
  background: var(--well);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 6px 10px;
  color: var(--text);
  font-size: 12.5px;
}

.pawon-pills-split {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 10px;
}

.seg-4 {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}

.seg-4 .seg-btn {
  padding: 0 6px;
  font-size: 11px;
  white-space: nowrap;
}

.pawon-sliders-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.pawon-sliders-grid .field {
  min-width: 0;
}

.pawon-sliders-grid .field-row {
  gap: 6px;
}

.pawon-sliders-grid .field-label {
  min-width: 0;
  font-size: 11px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.pawon-checklist {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.pawon-check-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 6px 10px;
  border-radius: var(--radius-ctrl);
  background: var(--well);
  border: 1px solid var(--line);
  font-size: 12px;
  color: var(--text-2);
  cursor: pointer;
  transition:
    border-color var(--dur-fast) var(--ease-ui),
    background-color var(--dur-fast) var(--ease-ui);
}

.pawon-check-row:hover {
  border-color: var(--line-hi);
}

.pawon-check-row.checked {
  background: var(--panel-2);
  border-color: var(--line-hi);
  color: var(--text);
}

.pawon-check-left {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.pawon-check-left input[type="checkbox"] {
  accent-color: var(--coral);
}

.pawon-check-meta {
  font-size: 11px;
  color: var(--muted);
}

.pawon-dirty-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 7px 10px;
  border-radius: var(--radius-ctrl);
  background: var(--warn-soft);
  border: 1px solid var(--warn-border);
  font-size: 11.5px;
  color: var(--text);
}

.pawon-dirty-actions {
  display: flex;
  gap: 6px;
}

.pawon-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-top: 8px;
  border-top: 1px solid var(--line);
  flex-wrap: wrap;
  flex-shrink: 0;
}

.pawon-slot-stepper {
  display: inline-flex;
  align-items: center;
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
  overflow: hidden;
}

.pawon-slot-pill {
  min-width: 32px;
  text-align: center;
  font-size: 11.5px;
  font-weight: 600;
  color: var(--text);
}

.pawon-footer-btns {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity var(--dur-panel) var(--ease-ui);
}

.modal-fade-enter-active .pawon-modal,
.modal-fade-leave-active .pawon-modal {
  transition:
    transform var(--dur-panel) var(--ease-ui),
    opacity var(--dur-panel) var(--ease-ui);
}

.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}

.modal-fade-enter-from .pawon-modal,
.modal-fade-leave-to .pawon-modal {
  transform: scale(0.96) translateY(6px);
  opacity: 0;
}

@media (max-width: 780px) {
  .pawon-modal {
    grid-template-columns: 1fr;
    max-height: calc(100vh - 20px);
  }
  .pawon-left {
    display: none;
  }
  .pawon-pills-split,
  .pawon-sliders-grid {
    grid-template-columns: 1fr;
  }
}
</style>
