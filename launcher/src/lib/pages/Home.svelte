<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import FluentIcon from '../FluentIcon.svelte';
  import SkinFigure from '../components/SkinFigure.svelte';
  import { app, desktop, installMinecraftInstance, launchMinecraftInstance, selectInstance, signOut, type Instance } from '../state.svelte';

  const instance = $derived(app.instances.find((item) => item.id === app.selectedInstanceId) ?? app.instances[0]);
  const busy = $derived(!!instance && (app.installingInstanceId === instance.id || app.launchingInstanceId === instance.id));

  let skin = $state('');
  $effect(() => {
    try {
      skin = localStorage.getItem('cinder.profile.skinData') || localStorage.getItem('cinder.profile.skinPreview') || '';
    } catch {
      skin = '';
    }
  });

  const installed = (item: Instance) => app.installedInstanceIds.includes(item.id);
  const loader = (item: Instance) => (item.loader?.type === 'fabric' ? 'Fabric' : 'Vanilla');

  const about = $derived(
    !instance
      ? 'Pick a version to create your first instance. Cinder downloads the game and Java for you.'
      : instance.loader?.type === 'fabric'
        ? `${instance.name} runs Minecraft ${instance.mc_version} with the Fabric mod loader. Add mods from Modrinth on its Configure page.`
        : `${instance.name} runs Minecraft ${instance.mc_version} without mods.`
  );

  function play() {
    if (!instance) app.page = 'versions';
    else void launchMinecraftInstance(instance.id);
  }

  function configure(id: string) {
    selectInstance(id);
    app.page = 'instance';
  }

  function open(url: string) {
    if (desktop) openUrl(url);
    else window.open(url, '_blank', 'noreferrer');
  }

  // Each card shows a different part of the artwork.
  const crop = (index: number) => `${[80, 15, 50, 35, 95][index % 5]}% ${[50, 70, 20, 90, 40][index % 5]}%`;
</script>

<div class="home">
  <div class="links">
    <button type="button" class="chip" onclick={() => open('https://yazoniplay.github.io/Cinder-Client/')}><FluentIcon name="globe" size={14} /> Website</button>
    <button type="button" class="chip" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}><FluentIcon name="code" size={14} /> GitHub</button>
  </div>

  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

  <div class="top">
    <section class="hero">
      <div class="art" aria-hidden="true"></div>
      <div class="hero-copy">
        <h1>Minecraft {instance?.mc_version ?? '1.21.4'}</h1>
        <span class="tag">{instance ? loader(instance) : 'Java Edition'}</span>
        <p>{about}</p>
        <div class="actions">
          <button type="button" class="launch" disabled={busy} onclick={play}>
            <b>{!instance ? 'Choose a version' : busy ? 'Preparing…' : `Launch ${instance.mc_version}`}</b>
            <small>
              {#if !instance}Nothing installed yet
              {:else if busy}Downloading and starting
              {:else if app.lastLaunchPid}Minecraft started
              {:else if installed(instance)}Ready to launch
              {:else}Downloads on first launch{/if}
            </small>
          </button>
          {#if instance}
            <button type="button" class="square" disabled={busy} title="Repair files" aria-label="Repair files" onclick={() => installMinecraftInstance(instance.id)}><FluentIcon name="download" size={18} /></button>
            <button type="button" class="square" title="Configure" aria-label="Configure" onclick={() => configure(instance.id)}><FluentIcon name="sliders" size={18} /></button>
          {/if}
        </div>
      </div>
    </section>

    <aside class="player">
      <div class="figure">
        {#if skin}<SkinFigure {skin} height={150} />{:else}<FluentIcon name="person" size={88} />{/if}
      </div>
      <div class="card">
        <strong>{app.account?.name}</strong>
        <button type="button" class="btn accent" onclick={() => (app.page = 'account')}>Manage account</button>
        <button type="button" class="btn" onclick={() => (app.page = 'account')}>{skin ? 'Change skin' : 'Add your skin'}</button>
        <button type="button" class="link" onclick={signOut}>Log out</button>
      </div>
    </aside>
  </div>

  <section class="strip" aria-label="Your instances">
    {#each app.instances as item, index (item.id)}
      <button type="button" class={['tile', item.id === instance?.id && 'selected']} aria-pressed={item.id === instance?.id} onclick={() => selectInstance(item.id)}>
        <span class="cover" style:background-position={crop(index)}><b>{item.mc_version}</b></span>
        <span class="caption"><strong>{item.name}</strong><small>{loader(item)}</small></span>
      </button>
    {/each}
    <button type="button" class="tile" onclick={() => (app.page = 'versions')}>
      <span class="cover empty"><FluentIcon name="plus" size={28} /></span>
      <span class="caption"><strong>Add a version</strong><small>1.8 and newer</small></span>
    </button>
  </section>
</div>

<style>
  .home { display: flex; flex: 1; min-height: 0; flex-direction: column; gap: 14px; }
  /* The links share the header row with the account button. */
  .links { position: absolute; top: 20px; left: 100px; display: flex; gap: 8px; }
  .chip { display: flex; height: 32px; align-items: center; gap: 7px; padding: 0 12px; border: 1px solid var(--line); border-radius: 8px !important; background: var(--surface); color: var(--text-dim); font-size: 12px; font-weight: 700; cursor: pointer; }
  .chip:hover { color: var(--text); }

  .top { display: grid; flex: 1; min-height: 290px; grid-template-columns: minmax(0, 1fr) 220px; gap: 14px; }
  .hero { position: relative; display: flex; overflow: hidden; align-items: center; border: 1px solid var(--line); border-radius: 14px; }
  .art { position: absolute; inset: 0; background: url('/background.jpg') right center / cover; }
  .hero::after { content: ''; position: absolute; inset: 0; background: linear-gradient(90deg, rgb(10 9 10 / 0.94) 0%, rgb(10 9 10 / 0.75) 40%, transparent 72%); }
  .hero-copy { position: relative; z-index: 1; display: flex; width: min(400px, 68%); flex-direction: column; align-items: flex-start; padding: 26px; }
  h1 { margin: 0 0 8px; font-size: 34px; font-weight: 800; line-height: 1.15; letter-spacing: -0.02em; }
  .tag { padding: 2px 14px; border-radius: 999px; background: rgb(255 106 31 / 0.22); color: #ffc29e; font-size: 12px; font-weight: 700; }
  .hero p { margin: 12px 0 18px; color: #d8d4d2; font-size: 13px; line-height: 1.6; }
  .actions { display: flex; gap: 8px; }
  .launch { display: flex; min-width: 200px; flex-direction: column; align-items: center; justify-content: center; padding: 8px 20px; border: 0; border-radius: 8px !important; background: var(--ember); color: #1d0f07; line-height: 1.25; cursor: pointer; }
  .launch:hover:not(:disabled) { background: #ff7f3d; }
  .launch:disabled { opacity: 0.6; cursor: wait; }
  .launch b { font-size: 16px; font-weight: 800; }
  .launch small { font-size: 11px; font-weight: 700; }
  .square { display: grid; width: 48px; place-items: center; border: 0; border-radius: 8px !important; background: rgb(20 18 19 / 0.85); color: var(--text); cursor: pointer; }
  .square:hover:not(:disabled) { background: var(--raised); }

  .player { display: flex; min-height: 0; flex-direction: column; justify-content: flex-end; }
  /* The figure overlaps the card, so it looks like the player is standing behind it. */
  .figure { position: relative; z-index: 1; display: flex; justify-content: center; margin-bottom: -18px; color: #4b4e55; }
  .card { display: flex; flex-direction: column; align-items: stretch; gap: 8px; padding: 26px 16px 12px; border: 1px solid var(--line); border-top: 3px solid var(--ember); border-radius: 14px; background: var(--surface); }
  .card strong { overflow: hidden; font-size: 16px; text-align: center; text-overflow: ellipsis; white-space: nowrap; }
  .card .btn { min-height: 32px; border-radius: 8px !important; }
  .btn.accent { background: rgb(255 106 31 / 0.18); color: #ffb184; }

  .strip { display: flex; flex: none; gap: 12px; overflow-x: auto; padding: 12px; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); }
  .tile { display: flex; width: 190px; flex: none; flex-direction: column; overflow: hidden; padding: 0; border: 1px solid transparent; border-radius: 10px !important; background: var(--raised); text-align: left; cursor: pointer; }
  .tile.selected { border-color: var(--ember); }
  .cover { display: grid; height: 70px; place-items: center; background-image: linear-gradient(rgb(10 9 10 / 0.45), rgb(10 9 10 / 0.45)), url('/background.jpg'); background-size: 250%; }
  .cover b { font-size: 22px; font-weight: 800; }
  .cover.empty { background: #17181b; color: var(--text-dim); }
  .caption { display: flex; min-width: 0; flex-direction: column; padding: 8px 12px 10px; }
  .caption strong { overflow: hidden; font-size: 13px; text-overflow: ellipsis; white-space: nowrap; }
  .caption small { color: var(--text-dim); font-size: 12px; }
  :global(:root[data-background='false']) .art { display: none; }
</style>
