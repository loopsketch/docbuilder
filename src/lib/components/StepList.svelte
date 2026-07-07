<script lang="ts">
  import type { RecordedStep } from "$lib/types";
  import type { MessageKey } from "$lib/i18n/en";
  import { localeState, t } from "$lib/i18n/locale.svelte";

  let { steps = [] }: { steps?: RecordedStep[] } = $props();

  const ACTION_KEYS: Record<string, MessageKey> = {
    navigate: "steps.navigate",
    click: "steps.click",
    input: "steps.input",
    select: "steps.select",
    scroll: "steps.scroll",
    submit: "steps.submit",
    popup_open: "steps.popup_open",
    popup_close: "steps.popup_close",
  };

  function formatTime(timestamp: number): string {
    return new Date(timestamp).toLocaleTimeString(
      localeState.current === "ja" ? "ja-JP" : "en-US",
    );
  }

  function actionLabel(action: string): string {
    const key = ACTION_KEYS[action];
    return key ? t(key) : action;
  }
</script>

<div class="step-list">
  {#if steps.length === 0}
    <p class="empty">{t("steps.empty")}</p>
  {:else}
    <ol>
      {#each steps as step (step.id)}
        <li class="step" class:popup={step.action.startsWith("popup")}>
          <div class="step-header">
            <span class="action">{actionLabel(step.action)}</span>
            <span class="time">{formatTime(step.timestamp)}</span>
          </div>
          <div class="meta">
            <span class="window">window: {step.window_id.slice(0, 8)}</span>
            {#if step.parent_window_id}
              <span class="parent">← {step.parent_window_id.slice(0, 8)}</span>
            {/if}
          </div>
          {#if step.target?.text}
            <p class="target">{step.target.text}</p>
          {/if}
          {#if step.value}
            <p class="value">{step.value}</p>
          {/if}
          {#if step.url}
            <p class="url">{step.url}</p>
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .step-list {
    flex: 1;
    overflow-y: auto;
    padding: 0.5rem;
  }

  .empty {
    color: var(--color-empty);
    font-size: 0.875rem;
    padding: 1rem;
    text-align: center;
  }

  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .step {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 0.625rem 0.75rem;
    font-size: 0.8125rem;
  }

  .step.popup {
    border-left: 3px solid var(--color-accent);
  }

  .step-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.25rem;
  }

  .action {
    font-weight: 600;
    color: var(--color-text);
  }

  .time {
    color: var(--color-text-muted);
    font-size: 0.75rem;
  }

  .meta {
    display: flex;
    gap: 0.5rem;
    color: var(--color-text-secondary);
    font-size: 0.75rem;
    margin-bottom: 0.25rem;
  }

  .target {
    margin: 0.25rem 0 0;
    color: var(--color-text-label);
  }

  .value {
    margin: 0.125rem 0 0;
    color: var(--color-text-secondary);
    font-family: monospace;
    font-size: 0.75rem;
  }

  .url {
    margin: 0.25rem 0 0;
    color: var(--color-text-muted);
    font-size: 0.6875rem;
    word-break: break-all;
  }
</style>
