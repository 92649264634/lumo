<script lang="ts">
  import { api, errorText } from '../services/ipc';
  import { logFrontend } from '../services/frontendLog';
  import { showSettingsToast } from './toast.svelte.js';
  import { parseMarkdown, type InlineToken } from '../markdown';

  let { markdown }: { markdown: string } = $props();

  const blocks = $derived(parseMarkdown(markdown));

  async function openLink(href: string) {
    try {
      await api.openExternalUrl(href);
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('warn', `release notes link open failed: ${detail}`);
    }
  }
</script>

{#snippet inline(tokens: InlineToken[])}
  {#each tokens as token}
    {#if token.kind === 'text'}{token.text}
    {:else if token.kind === 'code'}<code>{token.text}</code>
    {:else if token.kind === 'strong'}<strong>{@render inline(token.children)}</strong>
    {:else if token.kind === 'em'}<em>{@render inline(token.children)}</em>
    {:else if token.kind === 'link'}
      <button
        type="button"
        class="md-link"
        title={token.href}
        onclick={() => void openLink(token.href)}
      >{@render inline(token.children)}</button>
    {:else if token.kind === 'break'}<br />
    {/if}
  {/each}
{/snippet}

<div class="release-notes">
  {#each blocks as block}
    {#if block.type === 'heading'}
      <svelte:element this={`h${block.level}`} class={`md-heading md-h${block.level}`}>
        {@render inline(block.tokens)}
      </svelte:element>
    {:else if block.type === 'paragraph'}
      <p>{@render inline(block.tokens)}</p>
    {:else if block.type === 'list'}
      {#if block.ordered}
        <ol>
          {#each block.items as item}
            <li style={`--md-depth:${item.depth}`}>{@render inline(item.tokens)}</li>
          {/each}
        </ol>
      {:else}
        <ul>
          {#each block.items as item}
            <li style={`--md-depth:${item.depth}`}>{@render inline(item.tokens)}</li>
          {/each}
        </ul>
      {/if}
    {:else if block.type === 'quote'}
      <blockquote>{@render inline(block.tokens)}</blockquote>
    {:else if block.type === 'code'}
      <pre><code>{block.text}</code></pre>
    {:else if block.type === 'rule'}
      <hr />
    {/if}
  {/each}
</div>

<style>
  .release-notes {
    max-height: 52vh;
    padding: 14px 16px;
    overflow: auto;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: var(--field-bg);
    color: var(--fg);
    font-size: 12.5px;
    line-height: 1.7;
    overflow-wrap: anywhere;
  }

  .release-notes :global(.md-heading) {
    margin: 16px 0 6px;
    font-weight: 650;
    line-height: 1.35;
    color: var(--fg);
  }

  .release-notes :global(.md-heading:first-child) {
    margin-top: 0;
  }

  .release-notes :global(.md-h1) {
    font-size: 18px;
  }

  .release-notes :global(.md-h2) {
    font-size: 15.5px;
  }

  .release-notes :global(.md-h3) {
    font-size: 13.5px;
  }

  .release-notes :global(.md-h4),
  .release-notes :global(.md-h5),
  .release-notes :global(.md-h6) {
    font-size: 12.5px;
  }

  .release-notes :global(p) {
    margin: 7px 0;
  }

  .release-notes :global(ul),
  .release-notes :global(ol) {
    margin: 7px 0;
    padding-inline-start: 20px;
  }

  .release-notes :global(li) {
    margin: 4px 0;
    margin-inline-start: calc(var(--md-depth, 0) * 16px);
  }

  .release-notes :global(li::marker) {
    color: var(--fg-subtle);
  }

  .release-notes :global(strong) {
    font-weight: 650;
    color: var(--fg);
  }

  .release-notes :global(em) {
    font-style: italic;
  }

  .release-notes :global(code) {
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--chip-bg);
    font-family: 'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 11.5px;
  }

  .release-notes :global(pre) {
    margin: 8px 0;
    padding: 10px 12px;
    overflow-x: auto;
    border-radius: 9px;
    background: var(--chip-bg);
  }

  .release-notes :global(pre code) {
    padding: 0;
    background: transparent;
    font-size: 11.5px;
    line-height: 1.6;
    white-space: pre;
  }

  .release-notes :global(blockquote) {
    margin: 9px 0;
    padding: 8px 12px;
    border-left: 3px solid color-mix(in srgb, var(--accent) 55%, transparent);
    border-radius: 0 8px 8px 0;
    background: color-mix(in srgb, var(--accent) 7%, transparent);
    color: var(--fg-muted);
  }

  .release-notes :global(hr) {
    margin: 12px 0;
    border: none;
    border-top: 1px solid var(--line-soft);
  }

  .release-notes :global(.md-link) {
    display: inline;
    padding: 0;
    border: none;
    background: none;
    color: var(--accent);
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 2px;
    cursor: pointer;
  }

  .release-notes :global(.md-link:hover) {
    color: color-mix(in srgb, var(--accent) 78%, var(--fg));
  }
</style>
