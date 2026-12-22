<script lang="ts">
  import Icon from './Icon.svelte';
  import type { IconName } from '../types';

  let { name, size = 16 }: { name: IconName; size?: number } = $props();

  const FILLED: IconName[] = [
    'sliders',
    'palette',
    'bolt',
    'clipboard',
    'sync',
    'info',
    'license',
  ];
  const useFilled = $derived(FILLED.includes(name));
</script>

{#if useFilled}
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="currentColor"
    aria-hidden="true"
  >
    {#if name === 'sliders'}
      <rect x="3" y="5.4" width="8.5" height="2.6" rx="1.3" />
      <circle cx="15.2" cy="6.7" r="2.8" />
      <rect x="12.5" y="16" width="8.5" height="2.6" rx="1.3" />
      <circle cx="8.8" cy="17.3" r="2.8" />
    {:else if name === 'palette'}
      <path
        fill-rule="evenodd"
        clip-rule="evenodd"
        d="M12 2.5c-5.2 0-9.5 4.1-9.5 9.3 0 5 3.9 9.3 8.8 9.3h1.2c1.4 0 2.1-1.7 1.3-2.7-.7-.9-.1-2.3 1.1-2.3H16c2.3 0 4.3-1.6 4.3-3.7 0-4.7-3.7-9.9-8.3-9.9zM6.4 7.6a1.6 1.6 0 1 1 3.2 0 1.6 1.6 0 1 1-3.2 0zm4.5-1.4a1.3 1.3 0 1 1 2.6 0 1.3 1.3 0 1 1-2.6 0zm4 1.9a1.3 1.3 0 1 1 2.6 0 1.3 1.3 0 1 1-2.6 0z"
      />
    {:else if name === 'bolt'}
      <path d="M13.2 2.4 4.6 13.1c-.4.5 0 1.2.6 1.2h4.7l-1 6.9c-.1.7.8 1.1 1.2.5l8.6-10.7c.4-.5 0-1.2-.6-1.2h-4.7l1-6.9c.1-.7-.8-1.1-1.2-.5z" />
    {:else if name === 'clipboard'}
      <path
        fill-rule="evenodd"
        clip-rule="evenodd"
        d="M5 5h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zm2.5 6v2h9v-2h-9zm0 4v2h6v-2h-6z"
      />
      <rect x="8.5" y="2.5" width="7" height="4" rx="1.5" />
    {:else if name === 'sync'}
      <path d="M12 3.5A8.5 8.5 0 0 0 4.6 7.8H2L6 13l4-5.2H7.6A6 6 0 0 1 18 9.1l2.1-.7A8.5 8.5 0 0 0 12 3.5z" />
      <path d="M12 20.5a8.5 8.5 0 0 0 7.4-4.3H22L18 11l-4 5.2h2.4A6 6 0 0 1 6 14.9l-2.1.7a8.5 8.5 0 0 0 8.1 4.9z" />
    {:else if name === 'info'}
      <path
        fill-rule="evenodd"
        clip-rule="evenodd"
        d="M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4.2a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM10.5 10.5h3V17h-3v-6.5z"
      />
    {:else if name === 'license'}
      <path
        fill-rule="evenodd"
        clip-rule="evenodd"
        d="M6 2h8l6 6v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zm8 1.5V8h4.5L14 3.5zM7.5 11v2h9v-2h-9zm0 4v2h6v-2h-6z"
      />
    {/if}
  </svg>
{:else}
  <Icon name={name} {size} />
{/if}
