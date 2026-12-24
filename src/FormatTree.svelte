<script lang="ts">
  import type { TreeNode } from './lib/formatText';

  let {
    nodes,
    collapsed,
    onToggle,
  }: {
    nodes: TreeNode[];
    collapsed: Set<string>;
    onToggle: (id: string) => void;
  } = $props();
</script>

{#snippet renderNodes(list: TreeNode[])}
  {#each list as node (node.id)}
    <div
      class="tree-row"
      style:padding-left={`${node.depth * 22 + 10}px`}
    >
      {#if node.container}
        <button
          type="button"
          class="tree-toggle"
          aria-expanded={!collapsed.has(node.id)}
          aria-label={collapsed.has(node.id) ? '展开节点' : '折叠节点'}
          onclick={() => onToggle(node.id)}
        >
          {collapsed.has(node.id) ? '▸' : '▾'}
        </button>
      {:else}
        <span class="tree-toggle-spacer" aria-hidden="true"></span>
      {/if}
      {#if node.key !== null}
        <span class="tk-key">{JSON.stringify(node.key)}</span><span class="tk-punc">: </span>
      {/if}
      {#if node.container}
        <span class="tk-punc">{node.isArray ? '[' : '{'}</span>
        {#if collapsed.has(node.id)}
          <span class="tree-fold">…</span>
          <span class="tk-punc">{node.isArray ? ']' : '}'}</span>
        {/if}
      {:else}
        {#each node.valueTokens as token, i (i)}
          <span class={token.cls ? `tk-${token.cls}` : undefined}>{token.text}</span>
        {/each}
      {/if}
      {#if !node.isLast}<span class="tk-punc">,</span>{/if}
    </div>
    {#if node.container && !collapsed.has(node.id)}
      {@render renderNodes(node.children)}
      <div class="tree-row" style:padding-left={`${node.depth * 22 + 10}px`}>
        <span class="tree-toggle-spacer" aria-hidden="true"></span>
        <span class="tk-punc">{node.isArray ? ']' : '}'}</span>
        {#if !node.isLast}<span class="tk-punc">,</span>{/if}
      </div>
    {/if}
  {/each}
{/snippet}

{@render renderNodes(nodes)}

<style>
  .tree-row {
    display: flex;
    align-items: center;
    gap: 3px;
    padding-top: 1px;
    padding-bottom: 1px;
    padding-right: 14px;
    white-space: nowrap;
  }
  .tree-row:hover {
    background: color-mix(in srgb, var(--accent) 6%, transparent);
  }
  .tree-toggle {
    width: 22px;
    height: 22px;
    flex: none;
    border: 0;
    background: transparent;
    padding: 0;
    color: var(--fg-muted);
    font: 700 15px/1 var(--font-ui);
    cursor: pointer;
    border-radius: 4px;
  }
  .tree-toggle:hover {
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }
  .tree-toggle-spacer {
    width: 22px;
    flex: none;
  }
  .tree-fold {
    color: var(--fg-subtle);
    font: 400 12px/1 var(--font-mono);
    margin: 0 4px;
  }
</style>
