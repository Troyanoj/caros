<script lang="ts">
  let {
    checked = false,
    label = "",
    onchange,
  }: {
    checked?: boolean;
    label?: string;
    onchange?: (value: boolean) => void;
  } = $props();
</script>

<button
  class="switch"
  class:on={checked}
  role="switch"
  aria-checked={checked}
  aria-label={label}
  onclick={() => onchange?.(!checked)}
>
  <span class="knob"></span>
</button>

<style>
  .switch {
    position: relative;
    width: 58px;
    height: 34px;
    min-width: 58px;
    border-radius: 999px;
    background: var(--surface-3);
    border: 1px solid var(--border);
    transition: background 0.18s ease, border-color 0.18s ease;
  }

  .switch.on {
    background: var(--accent);
    border-color: transparent;
  }

  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.25);
    transition: transform 0.18s cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .switch.on .knob {
    transform: translateX(24px);
  }
</style>
