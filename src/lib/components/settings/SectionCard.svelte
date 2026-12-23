<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    children,
  }: {
    title?: string;
    children?: Snippet;
  } = $props();
</script>

{#if title}
  <div class="section-title">{title}</div>
{/if}
<div class="card">
  {@render children?.()}
</div>

<style>
  .section-title {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 10px 4px;
    font-size: 11.5px;
    font-weight: 650;
    letter-spacing: 0.06em;
    color: var(--fg-muted);
  }

  .section-title::before {
    content: '';
    width: 9px;
    height: 2px;
    border-radius: 2px;
    background: linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 25%, transparent));
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 16px;
    background: var(--bg-card);
    box-shadow:
      var(--card-shadow),
      inset 0 1px 0 var(--card-highlight);
    overflow: hidden;
  }
</style>
