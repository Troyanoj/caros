<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { page } from "$app/stores";

  function reload(): void {
    window.location.href = "/";
  }
</script>

<div class="error-page">
  <div class="error-card">
    <div class="error-icon"><Icon name="alert-triangle" size={30} /></div>
    <h1>Algo no ha ido bien</h1>
    <p>
      CarOS no pudo mostrar esta pantalla
      {#if $page.status}
        (código {$page.status})
      {/if}.
    </p>
    {#if $page.error?.message}
      <pre>{$page.error.message}</pre>
    {/if}
    <button class="btn btn-primary" onclick={reload}>
      <Icon name="refresh" size={18} /> Volver a empezar
    </button>
  </div>
</div>

<style>
  .error-page {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 24px;
    background: #05070c;
    color: #f4f8fd;
  }

  .error-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
    max-width: 480px;
    padding: 28px;
    border-radius: 26px;
    background: #0c131e;
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .error-icon {
    display: grid;
    place-items: center;
    width: 58px;
    height: 58px;
    border-radius: 18px;
    background: rgba(251, 113, 133, 0.12);
    color: #fb7185;
  }

  h1 {
    margin: 0;
    font-size: 1.4rem;
  }

  p {
    margin: 0;
    color: #a8b6ca;
    line-height: 1.5;
  }

  pre {
    width: 100%;
    padding: 12px;
    border-radius: 12px;
    background: #05080e;
    color: #9fb3c8;
    font-size: 0.72rem;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
