<script lang="ts">
  let {
    checked = false,
    onchange,
    disabled = false,
    label = '',
  }: {
    checked?: boolean;
    onchange?: (next: boolean) => void;
    disabled?: boolean;
    label?: string;
  } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label || undefined}
  class={['switch', checked && 'on']}
  {disabled}
  onclick={() => onchange?.(!checked)}
>
  <span class="knob"></span>
</button>

<style>
  .switch {
    position: relative;
    flex: none;
    width: 34px;
    height: 20px;
    padding: 0;
    border: none;
    border-radius: 999px;
    background: var(--kbd-border);
    cursor: default;
    transition: background 0.15s ease;
  }

  .switch.on {
    background: var(--accent);
  }

  .switch:disabled {
    opacity: 0.5;
  }

  .knob {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
    transition: transform 0.15s ease;
  }

  .switch.on .knob {
    transform: translateX(14px);
  }
</style>
