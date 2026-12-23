<script lang="ts">
  import { app, desktop, signIn, signOut } from '../state.svelte';
  import SkinViewer3d from '../components/SkinViewer3d.svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { invoke } from '@tauri-apps/api/core';

  let name = $state('');
  let skinUrl = $state('');
  let savedSkinUrl = $state('');
  let skinData = $state('');
  let skinBusy = $state(false);
  let skinError = $state('');

  $effect(() => {
    try {
      savedSkinUrl = localStorage.getItem('cinder.profile.skinPreview') ?? '';
      skinUrl = savedSkinUrl;
      skinData = localStorage.getItem('cinder.profile.skinData') ?? '';
    } catch {}
  });


  async function uploadSkin(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    skinError = '';
    if (file.type !== 'image/png' || file.size > 1_500_000) {
      skinError = 'Choose a PNG skin file smaller than 1.5 MB.';
      input.value = '';
      return;
    }
    skinBusy = true;
    try {
      const dataUrl = await new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result));
        reader.onerror = () => reject(new Error('Could not read the selected PNG.'));
        reader.readAsDataURL(file);
      });
      const image = new Image();
      image.src = dataUrl;
      await image.decode();
      if (!((image.width === 64 && image.height === 64) || (image.width === 64 && image.height === 32))) {
        throw new Error('Minecraft skins must be 64×64 or legacy 64×32 PNG files.');
      }
      // The browser preview has no backend, so it only keeps the local copy.
      if (desktop) await invoke('save_player_skin', { pngBase64: dataUrl.slice(dataUrl.indexOf(',') + 1) });
      localStorage.setItem('cinder.profile.skinData', dataUrl);
      localStorage.removeItem('cinder.profile.skinPreview');
      skinData = dataUrl;
      savedSkinUrl = '';
      skinUrl = '';
    } catch (error) {
      skinError = error instanceof Error ? error.message : String(error);
    } finally {
      skinBusy = false;
      input.value = '';
    }
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    signIn(name.trim());
  }

  function saveAppearance(event: SubmitEvent) {
    event.preventDefault();
    const candidate = skinUrl.trim();
    if (candidate && !/^https:\/\//i.test(candidate)) {
      app.error = 'Skin preview URL must start with https://';
      return;
    }
    try {
      if (candidate) {
        // The web address replaces any uploaded file.
        localStorage.setItem('cinder.profile.skinPreview', candidate);
        localStorage.removeItem('cinder.profile.skinData');
        skinData = '';
      } else localStorage.removeItem('cinder.profile.skinPreview');
      savedSkinUrl = candidate;
      app.error = '';
    } catch {
      app.error = 'Could not save appearance settings on this device.';
    }
  }

  function openSkinEditor() {
    openUrl('https://www.minecraft.net/msaprofile/mygames/editskin');
  }
</script>

<div class="page">
  <h1 class="page-title">Account</h1>
  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

  <div class="columns">
    <div class="stack">
      {#if app.account}
        <div class="panel rows">
          <div class="row"><small>Player name</small><strong>{app.account.name}</strong></div>
          <div class="row"><small>UUID</small><strong class="uuid">{app.account.uuid}</strong></div>
          <div class="row">
            <div><strong>Offline account</strong><small>Works in singleplayer and on servers with online mode off.</small></div>
            <button class="btn" type="button" onclick={signOut}>Sign out</button>
          </div>
        </div>
      {:else}
        <form class="panel signin" onsubmit={submit}>
          <label for="username">Player name</label>
          <div class="line">
            <input id="username" class="field grow" bind:value={name} maxlength="16" minlength="3" placeholder="3 to 16 characters" required />
            <button class="btn primary" type="submit" disabled={name.trim().length < 3}>Sign in</button>
          </div>
          <p class="muted">This is an offline account, for singleplayer and servers with online mode off. Microsoft sign-in isn't available yet.</p>
        </form>
      {/if}

      <p class="muted">Capes need a Microsoft account that owns Minecraft. <button class="link" type="button" onclick={openSkinEditor}>Open your Minecraft profile</button></p>
    </div>

    <section class="panel skin">
      {#if skinData || savedSkinUrl}
        {#key skinData || savedSkinUrl}
          <SkinViewer3d skin={skinData || savedSkinUrl} />
        {/key}
      {:else}
        <p class="muted empty">No skin yet.</p>
      {/if}

      <label class="btn">
        {skinBusy ? 'Saving…' : skinData || savedSkinUrl ? 'Change skin' : 'Choose skin file'}
        <input class="file" type="file" accept="image/png,.png" onchange={uploadSkin} disabled={skinBusy} />
      </label>
      <p class="muted note">A 64×64 or 64×32 PNG. Offline accounts see it in the launcher only, not in game.</p>
      {#if skinError}<p class="error" role="alert">{skinError}</p>{/if}

      <details>
        <summary>Preview from a web address</summary>
        <form class="line" onsubmit={saveAppearance}>
          <input class="field grow" bind:value={skinUrl} placeholder="https://…" aria-label="Skin image address" spellcheck="false" />
          <button class="btn" type="submit">Save</button>
        </form>
      </details>
    </section>
  </div>
</div>

<style>
  .page { display: flex; flex-direction: column; gap: 14px; }
  .columns { display: grid; grid-template-columns: minmax(0, 1fr) 280px; align-items: start; gap: 14px; }
  .stack { display: flex; flex-direction: column; gap: 14px; }
  .uuid { font-size: 12px !important; overflow-wrap: anywhere; text-align: right; user-select: all; }
  .signin { display: flex; flex-direction: column; gap: 10px; padding: 18px; }
  .signin label { font-size: 13px; font-weight: 700; }
  .line { display: flex; gap: 8px; }
  .grow { flex: 1; min-width: 0; }
  .skin { display: flex; flex-direction: column; align-items: center; gap: 10px; padding: 16px; text-align: center; }
  .empty { display: grid; height: 200px; place-items: center; }
  .note { font-size: 12px; }
  .file { position: absolute; width: 1px; height: 1px; opacity: 0; }
  label.btn { position: relative; }
  label.btn:focus-within { outline: 2px solid var(--ember); outline-offset: 3px; }
  details { align-self: stretch; color: var(--text-dim); font-size: 12px; }
  summary { cursor: pointer; }
  details form { margin-top: 8px; }
</style>
