<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";

  let {
    markdown = "",
    onMarkdownChange,
  }: {
    markdown?: string;
    onMarkdownChange?: (value: string) => void;
  } = $props();
</script>

<div class="editor">
  {#if !markdown && !onMarkdownChange}
    <p class="empty">{t("doc.empty")}</p>
  {:else}
    <textarea
      class="markdown-input"
      value={markdown}
      placeholder={t("doc.placeholder")}
      spellcheck="false"
      oninput={(event) => onMarkdownChange?.(event.currentTarget.value)}
    ></textarea>
  {/if}
</div>

<style>
  .editor {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .empty {
    color: var(--color-empty);
    font-size: 0.8125rem;
    margin: 0;
    background: var(--color-surface-muted);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 0.75rem;
  }

  .markdown-input {
    flex: 1;
    width: 100%;
    min-height: 0;
    box-sizing: border-box;
    margin: 0;
    padding: 0.75rem;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface-muted);
    color: var(--color-code-text);
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 0.75rem;
    line-height: 1.5;
    resize: none;
  }

  .markdown-input:focus {
    outline: none;
    border-color: var(--color-accent);
  }
</style>
