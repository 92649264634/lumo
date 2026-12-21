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
    margin: 0 0 6px 2px;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    overflow: hidden;
  }
</style>
