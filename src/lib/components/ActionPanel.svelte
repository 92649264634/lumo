<script lang="ts">
  import ResultRow from './ResultRow.svelte';
  import SectionHeader from './SectionHeader.svelte';
  import SelectionBeam from './SelectionBeam.svelte';
  import { t } from '../i18n/index.svelte.js';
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

  let listboxEl = $state<HTMLElement | null>(null);
</script>

<div class="listbox action-panel" role="listbox" aria-label={t('action.sectionTitle')} bind:this={listboxEl}>
  <SelectionBeam
    container={listboxEl}
    selectedIndex={selectedIndex}
    version={`actions:${actions.length}`}
  />
  <SectionHeader title={t('action.sectionTitle')} />
  {#each actions as action, i (action.id)}
    <ResultRow
      selected={i === selectedIndex}
      option
      rowIndex={i}
      icon={action.icon}
      title={action.label}
      right={action.shortcut}
      keyHint
      danger={action.danger === true}
      onclick={() => onactivate(i)}
      onmouseenter={() => onhover(i)}
    />
  {/each}
</div>

<style>
  .listbox {
    position: relative;
  }
</style>
