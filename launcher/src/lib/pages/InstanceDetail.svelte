<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { untrack } from 'svelte';
  import { app, deleteInstance, duplicateInstance, installMinecraftInstance, launchMinecraftInstance, loadInstanceMods, removeInstanceMod, renameInstance, searchInstanceMods, installModrinthMod, setInstanceModEnabled } from '../state.svelte';

  let tab = $state<'mods' | 'settings'>('mods');
  let editName = $state('');
  let query = $state('');
  let confirmingDelete = $state(false);

  const instance = $derived(app.instances.find((item) => item.id === app.selectedInstanceId));
  const installed = $derived(instance ? app.installedInstanceIds.includes(instance.id) : false);
  const isFabric = $derived(instance?.loader?.type === 'fabric');

  const busy = $derived(!!instance && (app.launchingInstanceId === instance.id || app.installingInstanceId === instance.id));

  function play() {
    if (!instance) return;
    if (!app.account) app.page = 'account';
    else launchMinecraftInstance(instance.id);
  }

  function back() {
    app.error = '';
    app.page = 'instances';
  }

  $effect(() => {
    const id = instance?.id;
    if (!id) return;
    untrack(() => {
      editName = instance.name;
      app.modSearchResults = [];
      app.mods = [];
      loadInstanceMods(id);
    });
  });

  function saveName(event: SubmitEvent) {
    event.preventDefault();
    if (instance && editName.trim()) renameInstance(instance.id, editName.trim());
  }

  function search(event: SubmitEvent) {
    event.preventDefault();
    if (instance && query.trim()) searchInstanceMods(query.trim(), instance.mc_version);
  }

  function remove() {
    if (!instance) return;
    deleteInstance(instance.id);
    app.page = 'instances';
  }
</script>

{#if instance}
  <div class="page">
    <button class="link back" type="button" onclick={back}>Back to instances</button>

    <header>
      <div class="identity">
        <h1 class="page-title">{instance.name}</h1>
        <p class="muted">Minecraft {instance.mc_version}, {isFabric ? `Fabric ${instance.loader?.version ?? ''}` : 'Vanilla'}. {installed ? 'Installed.' : 'Not downloaded yet.'}</p>
      </div>
      <button class="btn primary large" type="button" disabled={busy} onclick={play}>
        {#if app.account}<FluentIcon name="play" size={16} />{/if}
        {!app.account ? 'Sign in to play' : busy ? 'Preparing…' : 'Play'}
      </button>
    </header>

    {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
    {#if app.launchMessage}<p class="muted" role="status">{app.launchMessage} Startup output is saved in latest-launch.log.</p>{/if}

    <div class="tabs" role="group" aria-label="Instance sections">
      <button type="button" aria-pressed={tab === 'mods'} onclick={() => (tab = 'mods')}>Mods</button>
      <button type="button" aria-pressed={tab === 'settings'} onclick={() => (tab = 'settings')}>Settings</button>
    </div>

    {#if tab === 'mods'}
      {#if isFabric}
        <form class="search" onsubmit={search}>
          <input class="field grow" type="search" bind:value={query} placeholder="Search Modrinth" aria-label="Search mods" />
          <button class="btn" type="submit" disabled={!query.trim()}>Search</button>
        </form>

        {#if app.modSearchResults.length}
          <h2 class="section-title">Results</h2>
          <div class="panel rows">
            {#each app.modSearchResults as mod (mod.project_id)}
              <div class="row">
                {#if mod.icon_url}<img src={mod.icon_url} alt="" loading="lazy" />{:else}<FluentIcon name="puzzle" size={22} />{/if}
                <div class="grow">
                  <strong>{mod.title}</strong>
                  <small class="clip">{mod.description}</small>
                  <small>{Intl.NumberFormat().format(mod.downloads)} downloads</small>
                </div>
                <button class="btn" type="button" onclick={() => installModrinthMod(instance.id, mod.project_id, instance.mc_version)}>Install</button>
              </div>
            {/each}
          </div>
        {/if}

        <h2 class="section-title">Installed</h2>
        {#if app.mods.length}
          <div class="panel rows">
            {#each app.mods as mod (mod.file_name)}
              <div class="row">
                <div class="grow">
                  <strong class="clip">{mod.file_name}</strong>
                  <small>{mod.enabled ? 'Enabled' : 'Disabled'}</small>
                </div>
                <button class="btn" type="button" onclick={() => setInstanceModEnabled(instance.id, mod.file_name, !mod.enabled)}>{mod.enabled ? 'Disable' : 'Enable'}</button>
                <button class="btn danger" type="button" aria-label="Remove {mod.file_name}" onclick={() => removeInstanceMod(instance.id, mod.file_name)}><FluentIcon name="trash" size={16} /></button>
              </div>
            {/each}
          </div>
        {:else}
          <p class="muted">No mods yet. Search above to add one.</p>
        {/if}
      {:else}
        <p class="muted">Mods need Fabric, and this is a Vanilla instance. Create a Fabric instance to use mods.</p>
      {/if}
    {:else}
      <div class="panel rows">
        <form class="row" onsubmit={saveName}>
          <input class="field grow" bind:value={editName} maxlength="48" aria-label="Instance name" />
          <button class="btn" type="submit" disabled={!editName.trim() || editName.trim() === instance.name}>Rename</button>
        </form>
        <div class="row">
          <div><strong>Repair files</strong><small>Downloads anything missing or damaged.</small></div>
          <button class="btn" type="button" disabled={busy} onclick={() => installMinecraftInstance(instance.id)}>{app.installingInstanceId === instance.id ? 'Repairing…' : 'Repair'}</button>
        </div>
        <div class="row">
          <div><strong>Duplicate</strong><small>Makes a separate copy.</small></div>
          <button class="btn" type="button" onclick={() => duplicateInstance(instance.id, `${instance.name} Copy`)}>Duplicate</button>
        </div>
        <div class="row">
          <div><strong>Delete</strong><small>{confirmingDelete ? `Delete ${instance.name} and all its files? This can't be undone.` : 'Removes this instance and its files.'}</small></div>
          {#if confirmingDelete}
            <span class="confirm">
              <button class="btn" type="button" onclick={() => (confirmingDelete = false)}>Keep it</button>
              <button class="btn danger" type="button" onclick={remove}>Delete {instance.name}</button>
            </span>
          {:else}
            <button class="btn danger" type="button" onclick={() => (confirmingDelete = true)}>Delete</button>
          {/if}
        </div>
      </div>
    {/if}
  </div>
{:else}
  <div class="page">
    <p class="muted">This instance no longer exists.</p>
    <button class="link back" type="button" onclick={back}>Back to instances</button>
  </div>
{/if}

<style>
  .page { display: flex; flex-direction: column; gap: 14px; }
  .back { align-self: flex-start; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
  .identity { min-width: 0; }
  .tabs { display: flex; gap: 22px; border-bottom: 1px solid var(--line); }
  .tabs button { padding: 8px 0; border: 0; border-bottom: 2px solid transparent; border-radius: 0 !important; background: none; color: var(--text-dim); font-size: 14px; font-weight: 700; cursor: pointer; }
  .tabs button[aria-pressed='true'] { border-bottom-color: var(--ember); color: var(--text); }
  .search { display: flex; gap: 10px; }
  .grow { flex: 1; }
  .row > .grow { min-width: 0; }
  .clip { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  img { width: 40px; height: 40px; flex: none; border-radius: 8px; object-fit: cover; }
  .confirm { display: flex; gap: 8px; }
</style>
