<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { app, createInstance, createFabricInstance, loadReleases, selectInstance } from '../state.svelte';

  let name = $state('');
  let loader = $state('fabric');
  let version = $state('1.21.4');
  $effect(() => {
    loadReleases();
  });
  let query = $state('');
  let filter = $state('all');
  let creating = $state(false);

  const shown = $derived(
    app.instances
      .filter((instance) => {
        const type = instance.loader?.type ?? 'vanilla';
        const matches = `${instance.name} ${instance.mc_version} ${type}`.toLowerCase().includes(query.trim().toLowerCase());
        const passes = filter === 'all' || (filter === 'installed' ? app.installedInstanceIds.includes(instance.id) : filter === type);
        return matches && passes;
      })
      .sort((a, b) => a.name.localeCompare(b.name))
  );

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!name.trim() || creating) return;
    creating = true;
    try {
      if (loader === 'fabric') await createFabricInstance(name.trim(), version);
      else await createInstance(name.trim(), version);
      if (!app.error) name = '';
    } finally {
      creating = false;
    }
  }

  function open(id: string) {
    selectInstance(id);
    app.error = '';
    app.page = 'instance';
  }
</script>

<div class="page">
  <h1 class="page-title">Instances</h1>
  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

  <form class="panel create" onsubmit={submit}>
    <input class="field grow" bind:value={name} maxlength="48" placeholder="New instance name" aria-label="Instance name" />
    <select class="field" bind:value={version} aria-label="Minecraft version">
      {#each app.releases.length ? app.releases : ['1.21.4'] as release (release)}
        <option value={release}>{release}</option>
      {/each}
    </select>
    <select class="field" bind:value={loader} aria-label="Mod loader">
      <option value="fabric">Fabric</option>
      <option value="vanilla">Vanilla</option>
    </select>
    <button class="btn primary" type="submit" disabled={!name.trim() || creating}>{creating ? 'Creating…' : 'Create'}</button>
  </form>

  {#if app.instances.length}
    <div class="toolbar">
      <input class="field grow" type="search" bind:value={query} placeholder="Search" aria-label="Search instances" />
      <select class="field" bind:value={filter} aria-label="Filter instances">
        <option value="all">All</option>
        <option value="installed">Installed</option>
        <option value="fabric">Fabric</option>
        <option value="vanilla">Vanilla</option>
      </select>
    </div>

    {#if shown.length}
      <ul class="panel rows">
        {#each shown as instance (instance.id)}
          <li>
            <button class="row item" type="button" onclick={() => open(instance.id)}>
              <FluentIcon name={instance.loader?.type === 'fabric' ? 'puzzle' : 'box'} size={22} />
              <div>
                <strong>{instance.name}</strong>
                <small>Minecraft {instance.mc_version}, {instance.loader?.type === 'fabric' ? 'Fabric' : 'Vanilla'}</small>
              </div>
              <small>{app.installedInstanceIds.includes(instance.id) ? 'Installed' : 'Not downloaded'}</small>
              <FluentIcon name="chevron" size={16} />
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">Nothing matches. <button class="link" type="button" onclick={() => ((query = ''), (filter = 'all'))}>Clear search and filter</button></p>
    {/if}
  {:else}
    <p class="muted">Name your first instance above. Fabric runs mods; Vanilla is the plain game.</p>
  {/if}
</div>

<style>
  .page { display: flex; flex-direction: column; gap: 14px; }
  .create { display: flex; gap: 10px; padding: 12px; }
  .toolbar { display: flex; gap: 10px; margin-top: 6px; }
  .grow { flex: 1; }
  ul { margin: 0; padding: 0; overflow: hidden; list-style: none; }
  .item { width: 100%; justify-content: flex-start; gap: 14px; border: 0; border-radius: 0 !important; background: transparent; color: var(--text-dim); text-align: left; cursor: pointer; }
  li + li .item { border-top: 0; }
  .item:hover { background: var(--raised); }
  .item > div { flex: 1; }
  .item strong { color: var(--text); }
</style>
