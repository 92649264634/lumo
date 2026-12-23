<script lang="ts">
  let { size = 24 }: { size?: number } = $props();
</script>

<svg
  class="brand-mark"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  aria-hidden="true"
>
  <circle
    cx="12"
    cy="12"
    r="8.6"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-dasharray="36 18"
    transform="rotate(-52 12 12)"
    opacity="0.85"
  />
  <path
    d="M12 5.6c.55 3.5 2.9 5.85 6.4 6.4-3.5.55-5.85 2.9-6.4 6.4-.55-3.5-2.9-5.85-6.4-6.4 3.5-.55 5.85-2.9 6.4-6.4z"
    fill="currentColor"
  />
</svg>

<style>
  .brand-mark {
    display: block;
    flex: none;
  }
</style>
