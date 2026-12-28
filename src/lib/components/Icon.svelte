<script lang="ts">
  import type { IconName } from '../types';

  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.5"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === 'search'}
    <circle cx="11" cy="11" r="7" />
    <path d="m16.5 16.5 4.5 4.5" />
  {:else if name === 'link'}
    <path d="M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1.5 1.5" />
    <path d="M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1.5-1.5" />
  {:else if name === 'globe'}
    <circle cx="12" cy="12" r="9" />
    <ellipse cx="12" cy="12" rx="4" ry="9" />
    <path d="M3 12h18" />
  {:else if name === 'app'}
    <rect x="4" y="4" width="7" height="7" rx="1.5" />
    <rect x="13" y="4" width="7" height="7" rx="1.5" />
    <rect x="4" y="13" width="7" height="7" rx="1.5" />
    <rect x="13" y="13" width="7" height="7" rx="1.5" />
  {:else if name === 'folder'}
    <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
  {:else if name === 'terminal'}
    <rect x="3" y="4" width="18" height="16" rx="2" />
    <path d="m7 9 4 3-4 3" />
    <path d="M13 15h4" />
  {:else if name === 'json'}
    <path d="M8.25 2H7a2.5 2.5 0 0 0-2.5 2.5v4.375c0 1.25-1 2.5-2.5 3.125 1.5.625 2.5 1.875 2.5 3.125V19.5a2.5 2.5 0 0 0 2.5 2.5h1.25" />
    <path d="M15.75 2h1.25a2.5 2.5 0 0 1 2.5 2.5v4.375c0 1.25 1 2.5 2.5 3.125-1.5.625-2.5 1.875-2.5 3.125V19.5a2.5 2.5 0 0 1-2.5 2.5h-1.25" />
    <circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none" />
  {:else if name === 'yaml'}
    <circle cx="4.5" cy="6" r="1" fill="currentColor" stroke="none" />
    <path d="M8 6h11" />
    <circle cx="8.5" cy="12" r="1" fill="currentColor" stroke="none" />
    <path d="M12 12h7" />
    <circle cx="8.5" cy="18" r="1" fill="currentColor" stroke="none" />
    <path d="M12 18h5" />
  {:else if name === 'clipboard'}
    <rect x="5" y="5" width="14" height="16" rx="2" />
    <path d="M9 5V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v1" />
    <path d="M9 12h6M9 16h4" />
  {:else if name === 'snippet'}
    <path d="M7 3h7l4 4v14H7z" />
    <path d="M14 3v4h4" />
    <path d="M10 12h5M10 16h4" />
  {:else if name === 'image'}
    <rect x="3" y="4" width="18" height="16" rx="2" />
    <circle cx="8.5" cy="9.5" r="1.5" />
    <path d="m21 16-5-5-9 9" />
  {:else if name === 'bolt'}
    <path d="M13 3 5 13h6l-1 8 9-11h-6z" />
  {:else if name === 'copy'}
    <rect x="9" y="9" width="11" height="11" rx="2" />
    <path d="M5 15V6a2 2 0 0 1 2-2h9" />
  {:else if name === 'pin'}
    <path d="M12 17v5" />
    <path d="M9 3h6l-1 6 3 3v2H7v-2l3-3z" />
  {:else if name === 'edit'}
    <path d="M4 20h4L20 8l-4-4L4 16z" />
    <path d="m14 6 4 4" />
  {:else if name === 'trash'}
    <path d="M4 7h16" />
    <path d="M9 7V4h6v3" />
    <path d="M6 7l1 13h10l1-13" />
    <path d="M10 11v6M14 11v6" />
  {:else if name === 'sliders'}
    <path d="M4 7h10M18 7h2M4 17h2M10 17h10" />
    <circle cx="16" cy="7" r="2" />
    <circle cx="8" cy="17" r="2" />
  {:else if name === 'palette'}
    <path d="M12 3a9 9 0 1 0 0 18h1.4a1.8 1.8 0 0 0 1.4-2.9 1.8 1.8 0 0 1 1.4-2.9H18a3.8 3.8 0 0 0 3.8-3.8C21.8 6.4 17.4 3 12 3z" />
    <circle cx="8" cy="10" r="1" />
    <circle cx="12" cy="7.5" r="1" />
    <circle cx="16" cy="10" r="1" />
  {:else if name === 'info'}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 11v5" />
    <path d="M12 7.5v.01" />
  {:else if name === 'sync'}
    <path d="M20 12a8 8 0 0 1-14.2 4.9" />
    <path d="M4 12a8 8 0 0 1 14.2-4.9" />
    <path d="M18.5 3v4h-4" />
    <path d="M5.5 21v-4h4" />
    {:else if name === 'license'}
    <path d="M6 3h9l3 3v15H6z" />
    <path d="M9 10h6M9 14h6M9 18h4" />
  {:else if name === 'update'}
    <path d="M12 4v10" />
    <path d="m8 10 4 4 4-4" />
    <path d="M4 17v2a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-2" />
  {:else if name === 'arrowUp'}
    <path d="M12 19V5" />
    <path d="m5 12 7-7 7 7" />
  {:else if name === 'arrowDown'}
    <path d="M12 5v14" />
    <path d="m19 12-7 7-7-7" />
  {:else if name === 'star'}
    <path d="m12 3 2.7 5.7 6.3.9-4.6 4.4 1.1 6.2L12 17.3 6.5 20.2l1.1-6.2L3 9.6l6.3-.9z" />
  {:else if name === 'starFilled'}
    <path fill="currentColor" d="m12 3 2.7 5.7 6.3.9-4.6 4.4 1.1 6.2L12 17.3 6.5 20.2l1.1-6.2L3 9.6l6.3-.9z" />
  {:else if name === 'more'}
    <circle cx="5" cy="12" r="1" fill="currentColor" />
    <circle cx="12" cy="12" r="1" fill="currentColor" />
    <circle cx="19" cy="12" r="1" fill="currentColor" />
{/if}
</svg>
