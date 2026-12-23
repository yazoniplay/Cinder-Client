<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import SkinFigure from '../components/SkinFigure.svelte';
  import { app, launchMinecraftInstance, selectInstance, type Instance } from '../state.svelte';

  const instance = $derived(app.instances.find((item) => item.id === app.selectedInstanceId) ?? app.instances[0]);
  // Show three tiles, and always include the selected one.
  const tiles = $derived.by(() => {
    const first = app.instances.slice(0, 3);
    return !instance || first.includes(instance) ? first : [...first.slice(0, 2), instance];
  });
  const busy = $derived(!!instance && (app.installingInstanceId === instance.id || app.launchingInstanceId === instance.id));

  let skin = $state('');
  $effect(() => {
    try {
      skin = localStorage.getItem('cinder.profile.skinData') || localStorage.getItem('cinder.profile.skinPreview') || '';
    } catch {
      skin = '';
    }
  });

  const describe = (item: Instance) => `Minecraft ${item.mc_version}, ${item.loader?.type === 'fabric' ? 'Fabric' : 'Vanilla'}`;
  const installed = (item: Instance) => app.installedInstanceIds.includes(item.id);

  const primary = $derived(
    !instance ? 'Create an instance' : !app.account ? 'Sign in to play' : busy ? 'Preparing…' : 'Play'
  );

  function play() {
    if (!instance) app.page = 'instances';
    else if (!app.account) app.page = 'account';
    else void launchMinecraftInstance(instance.id);
  }

  function configure() {
    if (!instance) return;
    selectInstance(instance.id);
    app.page = 'instance';
  }
</script>

<div class="home">
  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

  <div class="top">
    <section class="hero panel">
      <div class="art" aria-hidden="true"></div>
      <div class="hero-copy">
        <h1>{instance?.name ?? 'Minecraft 1.21.4'}</h1>
        <p>
          {#if !instance}Create an instance to start playing.
          {:else if busy}Downloading missing files and starting the game.
          {:else if app.lastLaunchPid}Minecraft started.
          {:else}{describe(instance)}{installed(instance) ? '' : '. Files download on first play.'}{/if}
        </p>
        <div class="actions">
          <button type="button" class="btn primary large" disabled={busy} onclick={play}>
            {#if instance && app.account}<FluentIcon name="play" size={16} />{/if}
            {primary}
          </button>
          {#if instance}
            <button type="button" class="btn large" onclick={configure}>
              <FluentIcon name="sliders" size={16} /> Configure
            </button>
          {/if}
        </div>
      </div>
    </section>

    <aside class="player panel">
      <div class="figure">
        {#if skin}
          <SkinFigure {skin} />
        {:else}
          <FluentIcon name="person" size={72} />
        {/if}
      </div>
      <strong>{app.account?.name ?? 'No player yet'}</strong>
      <button type="button" class="link" onclick={() => (app.page = 'account')}>
        {!app.account ? 'Sign in' : skin ? 'Change skin' : 'Add your skin'}
      </button>
    </aside>
  </div>

  <section>
    <div class="list-head">
      <h2 class="section-title">Instances</h2>
      <button type="button" class="link" onclick={() => (app.page = 'instances')}>See all</button>
    </div>
    <div class="tiles">
      {#each tiles as item (item.id)}
        <button type="button" class={["tile", item.id === instance?.id && "selected"]} aria-pressed={item.id === instance?.id} onclick={() => selectInstance(item.id)}>
          <FluentIcon name={item.loader?.type === 'fabric' ? 'puzzle' : 'box'} size={20} />
          <span><strong>{item.name}</strong><small>{describe(item)}</small></span>
        </button>
      {:else}
        <button type="button" class="tile" onclick={() => (app.page = 'instances')}>
          <FluentIcon name="plus" size={20} />
          <span><strong>New instance</strong><small>Vanilla or Fabric</small></span>
        </button>
      {/each}
    </div>
  </section>
</div>

<style>
  .home { display: flex; flex: 1; min-height: 0; flex-direction: column; gap: 18px; }
  .top { display: grid; flex: 1; min-height: 300px; grid-template-columns: minmax(0, 1fr) 210px; gap: 14px; }
  .hero { position: relative; display: flex; overflow: hidden; align-items: flex-end; }
  .art { position: absolute; inset: 0; background: url('/background.jpg') right center / cover; }
  /* Darkens only the corner behind the text, so the artwork stays clear. */
  .hero::after { content: ''; position: absolute; inset: 0; background: linear-gradient(30deg, rgb(10 9 10 / 0.94) 20%, rgb(10 9 10 / 0.55) 42%, transparent 65%); }
  .hero-copy { position: relative; z-index: 1; min-width: 0; padding: 28px; }
  h1 { margin: 0 0 4px; overflow: hidden; font-size: 38px; font-weight: 800; line-height: 1.15; letter-spacing: -0.025em; text-overflow: ellipsis; white-space: nowrap; }
  .hero p { margin: 0 0 20px; color: #d8d4d2; font-size: 14px; }
  .actions { display: flex; gap: 10px; }
  .hero .actions .btn:not(.primary) { background: rgb(20 18 19 / 0.82); }

  .player { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 20px 14px; }
  .player strong { max-width: 100%; overflow: hidden; font-size: 15px; text-overflow: ellipsis; white-space: nowrap; }
  .figure { display: grid; flex: 1; place-items: center; color: #4b4e55; }

  .list-head { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 10px; }
  .tiles { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
  .tile { display: flex; min-width: 0; align-items: center; gap: 14px; padding: 14px 16px; border: 1px solid transparent; border-radius: 12px !important; background: var(--surface); color: var(--text-dim); text-align: left; cursor: pointer; }
  .tile:hover { background: var(--raised); }
  .tile.selected { border-color: var(--ember); color: var(--ember); }
  .tile span { display: flex; min-width: 0; flex-direction: column; }
  .tile strong { overflow: hidden; color: var(--text); font-size: 14px; text-overflow: ellipsis; white-space: nowrap; }
  .tile small { color: var(--text-dim); font-size: 12px; }
</style>
