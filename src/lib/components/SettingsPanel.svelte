<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { applyTheme } from "$lib/theme";
  import { parseLocale, setLocale, t } from "$lib/i18n/locale.svelte";
  import type { AppLanguage, SettingsView, ThemePreference } from "$lib/types";

  const THEME_OPTIONS: ThemePreference[] = ["light", "dark", "system"];
  const LANGUAGE_OPTIONS: AppLanguage[] = ["en", "ja"];

  let {
    savedSettings,
    onSave,
    onClose,
  }: {
    savedSettings: SettingsView;
    onSave: (settings: SettingsView) => void;
    onClose: () => void;
  } = $props();

  let draftTheme = $state<ThemePreference>("system");
  let draftLanguage = $state<AppLanguage>("en");
  let apiKeyInput = $state("");
  let clearApiKey = $state(false);
  let statusMessage = $state("");
  let isSaving = $state(false);

  $effect(() => {
    draftTheme = savedSettings.theme;
    draftLanguage = savedSettings.language;
    apiKeyInput = "";
    clearApiKey = false;
    statusMessage = "";
  });

  function themeLabel(theme: ThemePreference): string {
    if (theme === "light") return t("settings.theme.light");
    if (theme === "dark") return t("settings.theme.dark");
    return t("settings.theme.system");
  }

  function languageLabel(language: AppLanguage): string {
    return language === "ja" ? t("settings.language.ja") : t("settings.language.en");
  }

  async function selectTheme(theme: ThemePreference) {
    draftTheme = theme;
    await applyTheme(theme);
  }

  async function selectLanguage(language: AppLanguage) {
    draftLanguage = language;
    setLocale(language);
  }

  async function cancel() {
    await applyTheme(savedSettings.theme);
    setLocale(savedSettings.language);
    onClose();
  }

  async function save() {
    isSaving = true;
    statusMessage = "";
    try {
      let current = savedSettings;

      if (clearApiKey && savedSettings.gemini_api_key_configured) {
        current = await invoke<SettingsView>("clear_gemini_api_key");
      }

      if (apiKeyInput.trim()) {
        current = await invoke<SettingsView>("save_gemini_api_key", {
          apiKey: apiKeyInput.trim(),
        });
      }

      if (draftTheme !== current.theme) {
        current = await invoke<SettingsView>("save_theme", { theme: draftTheme });
      }

      if (draftLanguage !== current.language) {
        current = await invoke<SettingsView>("save_language", { language: draftLanguage });
      }

      setLocale(parseLocale(current.language));
      await applyTheme(current.theme);
      onSave(current);
      onClose();
    } catch (error) {
      statusMessage = String(error);
    } finally {
      isSaving = false;
    }
  }
</script>

<div class="settings">
  <section class="section">
    <h2>{t("settings.language.title")}</h2>
    <p class="description">{t("settings.language.description")}</p>

    <div class="radio-group" role="radiogroup" aria-label={t("settings.language.title")}>
      {#each LANGUAGE_OPTIONS as language}
        <label class="radio-option">
          <input
            type="radio"
            name="language"
            value={language}
            bind:group={draftLanguage}
            disabled={isSaving}
            onchange={() => selectLanguage(language)}
          />
          <span>{languageLabel(language)}</span>
        </label>
      {/each}
    </div>
  </section>

  <section class="section">
    <h2>{t("settings.theme.title")}</h2>
    <p class="description">{t("settings.theme.description")}</p>

    <div class="radio-group" role="radiogroup" aria-label={t("settings.theme.aria")}>
      {#each THEME_OPTIONS as theme}
        <label class="radio-option">
          <input
            type="radio"
            name="theme"
            value={theme}
            bind:group={draftTheme}
            disabled={isSaving}
            onchange={() => selectTheme(theme)}
          />
          <span>{themeLabel(theme)}</span>
        </label>
      {/each}
    </div>
  </section>

  <section class="section">
    <h2>{t("settings.api.title")}</h2>
    <p class="description">{t("settings.api.description")}</p>

    <div class="status-row">
      {#if clearApiKey}
        <span class="badge unset">{t("settings.api.removeOnSave")}</span>
      {:else if savedSettings.gemini_api_key_configured}
        <span class="badge configured">{t("settings.api.configured")}</span>
        {#if savedSettings.gemini_api_key_masked}
          <span class="masked">{savedSettings.gemini_api_key_masked}</span>
        {/if}
      {:else}
        <span class="badge unset">{t("settings.api.unset")}</span>
      {/if}
    </div>

    <label for="api-key-input">{t("settings.api.keyLabel")}</label>
    <input
      id="api-key-input"
      type="password"
      bind:value={apiKeyInput}
      placeholder="AIza..."
      autocomplete="off"
      disabled={isSaving || clearApiKey}
    />

    {#if savedSettings.gemini_api_key_configured}
      <label class="checkbox-row">
        <input type="checkbox" bind:checked={clearApiKey} disabled={isSaving} />
        {t("settings.api.removeCheckbox")}
      </label>
    {/if}

    <p class="hint">
      {t("settings.api.hint")}
      <a href="https://aistudio.google.com/apikey" target="_blank" rel="noopener noreferrer">
        Google AI Studio
      </a>
    </p>
  </section>

  {#if statusMessage}
    <p class="message">{statusMessage}</p>
  {/if}

  <footer class="footer">
    <button type="button" class="secondary" onclick={cancel} disabled={isSaving}>
      {t("settings.cancel")}
    </button>
    <button type="button" onclick={save} disabled={isSaving}>
      {isSaving ? t("settings.saving") : t("settings.save")}
    </button>
  </footer>
</div>

<style>
  .settings {
    flex: 1;
    overflow-y: auto;
    padding: 0.25rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    min-height: 0;
  }

  .section {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 1rem;
  }

  h2 {
    margin: 0 0 0.5rem;
    font-size: 0.9375rem;
  }

  .description {
    margin: 0 0 0.75rem;
    font-size: 0.75rem;
    color: var(--color-text-secondary);
    line-height: 1.5;
  }

  .radio-group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .radio-option {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.8125rem;
    color: var(--color-text);
    cursor: default;
  }

  .radio-option input[type="radio"] {
    margin: 0;
    width: 1rem;
    height: 1rem;
    accent-color: var(--color-accent);
    cursor: default;
    flex-shrink: 0;
  }

  .radio-option:has(input:disabled) {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .radio-option:has(input:disabled) input {
    cursor: not-allowed;
  }

  .status-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
    min-width: 0;
  }

  .badge {
    flex-shrink: 0;
    font-size: 0.6875rem;
    font-weight: 600;
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
  }

  .badge.configured {
    background: var(--color-badge-success-bg);
    color: var(--color-badge-success-text);
  }

  .badge.unset {
    background: var(--color-badge-warn-bg);
    color: var(--color-badge-warn-text);
  }

  .masked {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 0.75rem;
    color: var(--color-text-secondary);
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  label {
    display: block;
    font-size: 0.75rem;
    font-weight: 600;
    margin-bottom: 0.25rem;
    color: var(--color-text-label);
  }

  input[type="password"] {
    width: 100%;
    box-sizing: border-box;
    padding: 0.5rem 0.625rem;
    border: 1px solid var(--color-border-input);
    border-radius: 6px;
    font-size: 0.8125rem;
    margin-bottom: 0.75rem;
    background: var(--color-surface);
    color: var(--color-text);
  }

  .checkbox-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.8125rem;
    font-weight: 400;
    color: var(--color-text-secondary);
    margin-bottom: 0.75rem;
    cursor: default;
  }

  .checkbox-row input {
    margin: 0;
  }

  .hint {
    margin: 0;
    font-size: 0.6875rem;
    color: var(--color-text-muted);
  }

  .hint a {
    color: var(--color-accent);
  }

  .message {
    margin: 0;
    font-size: 0.75rem;
    color: var(--color-accent-text);
    background: var(--color-accent-bg);
    padding: 0.5rem 0.625rem;
    border-radius: 6px;
  }

  .footer {
    margin-top: auto;
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    padding-top: 0.25rem;
    position: sticky;
    bottom: 0;
    background: var(--color-bg);
    padding-bottom: 0.25rem;
  }

  .footer button {
    padding: 0.5rem 0.875rem;
    border: 1px solid var(--color-border-input);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 0.8125rem;
    cursor: default;
  }

  .footer button:hover:not(:disabled) {
    border-color: var(--color-accent);
    color: var(--color-accent-text);
  }

  .footer button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .footer button.secondary {
    background: transparent;
  }
</style>
