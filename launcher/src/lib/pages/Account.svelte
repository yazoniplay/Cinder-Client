<script lang="ts">
  import { app, signIn, signOut } from '../state.svelte';
  import FluentIcon from '../FluentIcon.svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  let name = $state('');
  let skinUrl = $state('');
  let savedSkinUrl = $state('');
  let skinData = $state('');
  let skinCanvas: HTMLCanvasElement;
  let skinViewer: { dispose: () => void } | null = null;
  let skinBusy = $state(false);
  let skinError = $state('');
  let section = $state<'profile' | 'appearance' | 'security'>('profile');
  let appearanceSaved = $state(false);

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
      await invoke('save_player_skin', { pngBase64: dataUrl.slice(dataUrl.indexOf(',') + 1) });
      localStorage.setItem('cinder.profile.skinData', dataUrl);
      localStorage.removeItem('cinder.profile.skinPreview');
      skinData = dataUrl;
      savedSkinUrl = '';
      skinUrl = '';
      appearanceSaved = true;
    } catch (error) {
      skinError = error instanceof Error ? error.message : String(error);
    } finally {
      skinBusy = false;
      input.value = '';
    }
  }

  async function mountSkinViewer() {
    if (!skinCanvas || !skinData) return;
    try {
      // jsDelivr's ESM build is more reliable in the packaged Tauri WebView
      // than resolving the package through esm.sh at runtime.
      let skinview3d: any;
      try {
        skinview3d = await import(/* @vite-ignore */ 'https://cdn.jsdelivr.net/npm/skinview3d@3.4.1/+esm');
      } catch {
        skinview3d = await import(/* @vite-ignore */ 'https://esm.sh/skinview3d@3.4.1');
      }
      skinViewer?.dispose();
      const canvas = skinCanvas;
      const width = Math.max(220, Math.min(360, canvas.parentElement?.clientWidth ?? 260));
      const height = Math.max(220, Math.min(340, canvas.parentElement?.clientHeight ?? 280));
      const SkinViewer = skinview3d.SkinViewer ?? skinview3d.default?.SkinViewer;
      if (!SkinViewer) throw new Error('The 3D skin renderer did not load correctly.');
      const viewer = new SkinViewer({ canvas, width, height });
      viewer.controls.enableRotate = true;
      viewer.controls.enableZoom = false;
      viewer.animation = null;
      viewer.camera.position.set(28, 22, 42);
      viewer.camera.lookAt(0, 16, 0);
      await viewer.loadSkin(skinData);
      skinViewer = viewer;
      requestAnimationFrame(() => viewer.setSize(width, height));
    } catch (error) {
      skinError = error instanceof Error ? error.message : '3D preview could not load. Check your internet connection and reopen this page.';
    }
  }
  onMount(() => () => skinViewer?.dispose());

  $effect(() => {
    if ((section === 'appearance' || section === 'profile') && skinData) queueMicrotask(() => mountSkinViewer());
  });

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
      if (candidate) localStorage.setItem('cinder.profile.skinPreview', candidate);
      else localStorage.removeItem('cinder.profile.skinPreview');
      savedSkinUrl = candidate;
      appearanceSaved = true;
      app.error = '';
    } catch {
      app.error = 'Could not save appearance settings on this device.';
    }
  }

  function openSkinEditor() {
    openUrl('https://www.minecraft.net/msaprofile/mygames/editskin');
  }
</script>

<div class="account-page">
  <header class="page-head">
    <div><p class="eyebrow">PLAYER PROFILE</p><h1>Account</h1><p class="intro">Player details, skin and cape.</p></div>
    <div class="account-chip"><span class="avatar">{app.account?.name?.slice(0,1).toUpperCase() ?? '?'}</span><div><strong>{app.account?.name ?? 'Guest'}</strong><small>{app.account ? 'Offline profile' : 'Not signed in'}</small></div></div>
  </header>

  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

  <div class="dashboard">
    <aside class="profile-nav">
      <p class="nav-label">PROFILE</p>
      <button class:active={section === 'profile'} type="button" onclick={() => section = 'profile'}><FluentIcon name="person" size={15}/> Overview</button>
      <button class:active={section === 'appearance'} type="button" onclick={() => section = 'appearance'}><FluentIcon name="image" size={15}/> Skin &amp; cape</button>
      <button class:active={section === 'security'} type="button" onclick={() => section = 'security'}><FluentIcon name="shield" size={15}/> Account settings</button>
      <div class="nav-rule"></div><p class="nav-label">SESSION</p>
      {#if app.account}<button type="button" class="signout" onclick={signOut}><FluentIcon name="signout" size={15}/> Sign out</button>{/if}
    </aside>

    {#if section === 'profile'}
      <section class="main-panel">
        <article class="panel account-info">
          <p class="panel-label">YOUR DETAILS</p><h2>Player information</h2><p class="muted">Details for the current player profile.</p>
          {#if app.account}
            <div class="detail-row"><span>Username</span><strong>{app.account.name}</strong></div>
            <div class="detail-row"><span>UUID</span><strong class="uuid">{app.account.uuid}</strong></div>
            <div class="detail-row"><span>Account type</span><strong>Offline profile</strong></div>
          {:else}
            <form class="signin" onsubmit={submit}><label for="username">Choose a player name</label><input id="username" bind:value={name} maxlength="16" minlength="3" placeholder="Minecraft username" required/><button class="primary" type="submit" disabled={name.trim().length < 3}>CREATE OFFLINE PROFILE</button></form>
            <p class="muted note">Offline profiles are for singleplayer and servers with online-mode disabled. Microsoft sign-in is not available yet.</p>
          {/if}
        </article>
        <article class="panel stats-panel">
          <p class="panel-label">LOCAL DATA</p><h2>Launcher statistics</h2><p class="muted">Current launcher data.</p>
          <div class="stat-grid"><div><strong>{app.instances.length}</strong><span>Instances</span></div><div><strong>{app.installedInstanceIds.length}</strong><span>Installed</span></div><div><strong>{app.mods.length}</strong><span>Mods loaded</span></div></div>
          <p class="muted note">Playtime and friend statistics are not tracked by Cinder yet.</p>
        </article>
      </section>
      <aside class="panel appearance-card">
        <p class="panel-label">APPEARANCE</p><h2>Skin &amp; cape</h2><p class="muted">Skin preview and cape information.</p>
        <div class="skin-preview">
          {#if skinData}<canvas bind:this={skinCanvas} aria-label="Interactive 3D Minecraft skin preview"></canvas>{:else if savedSkinUrl}<img src={savedSkinUrl} alt="Custom skin preview"/>{:else}<div class="skin-empty"><FluentIcon name="person" size={42}/><span>Upload a skin to preview</span></div>{/if}
        </div>
        <button type="button" class="outline" onclick={() => section = 'appearance'}>EDIT APPEARANCE</button>
        <div class="cape-note"><FluentIcon name="shield" size={15}/><span><strong>Cape management</strong><small>Requires a Microsoft-connected Minecraft account.</small></span></div>
      </aside>
    {:else if section === 'appearance'}
      <section class="wide-panel">
        <p class="panel-label">APPEARANCE</p><h2>Skin &amp; cape</h2><p class="muted">Change the preview shown in Cinder or open the Minecraft profile.</p>
        <div class="appearance-layout">
          <div class="large-skin">{#if skinData}<canvas bind:this={skinCanvas} aria-label="Interactive 3D Minecraft skin preview"></canvas>{:else if savedSkinUrl}<img src={savedSkinUrl} alt="Skin preview URL"/>{:else}<FluentIcon name="person" size={56}/>{/if}</div>
          <div class="appearance-form">
            <form onsubmit={saveAppearance}>
              <label for="skin-file">Minecraft skin PNG</label><input id="skin-file" type="file" accept="image/png,.png" onchange={uploadSkin} disabled={skinBusy}/><small>Upload a real 64×64 or legacy 64×32 Minecraft skin. Cinder saves the PNG locally and maps it onto a 3D player model.</small>
              <label for="skin-url">Or use a preview image URL</label><input id="skin-url" bind:value={skinUrl} placeholder="https://…/skin.png" spellcheck="false"/>
              <small>This changes the preview inside Cinder only. Offline accounts cannot upload a skin to Minecraft servers.</small>
              <div class="form-actions"><button class="primary" type="submit">SAVE PREVIEW</button><button class="outline" type="button" onclick={() => { skinUrl = ''; }}>RESET</button></div>
              {#if skinBusy}<p class="muted">Saving skin…</p>{/if}{#if skinError}<p class="error" role="alert">{skinError}</p>{/if}{#if appearanceSaved}<p class="success">Appearance saved.</p>{/if}
            </form>
            <div class="cape-box"><div class="cape-icon"><FluentIcon name="shield" size={20}/></div><div><strong>Capes</strong><p>Equipping an official cape requires a Microsoft account connected to Minecraft Java. Cinder's current offline login cannot change your in-game cape.</p><button class="text-button" type="button" onclick={openSkinEditor}>OPEN MINECRAFT PROFILE <FluentIcon name="arrow-up-right" size={13}/></button></div></div>
          </div>
        </div>
      </section>
    {:else}
      <section class="wide-panel">
        <p class="panel-label">ACCOUNT SETTINGS</p><h2>Account settings</h2><p class="muted">Manage the local player profile stored by Cinder.</p>
        {#if app.account}
          <div class="settings-row"><div><strong>Current profile</strong><small>{app.account.name} · Offline account</small></div><button class="outline" type="button" onclick={signOut}>SIGN OUT</button></div>
          <div class="settings-row"><div><strong>Change player name</strong><small>Create and switch to another offline player identity.</small></div><button class="outline" type="button" onclick={() => { section = 'profile'; name = ''; }}>CHANGE NAME</button></div>
        {:else}
          <p class="muted">No account is currently signed in.</p>
        {/if}
        <div class="settings-row"><div><strong>Microsoft authentication</strong><small>Not implemented yet. Offline profile is currently active.</small></div><span class="state-tag">NOT AVAILABLE</span></div>
      </section>
    {/if}
  </div>
</div>

<style>
  .account-page{display:flex;flex-direction:column;gap:18px;padding-bottom:24px}.page-head{display:flex;align-items:flex-end;justify-content:space-between;gap:16px}.eyebrow,.panel-label,.nav-label{margin:0 0 6px;color:var(--ember);font-size:9px;font-weight:900;letter-spacing:.15em}.page-head h1{margin:0;font-size:clamp(28px,4vw,36px);letter-spacing:-.045em}.intro,.muted{margin:5px 0 0;color:var(--text-dim);font-size:11px;line-height:1.55}.account-chip{display:flex;align-items:center;gap:9px;padding:8px 12px;border:1px solid var(--line);border-radius:12px;background:var(--panel)}.account-chip>div{display:flex;flex-direction:column;gap:3px}.account-chip strong{font-size:11px}.account-chip small{color:var(--text-dim);font-size:9px}.avatar{width:34px;height:34px;display:grid;place-items:center;border-radius:50%;background:rgb(255 106 31 / .16);color:#e9a17c;font-weight:900}.dashboard{display:grid;grid-template-columns:175px minmax(0,1fr) 250px;align-items:start;gap:11px}.profile-nav,.panel,.wide-panel{border:1px solid var(--line);border-radius:14px;background:var(--panel)}.profile-nav{display:flex;flex-direction:column;gap:4px;padding:15px 10px}.nav-label{padding:0 8px;margin-top:2px;color:var(--text-dim);font-size:8px}.profile-nav button{display:flex;align-items:center;gap:9px;padding:9px 8px;border:0;border-radius:8px;background:transparent;color:var(--text-dim);font:inherit;font-size:10px;text-align:left;cursor:pointer}.profile-nav button:hover,.profile-nav button.active{background:rgb(255 106 31 / .09);color:#e7a078}.nav-rule{height:1px;margin:9px 4px;background:var(--line)}.profile-nav .signout{color:#d58b76}.main-panel{display:flex;flex-direction:column;gap:10px;min-width:0}.panel{padding:16px;min-width:0}.panel h2,.wide-panel h2{margin:0;font-size:17px;letter-spacing:-.03em}.panel-label{margin-bottom:5px}.detail-row{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:12px 0;border-bottom:1px solid var(--line)}.detail-row:last-child{border-bottom:0}.detail-row span{color:var(--text-dim);font-size:10px}.detail-row strong{font-size:10px;text-align:right}.uuid{max-width:65%;overflow-wrap:anywhere}.stat-grid{display:grid;grid-template-columns:repeat(3,1fr);gap:8px;margin-top:17px}.stat-grid div{display:flex;flex-direction:column;gap:5px;padding:12px;border:1px solid var(--line);border-radius:10px;background:rgb(0 0 0 / .1)}.stat-grid strong{font-size:20px}.stat-grid span{color:var(--text-dim);font-size:9px}.note{margin-top:13px;font-size:9px}.appearance-card{display:flex;flex-direction:column;align-items:stretch}.skin-preview{height:190px;display:grid;place-items:center;margin:8px 0;overflow:hidden}.skin-preview canvas{display:block;width:100%;height:100%;max-width:100%;touch-action:pan-y}.skin-preview img{height:180px;max-width:100%;object-fit:contain;image-rendering:pixelated}.skin-empty{display:flex;flex-direction:column;align-items:center;gap:9px;color:var(--text-dim);font-size:10px}.outline,.primary{min-height:34px;padding:0 12px;border:1px solid var(--line);border-radius:8px;background:rgb(255 255 255 / .035);color:var(--text);font-size:9px;font-weight:900;letter-spacing:.05em;cursor:pointer}.primary{border-color:rgb(255 106 31 / .35);background:#a64b22;color:white}.primary:disabled{opacity:.45;cursor:not-allowed}.cape-note{display:flex;gap:9px;margin-top:14px;padding-top:12px;border-top:1px solid var(--line);color:var(--ember)}.cape-note span{display:flex;flex-direction:column;gap:4px}.cape-note strong{color:var(--text);font-size:9px}.cape-note small{color:var(--text-dim);font-size:8px;line-height:1.4}.wide-panel{grid-column:2 / -1;padding:20px}.appearance-layout{display:grid;grid-template-columns:200px minmax(0,1fr);gap:22px;margin-top:17px}.large-skin{min-height:260px;display:grid;place-items:center;border:1px solid var(--line);border-radius:12px;background:rgb(0 0 0 / .12);color:var(--text-dim)}.large-skin canvas{display:block;width:100%;height:100%;max-width:100%;touch-action:pan-y}.large-skin img{height:240px;max-width:100%;object-fit:contain;image-rendering:pixelated}.appearance-form{display:flex;flex-direction:column;gap:15px}.appearance-form form{display:flex;flex-direction:column;align-items:flex-start;gap:8px}.appearance-form label,.signin label{color:var(--text);font-size:10px;font-weight:700}.appearance-form input,.signin input{width:min(100%,440px);padding:10px 11px;border:1px solid var(--line);border-radius:8px;background:rgb(0 0 0 / .18);color:var(--text);font:inherit;font-size:11px}.appearance-form small{max-width:500px;color:var(--text-dim);font-size:9px;line-height:1.5}.form-actions{display:flex;gap:8px;margin-top:5px}.cape-box{display:flex;gap:12px;padding:14px;border:1px solid var(--line);border-radius:11px}.cape-icon{width:36px;height:36px;flex:none;display:grid;place-items:center;border-radius:9px;background:rgb(255 106 31 / .1);color:var(--ember)}.cape-box strong{font-size:11px}.cape-box p{margin:5px 0 9px;color:var(--text-dim);font-size:9px;line-height:1.6}.text-button{display:flex;align-items:center;gap:6px;border:0;background:transparent;color:#e7a078;font-size:8px;font-weight:900;cursor:pointer;padding:0}.success{margin:0;color:#9bc69e;font-size:9px}.signin{display:flex;flex-direction:column;align-items:flex-start;gap:9px;margin-top:16px}.settings-row{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:16px 0;border-bottom:1px solid var(--line)}.settings-row div{display:flex;flex-direction:column;gap:5px}.settings-row strong{font-size:11px}.settings-row small{color:var(--text-dim);font-size:9px}.state-tag{color:var(--text-dim);font-size:8px;font-weight:900;letter-spacing:.08em}.error{padding:10px 12px;border:1px solid rgb(218 92 65 / .3);border-radius:10px;color:#e58b77;background:rgb(218 92 65 / .08);font-size:11px}
  @media(max-width:1050px){.dashboard{grid-template-columns:155px minmax(0,1fr)}.appearance-card{grid-column:2;grid-row:2}.wide-panel{grid-column:2}}@media(max-width:680px){.dashboard{grid-template-columns:1fr}.profile-nav{display:grid;grid-template-columns:repeat(2,1fr)}.profile-nav .nav-label,.nav-rule{grid-column:1/-1}.appearance-card,.wide-panel{grid-column:1;grid-row:auto}.appearance-layout{grid-template-columns:1fr}.large-skin{min-height:190px}.page-head{align-items:flex-start;flex-direction:column}}
</style>
