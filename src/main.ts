import "@fontsource-variable/geist";
import "@fontsource-variable/jetbrains-mono";
import "@fontsource-variable/noto-sans-jp";
import "@fontsource/archivo-black";
import "@fontsource/barlow-condensed/600.css";
import "@fontsource/barlow-condensed/700.css";
import "@fontsource/barlow-condensed/800.css";
import "@fontsource/dela-gothic-one";
import "@fontsource/chakra-petch/600.css";
import "@fontsource/chakra-petch/700.css";
import "@fontsource/ibm-plex-sans/500.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/shippori-mincho/800.css";
import "@fontsource/space-grotesk/500.css";
import "@fontsource/space-grotesk/700.css";
import { createApp } from "vue";
import "./styles.css";
import "./styles/persona5.css";
import "./styles/persona3.css";
import "./styles/nier.css";
import "./styles/evangelion.css";
import "./styles/zzz.css";
import { applyDesignPrefsToRoot, loadDesignPrefs } from "./themes";
import { initLocale } from "./i18n";
import { installGlobalRangeTrackSync, syncAllRangeInputs } from "./utils/rangeTrackSync";
import App from "./App.vue";

initLocale();
applyDesignPrefsToRoot(loadDesignPrefs());
installGlobalRangeTrackSync();

const app = createApp(App);
app.mixin({
  mounted() {
    const el = this.$el as Node | null;
    const container = el?.nodeType === 1 ? (el as Element) : el?.parentElement;
    syncAllRangeInputs(container);
  },
  updated() {
    const el = this.$el as Node | null;
    const container = el?.nodeType === 1 ? (el as Element) : el?.parentElement;
    syncAllRangeInputs(container);
  },
});

app.mount("#app");
