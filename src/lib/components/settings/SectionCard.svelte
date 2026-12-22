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
    margin: 0 0 8px 4px;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--fg-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
    overflow: hidden;
  }
</style>
