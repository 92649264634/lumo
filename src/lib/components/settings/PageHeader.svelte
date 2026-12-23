<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    description,
    stacked = false,
    children,
  }: {
    title: string;
    description?: string;
    stacked?: boolean;
    children?: Snippet;
  } = $props();
</script>

<header class={['page-header', stacked && 'stacked']}>
  <div class="page-heading">
    <h1>{title}</h1>
    {#if description}
      <p class="desc">{description}</p>
    {/if}
  </div>
  {#if children}
    <div class="page-actions">{@render children()}</div>
  {/if}
</header>

<style>
  .page-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 16px 20px;
  }

  .page-header.stacked {
    flex-direction: column;
    align-items: stretch;
    gap: 14px;
  }

  .page-header.stacked .page-actions {
    justify-content: flex-start;
    padding-top: 0;
  }

  .page-heading {
    min-width: 0;
  }

  h1 {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 0;
    font-size: 26px;
    font-weight: 660;
    line-height: 1.2;
    letter-spacing: -0.025em;
    color: var(--fg);
  }

  h1::before {
    content: '';
    flex: none;
    width: 3px;
    height: 22px;
    border-radius: 3px;
    background: linear-gradient(180deg, var(--accent), color-mix(in srgb, var(--accent) 25%, transparent));
    box-shadow: 0 0 14px var(--accent-glow);
  }

  .desc {
    margin: 8px 0 0 15px;
    max-width: 640px;
    font-size: 13px;
    line-height: 1.55;
    color: var(--fg-muted);
  }

  .page-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: 8px;
    padding-top: 2px;
  }

  @media (max-width: 720px) {
    .page-actions {
      justify-content: flex-start;
    }
  }
</style>
