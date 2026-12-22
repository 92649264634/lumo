<script module lang="ts">
  let seq = 0;
</script>

<script lang="ts">
  let { name, size = 16 }: { name: string; size?: number } = $props();

  const uid = ++seq;
  const edgeClip = `browser-edge-clip-${uid}`;
  const firefoxClip = `browser-firefox-clip-${uid}`;
</script>

<span class="browser-icon" style={`width:${size}px;height:${size}px`} aria-hidden="true">
  {#if name === 'edge'}
    <svg viewBox="0 0 24 24" width={size} height={size}>
      <defs>
        <clipPath id={edgeClip}><circle cx="12" cy="12" r="10" /></clipPath>
      </defs>
      <g clip-path={`url(#${edgeClip})`}>
        <rect width="24" height="24" fill="#0F7AD4" />
        <path d="M0 2h24v4.4C19.5 4.4 14.6 3.6 9.8 4.4 6.2 5 2.8 6.5 0 8.4z" fill="#39C0F0" />
        <path d="M0 13.2c3.1-3.7 7.2-5.6 11.7-5.6 5.4 0 9.7 2.6 12.3 7.2V24H0z" fill="#26BFA3" />
        <path
          d="M18.6 13.6H9.7c.4 1.9 2 3.2 4 3.2 1.4 0 2.6-.5 3.5-1.4l2.2 1.7c-1.4 1.6-3.4 2.5-5.7 2.5-4.1 0-7.3-2.9-7.3-7.1 0-4.1 3.2-7.1 7.2-7.1 3.9 0 6.8 2.7 6.8 6.7 0 .5-.1 1-.2 1.5zm-9-2.1h5.9c-.2-1.6-1.5-2.7-3-2.7-1.5 0-2.6 1.1-2.9 2.7z"
          fill="#fff"
        />
      </g>
    </svg>
  {:else if name === 'chrome'}
    <svg viewBox="0 0 24 24" width={size} height={size}>
      <path d="M12 12 3.34 7A10 10 0 0 1 20.66 7Z" fill="#EA4335" />
      <path d="M12 12 20.66 7A10 10 0 0 1 12 22Z" fill="#FBBC05" />
      <path d="M12 12 12 22A10 10 0 0 1 3.34 7Z" fill="#34A853" />
      <circle cx="12" cy="12" r="5.1" fill="#fff" />
      <circle cx="12" cy="12" r="3.9" fill="#4285F4" />
    </svg>
  {:else if name === 'firefox'}
    <svg viewBox="0 0 24 24" width={size} height={size}>
      <defs>
        <clipPath id={firefoxClip}><circle cx="12" cy="12" r="10" /></clipPath>
      </defs>
      <g clip-path={`url(#${firefoxClip})`}>
        <rect width="24" height="24" fill="#FF7A1A" />
        <path
          d="M1 10.2C2.7 5.5 6.9 2.1 12 2.1c4.4 0 8.2 2.2 10.2 5.6-2.4-1.4-5.2-1.9-8-1.3-3 .6-5.6 2.6-7 5.4 1.8-1.3 4.1-2 6.4-1.7 2.8.3 5.2 2.2 6.1 4.8-1.7-2-4.4-2.9-7-2.2-2.3.6-4 2.5-4.5 4.7-.5 2.3.3 4.5 1.6 6.2-1.7-.9-3.1-2.3-4-4.1-1.2-2.5-1.6-5.2-1.4-7.9.1-1.2.3-2.3.6-3.4z"
          fill="#FFC83D"
        />
        <circle cx="12.2" cy="12.5" r="4.1" fill="#4B2A8A" />
        <path d="M8.6 13.3c.8-2.4 2.9-4.1 5.5-4.3-2.3-.3-4.7.5-6.2 2.3-.5.6-.3 1.6.7 2z" fill="#6B44B8" />
      </g>
    </svg>
  {:else}
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      stroke-width="1.7"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <rect x="3" y="4.5" width="18" height="15" rx="3" />
      <path d="M3 9.2h18" />
      <circle cx="6.2" cy="6.9" r="0.55" fill="currentColor" stroke="none" />
      <circle cx="8.3" cy="6.9" r="0.55" fill="currentColor" stroke="none" />
    </svg>
  {/if}
</span>

<style>
  .browser-icon {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    color: var(--fg-muted);
  }

  .browser-icon svg {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
