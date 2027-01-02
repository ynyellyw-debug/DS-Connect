<script setup lang="ts">
import { computed, onUnmounted, ref, useId, watch } from "vue";
import { t } from "../i18n";
import type { ProfileState } from "../types";
import {
  decodeProfileShareCode,
  encodeProfileShareCode,
  type DecodedSharePayload,
  type DecodedShareSummary,
  type ShareCodeErrorCode,
} from "../utils/profileShareCode";

const uid = useId();

const props = defineProps<{
  profile: ProfileState | null;
  gameTag?: string;
  compact?: boolean;
  disabled?: boolean;
  appliedFlashKey?: string;
}>();

const emit = defineEmits<{
  "import-profile": [
    payload: DecodedSharePayload,
    opts: { profileName: string; replaceActive: boolean },
  ];
  notify: [msg: string, flashKey?: string];
}>();

const copiedCode = ref(false);
const fallbackCode = ref("");
const importOpen = ref(false);
const pasteInput = ref("");
const targetName = ref("");
const replaceActive = ref(false);
const decodedPayload = ref<DecodedSharePayload | null>(null);
const decodedSummary = ref<DecodedShareSummary | null>(null);
const decodeError = ref<ShareCodeErrorCode | null>(null);
let decodeSeq = 0;
let copiedTimer: number | null = null;

watch(
  () => props.profile?.name,
  () => {
    fallbackCode.value = "";
    copiedCode.value = false;
  }
);

onUnmounted(() => {
  if (copiedTimer !== null) {
    window.clearTimeout(copiedTimer);
    copiedTimer = null;
  }
});

const errorMessage = computed(() => {
  switch (decodeError.value) {
    case "checksum_mismatch":
      return t("share.errChecksum");
    case "payload_too_large":
      return t("share.errTooLarge");
    case "unsupported_version":
      return t("share.errVersion");
    case "corrupt_payload":
      return t("share.errCorrupt");
    case "invalid_format":
      return t("share.errFormat");
    default:
      return "";
  }
});

async function writeClipboardWithFallback(text: string): Promise<boolean> {
  if (typeof navigator !== "undefined" && navigator.clipboard?.writeText) {
    try {
      const ok = await Promise.race<boolean>([
        navigator.clipboard.writeText(text).then(() => true).catch(() => false),
        new Promise<boolean>((resolve) => window.setTimeout(() => resolve(false), 350)),
      ]);
      if (ok) return true;
    } catch {
      // fall through to execCommand
    }
  }
  if (typeof document !== "undefined") {
    try {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.setAttribute("readonly", "");
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      const copied = document.execCommand("copy");
      document.body.removeChild(ta);
      if (copied) return true;
    } catch {
      // fallback box shown cleanly
    }
  }
  return false;
}

async function onCopyShareCode() {
  if (!props.profile || props.disabled) return;
  let code = "";
  try {
    code = await encodeProfileShareCode(props.profile, props.gameTag);
  } catch {
    emit("notify", t("share.errCorrupt"), "share-copy-err");
    return;
  }
  fallbackCode.value = "";
  const copied = await writeClipboardWithFallback(code);
  if (copied) {
    copiedCode.value = true;
    emit(
      "notify",
      t("share.copiedToast", { name: props.profile.name, chars: String(code.length) }),
      "share-copy"
    );
    if (copiedTimer !== null) window.clearTimeout(copiedTimer);
    copiedTimer = window.setTimeout(() => {
      copiedCode.value = false;
      copiedTimer = null;
    }, 1500);
  } else {
    fallbackCode.value = code;
  }
}

function toggleImportDrawer() {
  if (props.disabled) return;
  importOpen.value = !importOpen.value;
  if (!importOpen.value) {
    clearImportState();
  }
}

function clearImportState() {
  decodeSeq++;
  pasteInput.value = "";
  targetName.value = "";
  replaceActive.value = false;
  decodedPayload.value = null;
  decodedSummary.value = null;
  decodeError.value = null;
}

async function onPasteInput() {
  const token = ++decodeSeq;
  const raw = pasteInput.value;
  if (!raw.trim()) {
    decodedPayload.value = null;
    decodedSummary.value = null;
    decodeError.value = null;
    return;
  }
  const res = await decodeProfileShareCode(raw);
  if (token !== decodeSeq) return;
  if (!res.ok) {
    decodedPayload.value = null;
    decodedSummary.value = null;
    decodeError.value = res.errorCode === "empty" ? null : res.errorCode;
    return;
  }
  decodeError.value = null;
  decodedPayload.value = res.payload;
  decodedSummary.value = res.summary;
  targetName.value = res.payload.name;
}

function onConfirmImport() {
  if (!decodedPayload.value || props.disabled) return;
  const finalName = targetName.value.trim() || decodedPayload.value.name;
  emit("import-profile", decodedPayload.value, {
    profileName: finalName,
    replaceActive: replaceActive.value,
  });
  importOpen.value = false;
  clearImportState();
}

function selectAllInput(evt: FocusEvent) {
  (evt.target as HTMLInputElement | null)?.select();
}
</script>

<template>
  <div class="share-bar" :class="{ compact }">
    <div class="share-actions">
      <button
        type="button"
        class="btn btn-sm"
        :class="{ 'just-applied': copiedCode || appliedFlashKey === 'share-copy' }"
        :disabled="disabled || !profile"
        @click="onCopyShareCode"
      >
        {{ copiedCode ? `✓ ${t("share.copiedCode")}` : t("share.copyCode") }}
      </button>
      <button
        type="button"
        class="btn btn-sm"
        :class="{ 'btn-selected': importOpen }"
        :disabled="disabled"
        @click="toggleImportDrawer"
      >
        {{ importOpen ? t("share.closeImport") : t("share.importBtn") }}
      </button>
    </div>

    <div v-if="fallbackCode" class="share-fallback-box">
      <span class="field-label">{{ t("share.copyFallback") }}</span>
      <input
        type="text"
        readonly
        class="share-code-readonly mono"
        :value="fallbackCode"
        @focus="selectAllInput"
      />
    </div>

    <div v-if="importOpen" class="share-drawer">
      <label class="share-label" :for="`share-paste-${uid}`">{{ t("share.pasteLabel") }}</label>
      <textarea
        :id="`share-paste-${uid}`"
        v-model="pasteInput"
        rows="2"
        class="share-textarea mono"
        spellcheck="false"
        :placeholder="t('share.pastePlaceholder')"
        @input="onPasteInput"
      />

      <p v-if="errorMessage" class="share-error" role="alert">{{ errorMessage }}</p>

      <template v-if="decodedPayload && decodedSummary">
        <div class="share-preview-grid">
          <span class="pill">{{ t("share.previewCurve") }}: <strong class="mono">{{ decodedSummary.curveType }}</strong></span>
          <span class="pill">{{ t("share.previewDz") }}: <strong class="mono">{{ decodedSummary.deadzoneInnerPct }}%</strong></span>
          <span class="pill">{{ t("share.previewRc") }}: <strong class="mono">{{ decodedSummary.rcSummary }}</strong></span>
          <span class="pill">
            {{ t("share.previewAr") }}:
            <strong class="mono">{{ decodedSummary.pointAdjPct !== null ? `${decodedSummary.pointAdjPct}%` : t("share.previewOff") }}</strong>
          </span>
          <span v-if="decodedSummary.bitZonesEnabled" class="pill ok">{{ t("modal.bitZones") }}: {{ t("share.previewOn") }}</span>
          <span v-if="decodedSummary.gyroEnabled" class="pill ok">{{ t("nav.gyro") }}: {{ t("share.previewOn") }}</span>
          <span v-if="decodedPayload.gameTag" class="pill info">{{ decodedPayload.gameTag }}</span>
        </div>

        <div class="share-name-row">
          <label class="share-label" :for="`share-name-${uid}`">{{ t("share.targetNameLabel") }}</label>
          <input
            :id="`share-name-${uid}`"
            v-model="targetName"
            type="text"
            maxlength="64"
            class="share-name-input"
          />
        </div>

        <label class="checkbox-row share-replace-row">
          <input type="checkbox" v-model="replaceActive" />
          <span>{{ t("share.replaceActiveCheck") }}</span>
        </label>

        <p class="share-safe-hint">{{ t("share.calPreservedHint") }}</p>

        <div class="share-footer">
          <button type="button" class="btn btn-sm" @click="toggleImportDrawer">
            {{ t("share.closeImport") }}
          </button>
          <button type="button" class="btn btn-primary btn-sm" :disabled="disabled" @click="onConfirmImport">
            {{ replaceActive ? t("share.applyReplace") : t("share.applyNew") }}
          </button>
        </div>
      </template>
    </div>
  </div>
</template>

<style scoped>
.share-bar {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.share-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.share-fallback-box {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px;
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-ctrl);
}

.share-code-readonly,
.share-textarea,
.share-name-input {
  width: 100%;
  background: var(--well);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
  padding: 6px 8px;
  color: var(--text);
  font-size: 11.5px;
}

.share-drawer {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 10px;
  background: var(--panel);
  border: 1px solid var(--line-hi);
  border-radius: var(--radius-ctrl);
}

.share-bar.compact .share-drawer {
  padding: 8px;
  gap: 6px;
}

.share-label {
  font-size: 11px;
  font-weight: 500;
  color: var(--muted);
}

.share-textarea {
  resize: vertical;
  min-height: 44px;
  max-height: 96px;
  word-break: break-all;
}

.share-error {
  margin: 0;
  font-size: 11.5px;
  color: var(--coral);
  font-weight: 500;
}

.share-preview-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.share-name-row {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.share-replace-row {
  font-size: 11.5px;
  color: var(--text-2);
}

.share-safe-hint {
  margin: 0;
  font-size: 11px;
  color: var(--muted);
  line-height: 1.35;
}

.share-footer {
  display: flex;
  justify-content: flex-end;
  gap: 6px;
  padding-top: 2px;
}
</style>
