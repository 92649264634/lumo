<script lang="ts">
  import { tick } from 'svelte';

  let {
    container,
    selectedIndex,
    version = '',
  }: {
    container: HTMLElement | null;
    selectedIndex: number;
    version?: string;
  } = $props();

  let top = $state(0);
  let height = $state(0);
  let visible = $state(false);
  let animated = $state(false);
  let lastKey = '';
  let frame = 0;

  $effect(() => {
    const root = container;
    const index = selectedIndex;
    void version;
    if (!root) {
      visible = false;
      return;
    }
    const key = `${index}:${version}`;
    void tick().then(() => {
      if (!root) return;
      const row = root.querySelector<HTMLElement>(`[data-beam-index="${index}"]`);
      if (!row) {
        visible = false;
        return;
      }
      const rowHeight = row.offsetHeight;
      const inset = Math.min(9, Math.round(rowHeight * 0.22));
      const nextTop = row.offsetTop + inset;
      const nextHeight = Math.max(6, rowHeight - inset * 2);
      if (lastKey === '') {
        top = nextTop;
        height = nextHeight;
        lastKey = key;
        cancelAnimationFrame(frame);
        frame = requestAnimationFrame(() => {
          animated = true;
          visible = true;
        });
        return;
      }
      if (lastKey !== key) {
        lastKey = key;
        top = nextTop;
        height = nextHeight;
        visible = true;
      }
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<div
  class={['selection-beam', visible && 'visible', animated && 'animated']}
  style:top={`${top}px`}
  style:height={`${height}px`}
  aria-hidden="true"
></div>

<style>
  .selection-beam {
    position: absolute;
    left: 9px;
    z-index: 1;
    width: 3px;
    border-radius: 3px;
    background: var(--accent);
    box-shadow:
      0 0 12px 1px var(--accent-glow),
      0 0 3px var(--accent);
    opacity: 0;
    pointer-events: none;
    transform: translateY(6px) scaleY(0.8);
    transition:
      transform 0.18s cubic-bezier(0.22, 1, 0.36, 1),
      opacity 0.16s ease;
  }

  .selection-beam.visible {
    opacity: 1;
    transform: none;
  }

  .selection-beam.animated {
    transition:
      top 0.16s cubic-bezier(0.22, 1, 0.36, 1),
      height 0.16s cubic-bezier(0.22, 1, 0.36, 1),
      transform 0.18s cubic-bezier(0.22, 1, 0.36, 1),
      opacity 0.16s ease;
  }
</style>
