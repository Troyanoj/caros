<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { app } from "$lib/stores/app.svelte";
</script>

<div class="boot-screen">
  <div class="brand">
    <div class="brand-mark">
      <Icon name="navigation" size={34} stroke={1.6} />
    </div>
    <div>
      <div class="brand-name">CarOS</div>
      <div class="brand-tag">Tu coche, conectado</div>
    </div>
  </div>

  {#if app.bootError}
    <p class="boot-error">{app.bootError}</p>
  {:else}
    <div class="boot-loader">
      <span></span>
      <p>Preparando el sistema…</p>
    </div>
  {/if}
</div>

<style>
  .boot-screen {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 26px;
    background:
      radial-gradient(circle at 50% 28%, rgba(76, 201, 240, 0.12), transparent 38%),
      #05070c;
    color: #f4f8fd;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 18px;
  }

  .brand-mark {
    display: grid;
    place-items: center;
    width: 78px;
    height: 78px;
    border-radius: 26px;
    background: linear-gradient(150deg, #5ad8ff, #2278f0);
    color: white;
    box-shadow: 0 20px 50px rgba(34, 120, 240, 0.36);
  }

  .brand-name {
    font-size: 2.4rem;
    line-height: 1;
    font-weight: 800;
    letter-spacing: -0.04em;
  }

  .brand-tag {
    margin-top: 6px;
    color: #8fa2ba;
    font-size: 0.9rem;
    font-weight: 550;
  }

  .boot-loader {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 14px;
    color: #8fa2ba;
    font-size: 0.88rem;
  }

  .boot-loader span {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 3px solid rgba(255, 255, 255, 0.12);
    border-top-color: #4cc9f0;
    animation: spin 0.8s linear infinite;
  }

  .boot-error {
    max-width: 480px;
    color: #fbbf24;
    text-align: center;
    line-height: 1.5;
  }
</style>
