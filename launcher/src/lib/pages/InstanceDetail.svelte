<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { app, deleteInstance, duplicateInstance, installMinecraftInstance, launchMinecraftInstance, loadInstanceMods, removeInstanceMod, renameInstance, searchInstanceMods, installModrinthMod, setInstanceModEnabled } from '../state.svelte';

  let tab = $state<'overview' | 'mods' | 'settings'>('overview');
  let editName = $state('');
  let editing = $state(false);
  let query = $state('');
  let confirmingDelete = $state(false);

  const instance = $derived(app.instances.find((item) => item.id === app.selectedInstanceId));
  const installed = $derived(instance ? app.installedInstanceIds.includes(instance.id) : false);
  const isFabric = $derived(instance?.loader?.type === 'fabric');

  function back() {
    app.error = '';
    app.page = 'instances';
  }

  function changeTab(next: 'overview' | 'mods' | 'settings') {
    tab = next;
    app.error = '';
    if (next === 'mods' && instance) loadInstanceMods(instance.id);
  }

  function saveName(event: SubmitEvent) {
    event.preventDefault();
    if (!instance || !editName.trim()) return;
    renameInstance(instance.id, editName.trim());
    editing = false;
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
  <div class="detail">
    <button class="back" type="button" onclick={back}><FluentIcon name="chevron" size={14}/> ALL INSTANCES</button>
    <header class="detail-head">
      <div class="instance-symbol"><FluentIcon name={isFabric ? 'puzzle' : 'box'} size={30}/></div>
      <div class="identity">
        <p class="eyebrow">INSTANCE WORKSPACE</p>
        {#if editing}
          <form class="rename" onsubmit={saveName}>
            <input bind:value={editName} maxlength="48" aria-label="Instance name"/>
            <button type="submit" class="action primary">SAVE</button>
            <button type="button" class="action" onclick={() => editing = false}>CANCEL</button>
          </form>
        {:else}
          <div class="title-line"><h1>{instance.name}</h1><button class="icon-button" type="button" title="Rename instance" onclick={() => { editName = instance.name; editing = true; }}><FluentIcon name="edit" size={15}/></button></div>
        {/if}
        <p class="subline">Minecraft {instance.mc_version} <span>·</span> {isFabric ? 'Fabric ' + (instance.loader?.version ?? '') : 'Vanilla'}</p>
      </div>
      <div class="head-actions">
        {#if installed}
          <button class="action primary play" type="button" disabled={!app.account || app.launchingInstanceId === instance.id} onclick={() => launchMinecraftInstance(instance.id)}>
            <FluentIcon name="play" size={15}/>{app.launchingInstanceId === instance.id ? 'STARTING…' : 'PLAY'}
          </button>
          <button class="action" type="button" disabled={app.installingInstanceId === instance.id} onclick={() => installMinecraftInstance(instance.id)}>{app.installingInstanceId === instance.id ? 'REPAIRING…' : 'REPAIR FILES'}</button>
        {:else}
          <button class="action primary" type="button" disabled={app.installingInstanceId === instance.id} onclick={() => installMinecraftInstance(instance.id)}>
            <FluentIcon name="download" size={15}/>{app.installingInstanceId === instance.id ? 'INSTALLING…' : 'INSTALL GAME'}
          </button>
        {/if}
      </div>
    </header>

    {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
    {#if app.launchMessage}<p class="launch-message" role="status">{app.launchMessage} Startup output is saved in latest-launch.log.</p>{/if}

    <nav class="tabs" aria-label="Instance sections">
      <button type="button" class:active={tab === 'overview'} onclick={() => changeTab('overview')}><FluentIcon name="home" size={15}/> Overview</button>
      <button type="button" class:active={tab === 'mods'} onclick={() => changeTab('mods')}><FluentIcon name="puzzle" size={15}/> Mods</button>
      <button type="button" class:active={tab === 'settings'} onclick={() => changeTab('settings')}><FluentIcon name="settings" size={15}/> Settings</button>
    </nav>

    {#if tab === 'overview'}
      <section class="overview">
        <div class="section-title"><div><p class="eyebrow">AT A GLANCE</p><h2>Instance overview</h2></div><span class:ready={installed} class="status">{installed ? 'INSTALLED' : 'NOT INSTALLED'}</span></div>
        <div class="stats">
          <article><span>MINECRAFT VERSION</span><strong>{instance.mc_version}</strong><small>Game version</small></article>
          <article><span>MOD LOADER</span><strong>{isFabric ? 'Fabric' : 'Vanilla'}</strong><small>{isFabric ? instance.loader?.version : 'No mod loader'}</small></article>
          <article><span>INSTALLATION</span><strong>{installed ? 'Ready' : 'Not installed'}</strong><small>{installed ? 'Game files detected' : 'Install to start playing'}</small></article>
        </div>
        <div class="lower-grid">
          <article class="info-panel"><p class="eyebrow">QUICK ACTIONS</p><h3>Manage your setup</h3><p>Keep this instance separate from your other Minecraft installations.</p><div class="quick-actions"><button class="action" type="button" onclick={() => changeTab('mods')}><FluentIcon name="puzzle" size={14}/> MANAGE MODS</button><button class="action" type="button" onclick={() => changeTab('settings')}><FluentIcon name="settings" size={14}/> INSTANCE SETTINGS</button><button class="action" type="button" onclick={() => duplicateInstance(instance.id, instance.name + ' Copy')}><FluentIcon name="copy" size={14}/> DUPLICATE</button></div></article>
          <article class="info-panel danger-panel"><p class="eyebrow">DANGER ZONE</p><h3>Delete this instance</h3><p>This removes this instance and its local files. This cannot be undone.</p>{#if confirmingDelete}<div class="quick-actions"><button class="action destructive" type="button" onclick={remove}>CONFIRM DELETE</button><button class="action" type="button" onclick={() => confirmingDelete = false}>CANCEL</button></div>{:else}<button class="action destructive" type="button" onclick={() => confirmingDelete = true}><FluentIcon name="trash" size={14}/> DELETE INSTANCE</button>{/if}</article>
        </div>
      </section>
    {:else if tab === 'mods'}
      <section class="mods">
        <div class="section-title"><div><p class="eyebrow">MOD LIBRARY</p><h2>Explore mods</h2><p class="section-copy">Find compatible mods and manage what's installed in this instance.</p></div><span class="status">{app.mods.length} INSTALLED</span></div>
        {#if isFabric}
          <form class="search" onsubmit={search}><FluentIcon name="search" size={17}/><input bind:value={query} placeholder="Search mods on Modrinth…" aria-label="Search mods"/><button class="action primary" type="submit" disabled={!query.trim()}>SEARCH</button></form>
          {#if app.modSearchResults.length}
            <div class="mod-grid">
              {#each app.modSearchResults as mod (mod.project_id)}
                <article class="mod-card">
                  {#if mod.icon_url}<img src={mod.icon_url} alt="" loading="lazy"/>{:else}<div class="mod-placeholder"><FluentIcon name="puzzle" size={22}/></div>{/if}
                  <div class="mod-info"><strong>{mod.title}</strong><small>{mod.description}</small><span>{Intl.NumberFormat().format(mod.downloads)} downloads</span></div>
                  <button class="action install-small" type="button" onclick={() => installModrinthMod(instance.id, mod.project_id, instance.mc_version)}>INSTALL</button>
                </article>
              {/each}
            </div>
          {/if}
        {:else}
          <div class="notice">Mod browsing is available for Fabric instances. This instance uses Vanilla.</div>
        {/if}
        <div class="installed-heading"><h3>Installed in this instance</h3><span>{app.mods.length} MODS</span></div>
        {#if app.mods.length}
          <div class="installed-list">
            {#each app.mods as mod (mod.file_name)}
              <div class="installed-row"><div class="mod-placeholder small"><FluentIcon name="puzzle" size={16}/></div><div class="installed-name"><strong>{mod.file_name}</strong><small>{mod.enabled ? 'Enabled' : 'Disabled'}</small></div><button class="action" type="button" onclick={() => setInstanceModEnabled(instance.id, mod.file_name, !mod.enabled)}>{mod.enabled ? 'DISABLE' : 'ENABLE'}</button><button class="icon-button" type="button" aria-label="Remove {mod.file_name}" onclick={() => removeInstanceMod(instance.id, mod.file_name)}><FluentIcon name="trash" size={15}/></button></div>
            {/each}
          </div>
        {:else}
          <p class="empty">No mods installed yet.</p>
        {/if}
      </section>
    {:else}
      <section class="settings">
        <p class="eyebrow">INSTANCE CONFIGURATION</p><h2>Settings</h2>
        <div class="setting-row"><div><strong>Instance name</strong><small>Change how this setup appears in your library.</small></div><button class="action" type="button" onclick={() => { editName = instance.name; editing = true; tab = 'overview'; }}>RENAME</button></div>
        <div class="setting-row"><div><strong>Minecraft version</strong><small>The game version this instance was created for.</small></div><span>{instance.mc_version}</span></div>
        <div class="setting-row"><div><strong>Mod loader</strong><small>{isFabric ? 'Fabric loader version ' + (instance.loader?.version ?? '') : 'Vanilla Minecraft'}</small></div><span>{isFabric ? 'FABRIC' : 'VANILLA'}</span></div>
        <div class="setting-row"><div><strong>Duplicate instance</strong><small>Create a separate copy of this setup.</small></div><button class="action" type="button" onclick={() => duplicateInstance(instance.id, instance.name + ' Copy')}>DUPLICATE</button></div>
      </section>
    {/if}
  </div>
{:else}
  <section class="missing"><h2>Instance not found</h2><p>This instance may have been deleted.</p><button class="action primary" type="button" onclick={back}>BACK TO INSTANCES</button></section>
{/if}

<style>
  .detail{display:flex;flex-direction:column;gap:18px;min-height:100%;padding-bottom:18px}.back{align-self:flex-start;display:flex;align-items:center;gap:7px;border:0;background:transparent;color:var(--text-dim);font-size:10px;font-weight:800;letter-spacing:.1em;cursor:pointer;padding:4px 0}.back :global(svg){transform:rotate(180deg)}.detail-head{display:flex;align-items:center;gap:16px;padding:18px;border:1px solid var(--line);border-radius:18px;background:var(--panel)}.instance-symbol{width:62px;height:62px;flex:none;display:grid;place-items:center;border-radius:16px;color:var(--ember);background:rgb(255 106 31 / .1);border:1px solid rgb(255 106 31 / .2)}.identity{flex:1;min-width:0}.eyebrow{margin:0 0 5px;color:var(--ember);font-size:9px;font-weight:900;letter-spacing:.15em}.title-line{display:flex;align-items:center;gap:8px}.title-line h1{margin:0;font-size:clamp(23px,3vw,31px);letter-spacing:-.04em}.subline{margin:6px 0 0;color:var(--text-dim);font-size:11px}.subline span{padding:0 5px;color:var(--ember)}.head-actions{display:flex;align-items:center;gap:8px}.action{min-height:34px;display:inline-flex;align-items:center;justify-content:center;gap:7px;padding:0 12px;border:1px solid var(--line);border-radius:9px;background:rgb(255 255 255 / .035);color:var(--text);font-size:9px;font-weight:900;letter-spacing:.06em;cursor:pointer;transition:background .15s ease,border-color .15s ease}.action:hover:not(:disabled){border-color:rgb(255 106 31 / .4);background:rgb(255 106 31 / .09)}.action:disabled{opacity:.5;cursor:wait}.primary{border-color:rgb(255 106 31 / .35);background:#a64b22;color:white}.icon-button{width:32px;height:32px;display:grid;place-items:center;border:1px solid var(--line);border-radius:9px;background:transparent;color:var(--text-dim);cursor:pointer}.tabs{display:flex;gap:5px;border-bottom:1px solid var(--line)}.tabs button{display:flex;align-items:center;gap:8px;padding:11px 15px;border:0;border-bottom:2px solid transparent;background:transparent;color:var(--text-dim);font-size:11px;font-weight:700;cursor:pointer}.tabs button.active{border-bottom-color:var(--ember);color:var(--text)}.overview,.mods,.settings{display:flex;flex-direction:column;gap:16px}.section-title{display:flex;align-items:flex-end;justify-content:space-between;gap:16px}.section-title h2,.settings h2{margin:0;font-size:22px;letter-spacing:-.03em}.section-copy{margin:5px 0 0;color:var(--text-dim);font-size:11px}.status{padding:7px 10px;border:1px solid var(--line);border-radius:999px;color:var(--text-dim);font-size:8px;font-weight:900;letter-spacing:.1em}.status.ready{color:#d9a07e;border-color:rgb(255 106 31 / .28);background:rgb(255 106 31 / .07)}.stats{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px}.stats article,.info-panel{padding:17px;border:1px solid var(--line);border-radius:14px;background:var(--panel)}.stats article{display:flex;flex-direction:column;gap:7px}.stats article span,.installed-heading span{color:var(--text-dim);font-size:8px;font-weight:900;letter-spacing:.1em}.stats article strong{font-size:17px}.stats article small{color:var(--text-dim);font-size:10px}.lower-grid{display:grid;grid-template-columns:1.2fr 1fr;gap:10px}.info-panel h3{margin:0 0 7px;font-size:15px}.info-panel p:not(.eyebrow){margin:0 0 14px;color:var(--text-dim);font-size:11px;line-height:1.6}.quick-actions{display:flex;flex-wrap:wrap;gap:7px}.danger-panel{border-color:rgb(218 92 65 / .2)}.destructive{color:#e58b77;border-color:rgb(218 92 65 / .28)}.rename{display:flex;gap:7px;max-width:500px}.rename input,.search input{flex:1;min-width:0;padding:9px 11px;border:1px solid var(--line);border-radius:9px;background:rgb(0 0 0 / .18);color:var(--text);font:inherit;font-size:12px}.search{display:flex;align-items:center;gap:10px;padding:9px 11px;border:1px solid var(--line);border-radius:12px;background:var(--panel)}.search :global(svg){color:var(--text-dim)}.search input{border:0;background:transparent;outline:0}.mod-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:9px}.mod-card{display:flex;align-items:center;gap:10px;min-width:0;padding:11px;border:1px solid var(--line);border-radius:12px;background:var(--panel)}.mod-card>img,.mod-placeholder{width:42px;height:42px;flex:none;object-fit:cover;border-radius:9px;background:rgb(255 106 31 / .1);color:var(--ember)}.mod-placeholder{display:grid;place-items:center}.mod-info{display:flex;flex:1;min-width:0;flex-direction:column;gap:3px}.mod-info strong,.installed-name strong{font-size:11px}.mod-info small{overflow:hidden;color:var(--text-dim);font-size:9px;text-overflow:ellipsis;white-space:nowrap}.mod-info span,.installed-name small{color:var(--text-dim);font-size:8px}.install-small{min-height:29px;padding:0 9px}.installed-heading{display:flex;align-items:center;justify-content:space-between;margin-top:8px}.installed-heading h3{margin:0;font-size:15px}.installed-list{border:1px solid var(--line);border-radius:12px;overflow:hidden}.installed-row{display:flex;align-items:center;gap:10px;min-height:58px;padding:8px 11px;border-bottom:1px solid var(--line)}.installed-row:last-child{border-bottom:0}.mod-placeholder.small{width:32px;height:32px}.installed-name{display:flex;flex:1;min-width:0;flex-direction:column;gap:4px}.installed-name strong{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.notice,.empty{padding:16px;border:1px solid var(--line);border-radius:12px;color:var(--text-dim);background:var(--panel);font-size:11px}.setting-row{display:flex;align-items:center;justify-content:space-between;gap:18px;padding:17px 0;border-bottom:1px solid var(--line)}.setting-row div{display:flex;flex-direction:column;gap:5px}.setting-row strong{font-size:12px}.setting-row small{color:var(--text-dim);font-size:10px}.setting-row>span{color:var(--text-dim);font-size:10px}.missing{display:flex;flex-direction:column;align-items:flex-start;gap:10px}.missing h2,.missing p{margin:0}.missing p{color:var(--text-dim);font-size:12px}.launch-message{padding:10px 12px;border:1px solid rgb(255 106 31 / .25);border-radius:10px;color:var(--text-dim);background:rgb(255 106 31 / .06);font-size:11px}.error{padding:10px 12px;border:1px solid rgb(218 92 65 / .3);border-radius:10px;color:#e58b77;background:rgb(218 92 65 / .08);font-size:11px}
  @media(max-width:850px){.detail-head{flex-wrap:wrap}.head-actions{width:100%}.lower-grid{grid-template-columns:1fr}.mod-grid{grid-template-columns:1fr}.stats{grid-template-columns:1fr}}@media(max-width:560px){.detail-head{padding:13px}.instance-symbol{width:48px;height:48px}.head-actions{flex-wrap:wrap}.tabs button{padding-inline:9px}}
</style>
