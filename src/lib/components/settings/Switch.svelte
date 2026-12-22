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
    width: 38px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 999px;
    background: var(--switch-off);
    cursor: default;
    transition: background 0.16s ease;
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
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.22), 0 0 0 0.5px rgba(0, 0, 0, 0.04);
    transition: transform 0.16s cubic-bezier(0.3, 0.7, 0.4, 1);
  }

  .switch.on .knob {
    transform: translateX(16px);
  }
</style>
