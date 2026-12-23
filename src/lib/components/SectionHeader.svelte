<script lang="ts">
  let { title }: { title: string } = $props();
</script>

<div class="section-header">
  <span class="beam" aria-hidden="true"></span>
  <span class="label">{title}</span>
  <span class="rule" aria-hidden="true"></span>
</div>

<style>
  .section-header {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 24px;
    padding: 0 18px;
    color: var(--fg-subtle);
    font-size: 10.5px;
    font-weight: 650;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    user-select: none;
  }

  .beam {
    flex: none;
    width: 10px;
    height: 2px;
    border-radius: 2px;
    background: linear-gradient(90deg, var(--accent), transparent);
  }

  .label {
    flex: none;
  }

  .rule {
    flex: 1;
    height: 1px;
    background: linear-gradient(90deg, var(--separator), transparent 80%);
  }
</style>
