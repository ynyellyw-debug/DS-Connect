import { createApp } from "vue";
import "./styles.css";
import { applyDesignPrefsToRoot, loadDesignPrefs } from "./themes";
import App from "./App.vue";

applyDesignPrefsToRoot(loadDesignPrefs());
createApp(App).mount("#app");
