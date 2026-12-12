<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import type { IconName } from "$lib/icons";

  const icons: Record<string, IconName> = {
    info: "info",
    success: "check-circle",
    warning: "alert-triangle",
    error: "alert-circle",
  };
</script>

<div class="toast-stack">
  {#each app.toasts as toast (toast.id)}
    <div class="toast {toast.kind}">
      <Icon name={icons[toast.kind]} size={20} />
      <span>{toast.message}</span>
      <button class="toast-close" onclick={() => app.dismissToast(toast.id)} aria-label="Cerrar">
        <Icon name="x" size={16} />
      </button>
    </div>
  {/each}
</div>
