<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import Minus from '@lucide/svelte/icons/minus';
  import X from '@lucide/svelte/icons/x';
  import Logo from './Logo.svelte';
  import { app, desktop, signIn } from './state.svelte';

  let name = $state('');
  const valid = $derived(/^[A-Za-z0-9_]{3,16}$/.test(name.trim()));

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (valid) signIn(name.trim());
  }
</script>

<div class="signin">
  <section class="side" data-tauri-drag-region>
    <form onsubmit={submit}>
      <Logo size={56} />
      <h1>CINDER</h1>
      <label for="player">Player name</label>
      <!-- svelte-ignore a11y_autofocus (the only field on the screen) -->
      <input id="player" class="field" bind:value={name} maxlength="16" autocomplete="off" spellcheck="false" autofocus placeholder="Letters, numbers and _" />
      <p class="hint">{name && !valid ? 'Use 3 to 16 letters, numbers or underscores.' : ''}</p>
      {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
      <button class="btn primary large" type="submit" disabled={!valid}>Play offline</button>
      <p class="muted">Offline play works in singleplayer and on servers with online mode off. Microsoft sign-in isn't available yet.</p>
    </form>
  </section>
  <div class="art" data-tauri-drag-region aria-hidden="true"></div>
  {#if desktop}
    <div class="window">
      <button type="button" aria-label="Minimise" onclick={() => getCurrentWindow().minimize()}><Minus size={16} /></button>
      <button type="button" aria-label="Close" onclick={() => getCurrentWindow().close()}><X size={16} /></button>
    </div>
  {/if}
</div>

<style>
  .signin { position: relative; display: grid; height: 100vh; grid-template-columns: minmax(340px, 42%) 1fr; }
  .side { display: grid; place-items: center; padding: 32px; overflow: auto; }
  form { display: flex; width: min(320px, 100%); flex-direction: column; align-items: stretch; gap: 8px; text-align: center; }
  form :global(img) { align-self: center; }
  h1 { margin: 4px 0 28px; font-size: 30px; font-weight: 800; letter-spacing: 0.32em; text-indent: 0.32em; }
  label { text-align: left; font-size: 13px; font-weight: 700; }
  .field { height: 44px; }
  .hint { min-height: 20px; margin: 0; color: #ffab97; font-size: 12px; text-align: left; }
  .btn.large { margin-bottom: 10px; border-radius: 10px !important; }
  .muted { font-size: 12px; }
  .art { background: url('/background.jpg') 72% center / cover; }
  .window { position: absolute; top: 8px; right: 10px; display: flex; gap: 2px; }
  .window button { display: grid; width: 34px; height: 28px; place-items: center; border: 0; border-radius: 6px !important; background: rgb(10 9 10 / 0.6); color: #fff; cursor: pointer; }
</style>
