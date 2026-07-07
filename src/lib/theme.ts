import { invoke } from "@tauri-apps/api/core";
import type { ThemePreference } from "$lib/types";

let systemMediaQuery: MediaQueryList | null = null;
let systemListener: (() => void) | null = null;

export function resolveEffectiveTheme(
  preference: ThemePreference,
): "light" | "dark" {
  if (preference === "dark") return "dark";
  if (preference === "light") return "light";
  return window.matchMedia("(prefers-color-scheme: dark)").matches
    ? "dark"
    : "light";
}

async function syncBrowserTheme(preference: ThemePreference) {
  try {
    await invoke("sync_browser_theme", { theme: preference });
  } catch {
    // WebView 未初期化時などは無視
  }
}

export async function applyTheme(preference: ThemePreference) {
  document.documentElement.dataset.theme = preference;
  setupSystemListener(preference);
  await syncBrowserTheme(preference);
}

function setupSystemListener(preference: ThemePreference) {
  if (systemListener && systemMediaQuery) {
    systemMediaQuery.removeEventListener("change", systemListener);
    systemListener = null;
    systemMediaQuery = null;
  }

  if (preference !== "system" || typeof window === "undefined") {
    return;
  }

  systemMediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
  systemListener = () => {
    document.documentElement.dataset.theme = "system";
    void syncBrowserTheme("system");
  };
  systemMediaQuery.addEventListener("change", systemListener);
}

export const THEME_OPTIONS: { value: ThemePreference; label: string }[] = [
  { value: "light", label: "ライト" },
  { value: "dark", label: "ダーク" },
  { value: "system", label: "システム" },
];
