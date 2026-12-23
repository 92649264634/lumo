<script lang="ts">
  import BrowserIcon from '../BrowserIcon.svelte';

  let {
    value = $bindable(''),
    options,
    onchange,
    disabled = false,
    label = '',
  }: {
    value?: string;
    options: { value: string; label: string; icon: string }[];
    onchange?: (value: string) => void;
    disabled?: boolean;
    label?: string;
  } = $props();

  let open = $state(false);
  let placement = $state<'bottom' | 'top'>('bottom');
  let activeIndex = $state(0);
  let rootEl = $state<HTMLDivElement | null>(null);
  let triggerEl = $state<HTMLButtonElement | null>(null);

  const current = $derived(options.find((option) => option.value === value) ?? options[0]);
  const currentIndex = $derived(
    Math.max(0, options.findIndex((option) => option.value === value)),
  );

  function openMenu() {
    if (disabled) return;
    activeIndex = currentIndex;
    const rect = triggerEl?.getBoundingClientRect();
    const menuHeight = options.length * 38 + 14;
    placement =
      rect && window.innerHeight - rect.bottom < menuHeight + 12 && rect.top > menuHeight + 12
        ? 'top'
        : 'bottom';
    open = true;
  }

  function closeMenu() {
    open = false;
  }

  function choose(next: string) {
    value = next;
    onchange?.(next);
    open = false;
    triggerEl?.focus();
  }

  function handleTriggerKeydown(event: KeyboardEvent) {
    if (disabled) return;
    if (!open) {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        openMenu();
      }
      return;
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      activeIndex = (activeIndex + 1) % options.length;
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      activeIndex = (activeIndex - 1 + options.length) % options.length;
    } else if (event.key === 'Home') {
      event.preventDefault();
      activeIndex = 0;
    } else if (event.key === 'End') {
      event.preventDefault();
      activeIndex = options.length - 1;
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      const option = options[activeIndex];
      if (option) choose(option.value);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
    } else if (event.key === 'Tab') {
      closeMenu();
    }
  }

  function handlePointerDown(event: PointerEvent) {
    if (!open) return;
    const target = event.target as Node | null;
    if (target && rootEl?.contains(target)) return;
    closeMenu();
  }
</script>

<svelte:window onpointerdown={handlePointerDown} />

<div class="open-with" bind:this={rootEl}>
  <button
    type="button"
    class={['trigger', open && 'open']}
    bind:this={triggerEl}
    {disabled}
    aria-haspopup="listbox"
    aria-expanded={open}
    onclick={() => (open ? closeMenu() : openMenu())}
    onkeydown={handleTriggerKeydown}
  >
    <span class="trigger-icon"><BrowserIcon name={current?.icon ?? 'default'} size={16} /></span>
    <span class="trigger-label">{current?.label ?? ''}</span>
    <span class={['chevron', open && 'open']} aria-hidden="true"></span>
  </button>
  {#if open}
    <div class={['menu', placement === 'top' && 'top']} role="listbox" aria-label={label || undefined}>
      {#each options as option, index (option.value)}
        <button
          type="button"
          role="option"
          tabindex="-1"
          aria-selected={option.value === value}
          class={['option', index === activeIndex && 'active', option.value === value && 'selected']}
          onclick={() => choose(option.value)}
          onmouseenter={() => (activeIndex = index)}
        >
          <span class="option-icon"><BrowserIcon name={option.icon} size={18} /></span>
          <span class="option-label">{option.label}</span>
          {#if option.value === value}
            <span class="check" aria-hidden="true">✓</span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .open-with {
    position: relative;
    width: 100%;
  }

  .trigger {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 38px;
    padding: 0 12px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: default;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .trigger:hover:not(:disabled) {
    border-color: var(--kbd-border);
  }

  .trigger:focus-visible,
  .trigger.open {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .trigger:disabled {
    opacity: 0.5;
  }

  .trigger-icon {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
  }

  .trigger-label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chevron {
    flex: none;
    width: 7px;
    height: 7px;
    margin-right: 3px;
    border-right: 1.5px solid var(--fg-muted);
    border-bottom: 1.5px solid var(--fg-muted);
    transform: rotate(45deg);
    transition: transform 0.15s ease;
  }

  .chevron.open {
    transform: rotate(-135deg);
  }

  .menu {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 5px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: var(--bg-card);
    box-shadow:
      0 18px 42px -12px var(--shadow-color),
      0 2px 6px rgba(0, 0, 0, 0.06),
      inset 0 1px 0 var(--card-highlight);
  }

  .menu.top {
    top: auto;
    bottom: calc(100% + 6px);
  }

  .option {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 36px;
    padding: 0 9px;
    border: none;
    border-radius: 9px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: default;
    transition: background 0.1s ease;
  }

  .option.active {
    background: var(--hover-bg);
  }

  .option.selected,
  .option.selected.active {
    background: var(--accent-soft);
    font-weight: 500;
  }

  .option-icon {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
  }

  .option-label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .check {
    flex: none;
    font-size: 11px;
    font-weight: 600;
    color: var(--accent);
  }
</style>
