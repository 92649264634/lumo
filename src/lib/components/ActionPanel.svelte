<script lang="ts">
  import ResultRow from './ResultRow.svelte';
  import SectionHeader from './SectionHeader.svelte';
  import type { ActionItem } from '../types';

  let {
    actions,
    selectedIndex,
    onhover,
    onactivate,
  }: {
    actions: ActionItem[];
    selectedIndex: number;
    onhover: (index: number) => void;
    onactivate: (index: number) => void;
  } = $props();
</script>

<SectionHeader title="ACTIONS" />
{#each actions as action, i (action.id)}
  <ResultRow
    selected={i === selectedIndex}
    icon={action.icon}
    title={action.label}
    right={action.shortcut}
    danger={action.danger === true}
    onclick={() => onactivate(i)}
    onmouseenter={() => onhover(i)}
  />
{/each}
