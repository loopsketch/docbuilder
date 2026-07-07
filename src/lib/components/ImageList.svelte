<script lang="ts">
  import { invoke, convertFileSrc } from "@tauri-apps/api/core";
  import type { CapturedImage } from "$lib/types";
  import { localeState, t } from "$lib/i18n/locale.svelte";

  let {
    images = [],
    onImageUpdated,
  }: {
    images?: CapturedImage[];
    onImageUpdated?: (image: CapturedImage) => void;
  } = $props();

  let savingId = $state<string | null>(null);

  function formatTime(timestamp: number): string {
    return new Date(timestamp).toLocaleTimeString(
      localeState.current === "ja" ? "ja-JP" : "en-US",
    );
  }

  function sourceLabel(source: string): string {
    if (source === "click") return t("images.source.click");
    if (source === "manual") return t("images.source.manual");
    return source;
  }

  async function saveCaption(image: CapturedImage, caption: string) {
    savingId = image.id;
    try {
      const updated = await invoke<CapturedImage>("update_image_caption", {
        imageId: image.id,
        caption,
      });
      onImageUpdated?.(updated);
    } finally {
      savingId = null;
    }
  }
</script>

<div class="image-list">
  {#if images.length === 0}
    <p class="empty">{t("images.empty")}</p>
  {:else}
    <ol>
      {#each images as image (image.id)}
        <li class="image-card">
          <img src={convertFileSrc(image.file_path)} alt={image.caption || "screenshot"} />
          <div class="meta">
            <div class="meta-row">
              <span class="badge">{sourceLabel(image.source)}</span>
              <span class="time">{formatTime(image.timestamp)}</span>
            </div>
            <label for={`caption-${image.id}`}>{t("images.caption")}</label>
            <textarea
              id={`caption-${image.id}`}
              value={image.caption}
              rows="3"
              onchange={(e) => saveCaption(image, e.currentTarget.value)}
            ></textarea>
            {#if savingId === image.id}
              <p class="saving">{t("images.saving")}</p>
            {/if}
          </div>
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .image-list {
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
    gap: 0.75rem;
  }

  .image-card {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    overflow: hidden;
  }

  img {
    display: block;
    width: 100%;
    max-height: 180px;
    object-fit: cover;
    background: var(--color-bg);
  }

  .meta {
    padding: 0.75rem;
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }

  .meta-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .badge {
    font-size: 0.6875rem;
    font-weight: 600;
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
    background: var(--color-accent-bg);
    color: var(--color-accent-text);
  }

  .time {
    font-size: 0.75rem;
    color: var(--color-text-muted);
  }

  label {
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--color-text-label);
  }

  textarea {
    width: 100%;
    box-sizing: border-box;
    padding: 0.5rem 0.625rem;
    border: 1px solid var(--color-border-input);
    border-radius: 6px;
    font-size: 0.8125rem;
    resize: vertical;
    font-family: inherit;
    background: var(--color-surface);
    color: var(--color-text);
  }

  .saving {
    margin: 0;
    font-size: 0.75rem;
    color: var(--color-accent);
  }
</style>
