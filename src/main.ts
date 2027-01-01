import "@fontsource-variable/geist";
import "@fontsource-variable/jetbrains-mono";
import "@fontsource-variable/noto-sans-jp";
import { createApp } from "vue";
import "./styles.css";
import { applyDesignPrefsToRoot, loadDesignPrefs } from "./themes";
import { initLocale } from "./i18n";
import App from "./App.vue";

initLocale();
applyDesignPrefsToRoot(loadDesignPrefs());
createApp(App).mount("#app");
