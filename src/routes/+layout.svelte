<script lang="ts">
  import "../app.css";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { applyTheme } from "$lib/theme";
  import { parseLocale, setLocale } from "$lib/i18n/locale.svelte";
  import type { SettingsView } from "$lib/types";

  let { children } = $props();

  onMount(() => {
    let unlistenLocale: (() => void) | undefined;

    void (async () => {
      const settings = await invoke<SettingsView>("get_settings");
      setLocale(parseLocale(settings.language));
      await applyTheme(settings.theme);
    })();

    void listen<string>("locale-changed", (event) => {
      setLocale(parseLocale(event.payload));
    }).then((unlisten) => {
      unlistenLocale = unlisten;
    });

    return () => {
      unlistenLocale?.();
    };
  });
</script>

{@render children()}
