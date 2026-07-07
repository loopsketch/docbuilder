<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import StepList from "$lib/components/StepList.svelte";
  import ImageList from "$lib/components/ImageList.svelte";
  import DocPreview from "$lib/components/DocPreview.svelte";
  import SettingsPanel from "$lib/components/SettingsPanel.svelte";
  import { applyTheme } from "$lib/theme";
  import { parseLocale, setLocale, t } from "$lib/i18n/locale.svelte";
  import type {
    CapturedImage,
    DocumentSnapshot,
    RecordedStep,
    Session,
    SettingsView,
    WorkspaceInfo,
  } from "$lib/types";

  let url = $state("https://example.com");
  let session = $state<Session | null>(null);
  let steps = $state<RecordedStep[]>([]);
  let images = $state<CapturedImage[]>([]);
  let markdown = $state("");
  let settings = $state<SettingsView | null>(null);
  let workspace = $state<WorkspaceInfo | null>(null);
  let isGenerating = $state(false);
  let isCapturing = $state(false);
  let isDocPreviewActive = $state(false);
  let statusMessage = $state("");
  let sidebarMode = $state<"main" | "settings">("main");
  let settingsPanelKey = $state(0);
  let activeTab = $state<"steps" | "images" | "doc">("steps");
  let markdownSaveTimer: ReturnType<typeof setTimeout> | undefined;

  function openSettings() {
    settingsPanelKey += 1;
    sidebarMode = "settings";
    statusMessage = "";
  }

  function closeSettings() {
    sidebarMode = "main";
  }

  function applyDocumentSnapshot(snapshot: DocumentSnapshot) {
    session = snapshot.session;
    steps = snapshot.session.steps;
    images = snapshot.session.images;
    markdown = snapshot.markdown ?? "";
    url = snapshot.last_url;
    workspace = snapshot.workspace;
    isDocPreviewActive = false;
    if (settings) {
      settings = { ...settings, last_url: snapshot.last_url };
    }
  }

  async function refreshWorkspace() {
    workspace = await invoke<WorkspaceInfo>("get_workspace_info");
  }

  function isDialogCancelled(message: string): boolean {
    return message.includes("selected") || message.includes("選択");
  }

  async function confirmDiscardChanges(): Promise<boolean> {
    await refreshWorkspace();
    if (!workspace?.dirty) return true;
    return confirm(t("confirm.discardChanges"));
  }

  async function handleFileNew() {
    if (sidebarMode === "settings") closeSettings();
    if (!(await confirmDiscardChanges())) return;

    if (session?.is_recording) {
      await invoke("stop_recording");
    }
    if (isDocPreviewActive) {
      await hideDocPreview();
    }

    try {
      const snapshot = await invoke<DocumentSnapshot>("new_document");
      applyDocumentSnapshot(snapshot);
      activeTab = "steps";
      statusMessage = t("status.newDocument");
    } catch (error) {
      statusMessage = String(error);
    }
  }

  async function handleFileOpen() {
    if (sidebarMode === "settings") closeSettings();
    if (!(await confirmDiscardChanges())) return;

    if (session?.is_recording) {
      await invoke("stop_recording");
    }
    if (isDocPreviewActive) {
      await hideDocPreview();
    }

    try {
      const snapshot = await invoke<DocumentSnapshot>("open_document", { path: null });
      applyDocumentSnapshot(snapshot);
      activeTab = "steps";
      statusMessage = t("status.opened", {
        name: snapshot.workspace.file_name ?? "document.docb",
      });
    } catch (error) {
      const message = String(error);
      if (!isDialogCancelled(message)) {
        statusMessage = message;
      }
    }
  }

  async function handleFileSave() {
    if (sidebarMode === "settings") closeSettings();

    try {
      const snapshot = await invoke<DocumentSnapshot>("save_document", { path: null });
      applyDocumentSnapshot(snapshot);
      statusMessage = t("status.saved", {
        name: snapshot.workspace.file_name ?? "document.docb",
      });
    } catch (error) {
      const message = String(error);
      if (!isDialogCancelled(message)) {
        statusMessage = message;
      }
    }
  }

  onMount(() => {
    let unlistenStep: (() => void) | undefined;
    let unlistenReady: (() => void) | undefined;
    let unlistenImage: (() => void) | undefined;
    let unlistenImageUpdated: (() => void) | undefined;
    let unlistenCaptureError: (() => void) | undefined;
    let unlistenNavigateSettings: (() => void) | undefined;
    let unlistenFileNew: (() => void) | undefined;
    let unlistenFileOpen: (() => void) | undefined;
    let unlistenFileSave: (() => void) | undefined;
    let unlistenDocumentChanged: (() => void) | undefined;
    let pollTimer: ReturnType<typeof setInterval> | undefined;

    async function refreshSteps() {
      steps = await invoke<RecordedStep[]>("get_steps");
    }

    async function refreshImages() {
      images = await invoke<CapturedImage[]>("get_images");
    }

    void (async () => {
      session = await invoke<Session>("get_session");
      steps = await invoke<RecordedStep[]>("get_steps");
      images = await invoke<CapturedImage[]>("get_images");
      settings = await invoke<SettingsView>("get_settings");
      setLocale(parseLocale(settings.language));
      await applyTheme(settings.theme);
      if (settings.last_url) {
        url = settings.last_url;
      }

      workspace = await invoke<WorkspaceInfo>("get_workspace_info");

      const generated = await invoke<string | null>("get_generated_markdown");
      if (generated) {
        markdown = generated;
      }

      isDocPreviewActive = await invoke<boolean>("is_doc_preview_active");

      unlistenStep = await listen<RecordedStep>("step-recorded", async (event) => {
        steps = [...steps, event.payload];
        await refreshWorkspace();
      });

      unlistenImage = await listen<CapturedImage>("image-captured", async (event) => {
        images = [...images, event.payload];
        await refreshSteps();
        await refreshWorkspace();
      });

      unlistenImageUpdated = await listen<CapturedImage>("image-updated", async (event) => {
        images = images.map((image) =>
          image.id === event.payload.id ? event.payload : image,
        );
        await refreshWorkspace();
      });

      unlistenCaptureError = await listen<string>("capture-error", (event) => {
        statusMessage = t("status.captureFailed", { error: event.payload });
      });

      unlistenNavigateSettings = await listen("navigate-settings", () => {
        openSettings();
      });

      unlistenFileNew = await listen("file-new-request", () => {
        void handleFileNew();
      });

      unlistenFileOpen = await listen("file-open-request", () => {
        void handleFileOpen();
      });

      unlistenFileSave = await listen("file-save-request", () => {
        void handleFileSave();
      });

      unlistenDocumentChanged = await listen<DocumentSnapshot>("document-changed", (event) => {
        applyDocumentSnapshot(event.payload);
      });

      unlistenReady = await listen<string>("recorder-ready", () => {
        statusMessage = t("status.recorderReady");
      });

      pollTimer = setInterval(async () => {
        const current = await invoke<Session>("get_session");
        if (current.is_recording) {
          await refreshSteps();
          await refreshImages();
        }
      }, 1500);
    })();

    return () => {
      unlistenStep?.();
      unlistenReady?.();
      unlistenImage?.();
      unlistenImageUpdated?.();
      unlistenCaptureError?.();
      unlistenNavigateSettings?.();
      unlistenFileNew?.();
      unlistenFileOpen?.();
      unlistenFileSave?.();
      unlistenDocumentChanged?.();
      if (pollTimer) clearInterval(pollTimer);
      if (markdownSaveTimer) clearTimeout(markdownSaveTimer);
    };
  });

  async function navigate() {
    statusMessage = "";
    await invoke("navigate_browser", { url });
  }

  async function toggleRecording() {
    if (!session) return;
    if (session.is_recording) {
      await invoke("stop_recording");
      session = { ...session, is_recording: false };
      steps = await invoke<RecordedStep[]>("get_steps");
      statusMessage = t("status.recordingStopped", { count: steps.length });
    } else {
      if (isDocPreviewActive) {
        await hideDocPreview();
      }
      await invoke("start_recording");
      session = { ...session, is_recording: true };
      statusMessage = t("status.recordingStarted");
    }
  }

  async function hideDocPreview() {
    await invoke("hide_doc_preview");
    isDocPreviewActive = false;
  }

  async function toggleDocPreview() {
    if (session?.is_recording) return;

    if (isDocPreviewActive) {
      await hideDocPreview();
      statusMessage = t("status.browserRestored");
      return;
    }

    if (!markdown.trim()) {
      statusMessage = t("status.previewNeedsDoc");
      return;
    }

    try {
      await invoke("show_doc_preview", { markdown });
      isDocPreviewActive = true;
      statusMessage = t("status.previewShown");
    } catch (error) {
      statusMessage = String(error);
    }
  }

  async function generateDocument() {
    isGenerating = true;
    statusMessage = t("status.generatingDoc");
    try {
      markdown = await invoke<string>("generate_document");
      activeTab = "doc";
      await refreshWorkspace();
      statusMessage = t("status.docGenerated");
    } catch (error) {
      statusMessage = String(error);
    } finally {
      isGenerating = false;
    }
  }

  async function exportMarkdown() {
    try {
      const path = await invoke<string>("export_markdown", { path: null });
      statusMessage = t("status.exportComplete", { path });
    } catch (error) {
      statusMessage = String(error);
    }
  }

  async function captureScreenshot() {
    isCapturing = true;
    statusMessage = t("status.capturing");
    try {
      const image = await invoke<CapturedImage>("capture_screenshot_manual", {
        windowId: null,
      });
      images = [...images, image];
      activeTab = "images";
      statusMessage = t("status.captured");
    } catch (error) {
      statusMessage = String(error);
    } finally {
      isCapturing = false;
    }
  }

  function handleImageUpdated(updated: CapturedImage) {
    images = images.map((image) => (image.id === updated.id ? updated : image));
  }

  function handleMarkdownChange(value: string) {
    markdown = value;
    if (markdownSaveTimer) {
      clearTimeout(markdownSaveTimer);
    }
    markdownSaveTimer = setTimeout(async () => {
      try {
        await invoke("update_generated_markdown", { markdown: value });
        await refreshWorkspace();
      } catch (error) {
        statusMessage = String(error);
      }
    }, 400);
  }

  async function newSession() {
    await handleFileNew();
  }

  const documentTitle = $derived(
    workspace?.file_name
      ? `${workspace.file_name}${workspace.dirty ? t("titlebar.editing") : ""}`
      : workspace?.dirty
        ? `${t("file.untitled")}${t("titlebar.editing")}`
        : null,
  );
</script>

<div class="app">
  <TitleBar
    onOpenSettings={openSettings}
    showSettingsButton={sidebarMode === "main"}
    showWarning={!!settings && !settings.gemini_api_key_configured}
    {documentTitle}
  />

  {#if sidebarMode === "main"}
    <section class="browser-controls">
    <label for="url-input">{t("url.label")}</label>
    <div class="url-row">
      <input
        id="url-input"
        type="url"
        bind:value={url}
        placeholder="https://example.com"
        onkeydown={(e) => e.key === "Enter" && navigate()}
      />
      <button type="button" onclick={navigate}>{t("url.navigate")}</button>
    </div>
    <p class="hint">{t("url.hint")}</p>
  </section>

  <section class="actions">
    <button
      type="button"
      class="record"
      class:active={session?.is_recording}
      onclick={toggleRecording}
    >
      {session?.is_recording ? t("action.recording") : t("action.record")}
    </button>
    <button type="button" onclick={captureScreenshot} disabled={isCapturing}>
      {isCapturing ? t("action.capturing") : t("action.capture")}
    </button>
    <button type="button" onclick={generateDocument} disabled={isGenerating || steps.length === 0}>
      {isGenerating ? t("action.generating") : t("action.generate")}
    </button>
    <button
      type="button"
      class:active={isDocPreviewActive}
      onclick={toggleDocPreview}
      disabled={!!session?.is_recording || !markdown.trim()}
    >
      {isDocPreviewActive ? t("action.browser") : t("action.preview")}
    </button>
    <button type="button" onclick={exportMarkdown} disabled={!markdown}>{t("action.export")}</button>
    <button type="button" class="secondary" onclick={newSession}>{t("action.newSession")}</button>
  </section>

  {#if statusMessage}
    <p class="status">{statusMessage}</p>
  {/if}

  <div class="tabs">
    <button
      type="button"
      class:active={activeTab === "steps"}
      onclick={() => (activeTab = "steps")}
    >
      {t("tab.steps")} ({steps.length})
    </button>
    <button
      type="button"
      class:active={activeTab === "images"}
      onclick={() => (activeTab = "images")}
    >
      {t("tab.images")} ({images.length})
    </button>
    <button
      type="button"
      class:active={activeTab === "doc"}
      onclick={() => (activeTab = "doc")}
    >
      {t("tab.document")}
    </button>
  </div>

    <main class="content">
      {#if activeTab === "steps"}
        <StepList {steps} />
      {:else if activeTab === "images"}
        <ImageList {images} onImageUpdated={handleImageUpdated} />
      {:else}
        <DocPreview {markdown} onMarkdownChange={handleMarkdownChange} />
      {/if}
    </main>
  {:else if settings}
    <div class="settings-sidebar">
      <h2 class="settings-title">{t("settings.title")}</h2>
      {#key settingsPanelKey}
        <SettingsPanel
          savedSettings={settings}
          onSave={(value) => {
            settings = value;
          }}
          onClose={closeSettings}
        />
      {/key}
    </div>
  {/if}
</div>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 1rem;
    padding-top: calc(40px + 0.5rem);
    box-sizing: border-box;
    gap: 0.75rem;
  }

  .browser-controls label {
    display: block;
    font-size: 0.75rem;
    font-weight: 600;
    margin-bottom: 0.25rem;
    color: var(--color-text-label);
  }

  .url-row {
    display: flex;
    gap: 0.5rem;
  }

  .url-row input {
    flex: 1;
    padding: 0.5rem 0.625rem;
    border: 1px solid var(--color-border-input);
    border-radius: 6px;
    font-size: 0.8125rem;
    background: var(--color-surface);
    color: var(--color-text);
  }

  .hint {
    margin: 0.375rem 0 0;
    font-size: 0.6875rem;
    color: var(--color-text-muted);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  button {
    padding: 0.5rem 0.875rem;
    border: 1px solid var(--color-border-input);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 0.8125rem;
    cursor: default;
  }

  button:hover:not(:disabled) {
    border-color: var(--color-accent);
    color: var(--color-accent-text);
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  button.record.active {
    background: var(--color-record-bg);
    border-color: var(--color-record-border);
    color: var(--color-record-text);
  }

  button.active:not(.record) {
    background: var(--color-accent-bg);
    border-color: var(--color-accent);
    color: var(--color-accent-text);
    font-weight: 600;
  }

  button.secondary {
    background: transparent;
  }

  .status {
    margin: 0;
    font-size: 0.75rem;
    color: var(--color-accent-text);
    background: var(--color-accent-bg);
    padding: 0.5rem 0.625rem;
    border-radius: 6px;
  }

  .tabs {
    display: flex;
    gap: 0.25rem;
    border-bottom: 1px solid var(--color-border);
    padding-bottom: 0.25rem;
  }

  .tabs button {
    border: none;
    background: transparent;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    padding: 0.375rem 0.75rem;
    color: var(--color-text-secondary);
  }

  .tabs button.active {
    border-bottom-color: var(--color-accent);
    color: var(--color-accent-text);
    font-weight: 600;
  }

  .content {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .settings-sidebar {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    gap: 0.75rem;
  }

  .settings-title {
    margin: 0;
    font-size: 1rem;
    font-weight: 700;
    color: var(--color-text);
  }
</style>
