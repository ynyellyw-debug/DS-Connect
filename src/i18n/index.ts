import { ref } from "vue";
import { en, type MessageKey } from "./locales/en.ts";
import { id } from "./locales/id.ts";
import { ja } from "./locales/ja.ts";

export type LocaleCode = "en" | "id" | "ja";

export const LOCALE_STORAGE_KEY = "ds_connect_locale_v1";

export const LOCALE_OPTIONS: Array<{
  code: LocaleCode;
  nativeLabel: string;
  shortLabel: string;
  sample: string;
}> = [
  { code: "en", nativeLabel: "English", shortLabel: "EN", sample: "Controller DSP Workbench" },
  { code: "id", nativeLabel: "Bahasa Indonesia", shortLabel: "ID", sample: "Meja Kerja Kontroler DSP" },
  { code: "ja", nativeLabel: "日本語", shortLabel: "JA", sample: "コントローラー DSP 設定" },
];

const DICTS: Record<LocaleCode, Record<MessageKey, string>> = {
  en,
  id,
  ja,
};

export const locale = ref<LocaleCode>("en");

function isValidLocale(raw: string | null | undefined): raw is LocaleCode {
  return raw === "en" || raw === "id" || raw === "ja";
}

function syncDocumentLocale(code: LocaleCode): void {
  if (typeof document !== "undefined" && document.documentElement) {
    document.documentElement.lang = code;
    document.documentElement.dataset.lang = code;
  }
}

export function initLocale(): LocaleCode {
  let picked: LocaleCode = "en";
  try {
    const raw = typeof window !== "undefined" ? window.localStorage.getItem(LOCALE_STORAGE_KEY) : null;
    if (isValidLocale(raw)) {
      picked = raw;
    }
  } catch {
    picked = "en";
  }
  locale.value = picked;
  syncDocumentLocale(picked);
  return picked;
}

export function setLocale(code: LocaleCode): void {
  locale.value = code;
  syncDocumentLocale(code);
  try {
    if (typeof window !== "undefined") {
      window.localStorage.setItem(LOCALE_STORAGE_KEY, code);
    }
  } catch {
    // Ignore storage quota errors cleanly.
  }
}

export function t(key: MessageKey, params?: Record<string, string | number>): string {
  const dict = DICTS[locale.value] ?? en;
  let template = dict[key] ?? en[key] ?? key;
  if (params) {
    for (const [k, v] of Object.entries(params)) {
      template = template.replaceAll(`{${k}}`, String(v));
    }
  }
  return template;
}

const PRESET_DESC_ALIASES: Record<string, string> = {
  ksilver_js13pro_plus: "ksilver_js13_pro_plus",
  aknes_hallpi_v7: "aknes_hall_pi_v7",
};

export function tPresetDesc(kindOrId: string, fallback: string): string {
  const canonical = PRESET_DESC_ALIASES[kindOrId] ?? kindOrId;
  const maybeKey = `presetDesc.${canonical}` as MessageKey;
  if (maybeKey in DICTS[locale.value]) {
    return DICTS[locale.value][maybeKey];
  }
  if (maybeKey in en) {
    return en[maybeKey];
  }
  return fallback;
}

export type { MessageKey };
