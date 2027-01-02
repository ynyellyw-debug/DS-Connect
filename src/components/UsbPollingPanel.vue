<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "../utils/tauriBridge";
import type {
  TelemetryFrame,
  UsbPollingApplyResult,
  UsbPollingDevice,
  UsbPollingStatus,
} from "../types";

defineProps<{
  telemetry: TelemetryFrame | null;
}>();

const emit = defineEmits<{
  (e: "status-updated", status: UsbPollingStatus): void;
  (e: "applied", message: string): void;
}>();

const status = ref<UsbPollingStatus | null>(null);
const selectedInstance = ref<string>("");
const targetHz = ref<number>(1000);
const filterOn = ref<boolean>(true);
const restartDevice = ref<boolean>(true);
const applying = ref<boolean>(false);
const probing = ref<boolean>(false);
const usbAppliedBtn = ref<"" | "apply" | "revert">("");
let usbFlashTimer: number | null = null;

function flashUsb(kind: "apply" | "revert") {
  usbAppliedBtn.value = kind;
  if (usbFlashTimer !== null) window.clearTimeout(usbFlashTimer);
  usbFlashTimer = window.setTimeout(() => {
    usbAppliedBtn.value = "";
  }, 1500);
}
const feedback = ref<UsbPollingApplyResult | null>(null);
const probeError = ref<string | null>(null);

const selectedDevice = computed<UsbPollingDevice | null>(() => {
  const devs = status.value?.devices ?? [];
  return (
    devs.find((d) => d.instance_id === selectedInstance.value) ??
    devs.find((d) => d.attached) ??
    devs[0] ??
    null
  );
});

const rateOptions = computed(() => {
  const dev = selectedDevice.value;
  const highSpeed = (dev?.usb_speed ?? 2) >= 2;
  const rates = status.value?.supported_rates_hz ?? [0, 250, 500, 1000, 2000, 4000, 8000];
  return rates.map((hz) => {
    if (hz === 0) {
      return {
        hz: 0,
        label: "Default",
        sub: highSpeed ? "Native DS5 (250 Hz)" : "Device Descriptor",
      };
    }
    const bi = highSpeed
      ? Math.max(1, 1 + Math.round(Math.log2(8000 / hz)))
      : Math.max(1, Math.round(1000 / hz));
    const periodMs = (1000 / hz).toFixed(hz >= 2000 ? 3 : 2).replace(/\.?0+$/, "");
    return {
      hz,
      label: `${hz} Hz`,
      sub: `bInt ${bi} · ${periodMs} ms`,
    };
  });
});

function syncDraftFromDevice(dev: UsbPollingDevice | null) {
  if (!dev) return;
  filterOn.value = dev.filter_on;
  targetHz.value = dev.configured_hz ?? dev.live_hz ?? 1000;
}

async function refreshStatus(syncDraft = true) {
  probing.value = true;
  probeError.value = null;
  try {
    const res = await invoke<UsbPollingStatus>("get_usb_polling_status");
    status.value = res;
    emit("status-updated", res);
    if (!selectedInstance.value || !res.devices.some((d) => d.instance_id === selectedInstance.value)) {
      selectedInstance.value = res.active_instance_id ?? res.devices[0]?.instance_id ?? "";
    }
    if (syncDraft) {
      syncDraftFromDevice(selectedDevice.value);
    }
  } catch (e) {
    probeError.value = String(e);
  } finally {
    probing.value = false;
  }
}

watch(selectedInstance, () => {
  syncDraftFromDevice(selectedDevice.value);
});

async function applyToHardware(mode: "apply" | "revert" = "apply") {
  const inst = selectedDevice.value?.instance_id;
  if (!inst || applying.value) return;
  applying.value = true;
  feedback.value = null;
  probeError.value = null;
  try {
    const res = await invoke<UsbPollingApplyResult>("set_usb_polling_rate", {
      instanceId: inst,
      targetHz: targetHz.value,
      filterOn: filterOn.value,
      restartDevice: restartDevice.value,
    });
    feedback.value = res;
    status.value = res.status;
    emit("status-updated", res.status);
    if (res.ok) {
      flashUsb(mode);
      emit(
        "applied",
        filterOn.value && targetHz.value > 0
          ? `USB Polling applied: ${targetHz.value} Hz (HIDUSBF)`
          : "USB Polling reverted to stock native"
      );
    }
    syncDraftFromDevice(
      res.status.devices.find((d) => d.instance_id === inst) ?? res.status.devices[0] ?? null
    );
  } catch (e) {
    probeError.value = String(e);
  } finally {
    applying.value = false;
  }
}

function quickDisableFilter() {
  filterOn.value = false;
  targetHz.value = 0;
  void applyToHardware("revert");
}

onMounted(() => {
  void refreshStatus(true);
});
</script>

<template>
  <div class="usb-workspace">
    <!-- Live Hardware Probe Strip -->
    <div class="telemetry-strip">
      <div class="tel-cell">
        <span class="tel-k">USB Endpoint Live</span>
        <span class="tel-v" :style="{ color: selectedDevice?.live_hz ? 'var(--ice)' : 'var(--muted)' }">
          {{
            selectedDevice?.live_hz
              ? `${selectedDevice.live_hz} Hz (bInterval ${selectedDevice.live_ep_binterval})`
              : telemetry?.transport === "bluetooth"
                ? "Bluetooth Mode"
                : "Not Attached"
          }}
        </span>
      </div>
      <div class="tel-cell">
        <span class="tel-k">Host Bus Poll (Measured)</span>
        <span class="tel-v">{{ telemetry?.polling_hz ?? 0 }} Hz</span>
      </div>
      <div class="tel-cell">
        <span class="tel-k">DS5 MCU Fresh Samples</span>
        <span class="tel-v"><span class="status-dot ok" style="margin-right: 6px"></span>{{ telemetry?.mcu_hz ?? 0 }} Hz</span>
      </div>
      <div class="tel-cell">
        <span class="tel-k">HIDUSBF Kernel Driver</span>
        <span class="tel-v">
          <span
            class="status-dot"
            style="margin-right: 6px"
            :class="status?.driver_file_exists && status?.service_installed ? 'ok' : 'warn'"
          ></span>
          {{
            !status
              ? "Probing..."
              : status.driver_file_exists && status.service_installed
                ? status.service_running
                  ? "Running"
                  : "Ready (On Demand)"
                : "Not Installed"
          }}
        </span>
      </div>
    </div>

    <!-- Main Configuration Grid -->
    <div class="usb-grid">
      <section class="ctrl-card">
        <div class="card-title">
          <span>Target USB Composite Port</span>
          <button class="btn" :disabled="probing" @click="refreshStatus(true)">
            {{ probing ? "Scanning..." : "Refresh Probe" }}
          </button>
        </div>

        <div v-if="!status?.driver_file_exists || !status?.service_installed" class="pill warn">
          <code>C:\Windows\System32\drivers\hidusbf.sys</code> or service <code>HIDUSBF</code> was not found. Install <code>HIDUSBF_AS.INF</code> / <code>Setup.exe</code> once first.
        </div>

        <div v-if="telemetry?.transport === 'bluetooth'" class="pill warn">
          Controller is currently connected over Bluetooth. HIDUSBF hardware polling overrides only apply over wired USB.
        </div>

        <div class="field" v-if="status && status.devices.length > 0">
          <span class="field-label">DualSense USB Instance (<code>Enum\USB\VID_054C</code>)</span>
          <select v-model="selectedInstance">
            <option v-for="dev in status.devices" :key="dev.instance_id" :value="dev.instance_id">
              {{ dev.attached ? "[Online]" : "[Saved Port]" }}
              {{ dev.location_info ?? dev.instance_id }} ·
              {{ dev.filter_on ? `HIDUSBF ${dev.configured_hz ?? "Native"}Hz` : "Native" }}
            </option>
          </select>
        </div>

        <div v-else-if="status" class="pill warn">
          No saved or attached DualSense USB device entry (<code>VID_054C&amp;PID_0CE6 / 0DF2</code>) found in Windows Registry yet. Plug the DualSense in via USB cable once, then click Refresh Probe.
        </div>

        <div v-if="selectedDevice" class="usb-meta-box mono">
          <div><span class="usb-k">Instance:</span> {{ selectedDevice.instance_id }}</div>
          <div><span class="usb-k">Link Speed:</span> {{ selectedDevice.speed_label }}</div>
          <div>
            <span class="usb-k">LowerFilters:</span>
            {{ selectedDevice.lower_filters.length ? selectedDevice.lower_filters.join(", ") : "(none — stock Windows usbccgp)" }}
          </div>
          <div>
            <span class="usb-k">Registry bInterval:</span>
            {{
              selectedDevice.registry_binterval !== null
                ? `${selectedDevice.registry_binterval} (${selectedDevice.configured_hz ?? "?"} Hz)`
                : "Default (unset)"
            }}
          </div>
        </div>

        <div v-if="selectedDevice?.child_hid_filtered" class="pill warn">
          Legacy child interface filter (<code>MI_03</code> LowerFilters) also detected in Registry. Composite parent filtering already covers the device cleanly.
        </div>

        <label class="checkbox-row" style="font-size: 12px">
          <input type="checkbox" v-model="filterOn" />
          <span><strong>Filter On Device</strong> — Attach <code>hidusbf</code> kernel filter to USB parent</span>
        </label>

        <label class="checkbox-row" style="font-size: 12px">
          <input type="checkbox" v-model="restartDevice" />
          <span>Auto-restart DualSense USB node immediately (<code>pnputil</code>)</span>
        </label>
      </section>

      <section class="ctrl-card">
        <div class="card-title">
          <span>Hardware USB Polling Rate (<code>bInterval</code>)</span>
          <span class="pill info">{{ status?.process_elevated ? "Admin Mode" : "UAC Prompt on Apply" }}</span>
        </div>

        <div class="usb-rate-grid">
          <button
            v-for="opt in rateOptions"
            :key="opt.hz"
            class="curve-card usb-rate-card"
            :class="{
              active: targetHz === opt.hz,
              live:
                selectedDevice?.filter_on &&
                selectedDevice?.live_hz === opt.hz &&
                opt.hz !== 0,
            }"
            @click="
              targetHz = opt.hz;
              if (opt.hz > 0) filterOn = true;
            "
          >
            <span class="usb-rate-main">{{ opt.label }}</span>
            <span class="usb-rate-sub mono">{{ opt.sub }}</span>
          </button>
        </div>

        <div class="usb-actions">
          <button
            class="btn btn-primary"
            :class="{ 'just-applied': usbAppliedBtn === 'apply' }"
            :disabled="!selectedDevice || applying || !status?.driver_file_exists"
            @click="applyToHardware('apply')"
          >
            {{
              applying
                ? "Applying to USB Registry..."
                : usbAppliedBtn === "apply"
                  ? "✓ Applied to USB Hardware"
                  : "Apply to USB Hardware"
            }}
          </button>
          <button
            class="btn"
            :class="{ 'just-applied': usbAppliedBtn === 'revert' }"
            :disabled="!selectedDevice || applying"
            @click="quickDisableFilter"
          >
            {{ usbAppliedBtn === "revert" ? "✓ Reverted Native" : "Revert Stock Native" }}
          </button>
        </div>

        <div
          v-if="feedback"
          class="pill"
          :class="feedback.ok && !feedback.replug_recommended ? 'ok' : 'warn'"
          style="padding: 8px 10px; line-height: 1.45"
        >
          {{ feedback.message }}
        </div>
        <div v-if="probeError" class="pill warn" style="padding: 8px 10px">
          {{ probeError }}
        </div>

        <div class="usb-note">
          <strong>Hardware Behavior:</strong> DualSense negotiates USB 2.0 High-Speed (125 µs microframes).
          Setting <code>1000–4000 Hz</code> (<code>bInterval 4–2</code>) lowers host USB scheduling latency &amp; jitter,
          while Sony's internal DualSense MCU still refreshes analog ADC samples at ~1000 Hz — DS Connect's
          MCU deduplicator automatically prevents oversampled duplicate packets from distorting RC or Snapback filters.
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.usb-workspace {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-height: 0;
  min-width: 0;
  width: 100%;
}

.usb-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
  gap: 14px;
  min-height: 0;
  min-width: 0;
  flex: 1;
}

.usb-grid > * {
  min-width: 0;
}

.usb-meta-box {
  background: var(--well);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  padding: 10px 12px;
  font-size: 11px;
  line-height: 1.6;
  color: var(--text);
  word-break: break-all;
}

.usb-k {
  color: var(--muted);
  display: inline-block;
  min-width: 125px;
}

.usb-rate-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
  gap: 8px;
}

.usb-rate-card {
  padding: 10px 8px;
  gap: 4px;
  position: relative;
}

.usb-rate-card.live {
  border-color: rgba(74, 222, 128, 0.5);
}

.usb-rate-main {
  font-size: 13px;
  font-weight: 700;
}

.usb-rate-sub {
  font-size: 10px;
  opacity: 0.8;
}

.usb-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.usb-note {
  font-size: 11.5px;
  line-height: 1.5;
  color: var(--muted);
  border-top: 1px solid var(--line);
  padding-top: 10px;
}

@media (max-width: 1120px) {
  .usb-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
