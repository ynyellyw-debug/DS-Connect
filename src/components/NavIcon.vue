<script setup lang="ts">
defineProps<{
  name:
    | "home"
    | "right-stick"
    | "left-stick"
    | "triggers"
    | "bumpers"
    | "gyro"
    | "usb"
    | "modules"
    | "lightbar"
    | "studio"
    | "settings"
    | "globe"
    | "check";
}>();
</script>

<template>
  <svg
    class="nav-icon"
    viewBox="0 0 16 16"
    width="15"
    height="15"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <template v-if="name === 'home'">
      <path d="M2.5 7.2L8 2.5l5.5 4.7V13a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1V7.2Z" />
      <path d="M6.2 14V9.5h3.6V14" />
    </template>
    <template v-else-if="name === 'right-stick'">
      <circle cx="8" cy="8" r="5.5" />
      <circle cx="8" cy="8" r="1.5" />
      <path d="M8 1.5v1.5M8 13v1.5M1.5 8H3M13 8h1.5" />
    </template>
    <template v-else-if="name === 'left-stick'">
      <path d="M8 2v12M2 8h12M6 4l2-2 2 2M6 12l2 2 2-2M4 6l-2 2 2 2M12 6l2 2-2 2" />
    </template>
    <template v-else-if="name === 'triggers'">
      <path d="M4.5 13V6.5a3.5 3.5 0 0 1 7 0V13" />
      <path d="M3 13h10M6.5 9.5h3" />
    </template>
    <template v-else-if="name === 'bumpers'">
      <rect x="2.5" y="5" width="11" height="6" rx="2" />
      <path d="M5.5 8h5" />
    </template>
    <template v-else-if="name === 'gyro'">
      <circle cx="8" cy="8" r="5.5" />
      <ellipse cx="8" cy="8" rx="5.5" ry="2.2" />
      <circle cx="8" cy="8" r="1.1" />
    </template>
    <template v-else-if="name === 'usb'">
      <path d="M8 13V3M6 5l2-2 2 2M8 10l-3-2V6.5M8 8.5l3-1.5V5.5" />
      <circle cx="5" cy="5.5" r="1" />
      <circle cx="11" cy="4.5" r="1" />
    </template>
    <template v-else-if="name === 'lightbar'">
      <path d="M4.5 9.5a3.5 3.5 0 1 1 7 0c0 1.4-.9 2.2-1.4 3H5.9c-.5-.8-1.4-1.6-1.4-3Z" />
      <path d="M6.2 14h3.6M8 1.5v1.3M2.8 4.2l1 .9M13.2 4.2l-1 .9" />
    </template>
    <template v-else-if="name === 'modules'">
      <rect x="4" y="4" width="8" height="8" rx="1.5" />
      <circle cx="8" cy="8" r="1.4" />
      <path d="M6 2v2M10 2v2M6 12v2M10 12v2M2 6h2M2 10h2M12 6h2M12 10h2" />
    </template>
    <template v-else-if="name === 'studio'">
      <rect x="2.5" y="2.5" width="4.5" height="11" rx="1.2" />
      <rect x="9" y="2.5" width="4.5" height="4.5" rx="1.2" />
      <rect x="9" y="9" width="4.5" height="4.5" rx="1.2" />
    </template>
    <template v-else-if="name === 'settings'">
      <circle cx="8" cy="8" r="2.2" />
      <path d="M8 1.8v1.6M8 12.6v1.6M1.8 8h1.6M12.6 8h1.6M3.6 3.6l1.1 1.1M11.3 11.3l1.1 1.1M12.4 3.6l-1.1 1.1M4.7 11.3l-1.1 1.1" />
    </template>
    <template v-else-if="name === 'globe'">
      <circle cx="8" cy="8" r="5.5" />
      <ellipse cx="8" cy="8" rx="2.4" ry="5.5" />
      <path d="M2.8 6.2h10.4M2.8 9.8h10.4" />
    </template>
    <template v-else>
      <path d="M3.5 8.5l3 3 6-6.5" />
    </template>
  </svg>
</template>

<style scoped>
.nav-icon {
  flex-shrink: 0;
  display: block;
}
</style>
