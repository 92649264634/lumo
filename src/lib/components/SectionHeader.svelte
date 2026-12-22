<script lang="ts">
  let { title }: { title: string } = $props();
</script>

<div class="section-header">{title}</div>

<style>
  .section-header {
    height: 22px;
    margin-top: 2px;
    padding: 0 14px;
    display: flex;
    align-items: center;
    color: var(--fg-subtle);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    user-select: none;
  }
</style>
