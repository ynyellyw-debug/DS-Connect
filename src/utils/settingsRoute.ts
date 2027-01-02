export type TopbarNavId =
  | "home"
  | "sticks"
  | "triggers"
  | "bumpers"
  | "gyro"
  | "lightbar"
  | "settings";

export type PrimaryNavId =
  | "right_stick"
  | "left_stick"
  | "triggers"
  | "bumpers"
  | "gyro"
  | "lightbar"
  | "settings";

export type AppTabId =
  | "home"
  | "sticks"
  | "triggers"
  | "bumpers"
  | "gyro"
  | "lightbar"
  | "settings";
export type SettingsTabId = "general" | "appearance" | "hardware";
export type HardwareSubTabId = "sticks" | "triggers" | "switches" | "usb";
export type DeepLinkKind = HardwareSubTabId | "appearance" | "general";

export const DEFAULT_BOOT_TAB: AppTabId = "home";

export interface TopbarNavItem {
  id: TopbarNavId;
  tab: AppTabId;
  labelKey: string;
  icon: "home" | "right-stick" | "triggers" | "bumpers" | "gyro" | "lightbar" | "settings";
}

export const PRIMARY_TOPBAR_ITEMS: TopbarNavItem[] = [
  { id: "home", tab: "home", labelKey: "nav.home", icon: "home" },
  { id: "sticks", tab: "sticks", labelKey: "nav.sticks", icon: "right-stick" },
  { id: "triggers", tab: "triggers", labelKey: "nav.triggers", icon: "triggers" },
  { id: "bumpers", tab: "bumpers", labelKey: "nav.bumpers", icon: "bumpers" },
  { id: "gyro", tab: "gyro", labelKey: "nav.gyro", icon: "gyro" },
  { id: "lightbar", tab: "lightbar", labelKey: "nav.lightbar", icon: "lightbar" },
  { id: "settings", tab: "settings", labelKey: "nav.settings", icon: "settings" },
];

export interface PrimaryRailItem {
  id: PrimaryNavId;
  tab: AppTabId;
  labelKey:
    | "nav.rightStick"
    | "nav.leftStick"
    | "nav.triggers"
    | "nav.bumpers"
    | "nav.gyro"
    | "nav.lightbar"
    | "nav.settings";
  icon: "right-stick" | "left-stick" | "triggers" | "bumpers" | "gyro" | "lightbar" | "settings";
  stickSide?: "right" | "left";
}

/** Transitional export kept until Task 4 removes legacy sidebar code in App.vue. */
export const PRIMARY_RAIL_ITEMS: PrimaryRailItem[] = [
  { id: "right_stick", tab: "sticks", labelKey: "nav.rightStick", icon: "right-stick", stickSide: "right" },
  { id: "left_stick", tab: "sticks", labelKey: "nav.leftStick", icon: "left-stick", stickSide: "left" },
  { id: "triggers", tab: "triggers", labelKey: "nav.triggers", icon: "triggers" },
  { id: "bumpers", tab: "bumpers", labelKey: "nav.bumpers", icon: "bumpers" },
  { id: "gyro", tab: "gyro", labelKey: "nav.gyro", icon: "gyro" },
  { id: "lightbar", tab: "lightbar", labelKey: "nav.lightbar", icon: "lightbar" },
  { id: "settings", tab: "settings", labelKey: "nav.settings", icon: "settings" },
];

export const SETTINGS_TABS: SettingsTabId[] = ["general", "appearance", "hardware"];
export const SETTINGS_HARDWARE_SUBTABS: HardwareSubTabId[] = ["sticks", "triggers", "switches", "usb"];

export interface DeepLinkResolution {
  activeTab: "settings";
  settingsTab: SettingsTabId;
  hardwareSubTab: HardwareSubTabId;
}

export function resolveDeepLinkRoute(target: DeepLinkKind): DeepLinkResolution {
  if (target === "appearance") {
    return { activeTab: "settings", settingsTab: "appearance", hardwareSubTab: "sticks" };
  }
  if (target === "general") {
    return { activeTab: "settings", settingsTab: "general", hardwareSubTab: "sticks" };
  }
  return { activeTab: "settings", settingsTab: "hardware", hardwareSubTab: target };
}
