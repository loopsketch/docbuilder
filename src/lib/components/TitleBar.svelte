<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { t } from "$lib/i18n/locale.svelte";

  let {
    onOpenSettings,
    showWarning = false,
    showSettingsButton = true,
    documentTitle = null,
  }: {
    onOpenSettings: () => void;
    showWarning?: boolean;
    showSettingsButton?: boolean;
    documentTitle?: string | null;
  } = $props();

  async function startDrag(event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    await getCurrentWindow().startDragging();
  }
</script>

<div class="titlebar">
  <div
    class="drag-handle"
    data-tauri-drag-region
    onpointerdown={startDrag}
  >
    <span class="app-title">{t("app.name")}</span>
    {#if documentTitle}
      <span class="document-title">{documentTitle}</span>
    {/if}
  </div>
  <button
    type="button"
    class="settings-btn"
    aria-label={t("titlebar.settings")}
    title={t("titlebar.settings")}
    data-tauri-drag-region="false"
    onclick={onOpenSettings}
    hidden={!showSettingsButton}
  >
    <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="12" cy="12" r="3" />
      <path
        d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"
      />
    </svg>
    {#if showWarning}
      <span class="warn-dot" aria-hidden="true"></span>
    {/if}
  </button>
</div>

<style>
  .titlebar {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: 40px;
    padding-left: 72px;
    box-sizing: border-box;
    display: flex;
    align-items: stretch;
    z-index: 1000;
    border-bottom: 1px solid var(--color-border);
  }

  .drag-handle {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    padding-left: 4px;
    cursor: default;
    -webkit-user-select: none;
    user-select: none;
  }

  .app-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--color-titlebar-text);
    pointer-events: none;
  }

  .document-title {
    margin-left: 0.75rem;
    font-size: 12px;
    font-weight: 500;
    color: var(--color-text-muted);
    pointer-events: none;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .settings-btn {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    align-self: center;
    width: 28px;
    height: 24px;
    margin-right: 10px;
    flex-shrink: 0;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--color-icon);
    cursor: default;
  }

  .settings-btn[hidden] {
    display: none;
  }

  .settings-btn:hover {
    background: var(--color-hover-bg);
    color: var(--color-hover-text);
  }

  .settings-btn svg {
    width: 15px;
    height: 15px;
  }

  .warn-dot {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: #f59e0b;
    border: 1px solid var(--color-warn-dot-border);
  }
</style>
