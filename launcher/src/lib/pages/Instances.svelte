<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { fade, fly } from 'svelte/transition';
  import { app, createInstance, deleteInstance, duplicateInstance, renameInstance, selectInstance, loadInstanceMods, setInstanceModEnabled, removeInstanceMod, searchInstanceMods, installModrinthMod, createFabricInstance, installMinecraftInstance, launchMinecraftInstance } from '../state.svelte';

  let name = $state('');
  let confirming = $state('');
  let editing = $state('');
  let editName = $state('');
  let managingMods = $state('');
  let modQuery = $state('');
  let loader = $state('vanilla');

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (loader === 'fabric') await createFabricInstance(name);
    else await createInstance(name);
    if (!app.error) name = '';
  }

  const itemIcons = [
    { name: 'Diamond Sword', file: 'diamond_sword' },
    { name: 'Ender Pearl', file: 'ender_pearl' },
    { name: 'Totem of Undying', file: 'totem_of_undying' },
    { name: 'Golden Apple', file: 'golden_apple' },
    { name: 'Netherite Pickaxe', file: 'netherite_pickaxe' },
    { name: 'Emerald', file: 'emerald' },
    { name: 'Amethyst Shard', file: 'amethyst_shard' },
    { name: 'Bow', file: 'bow' },
    { name: 'Enchanted Book', file: 'enchanted_book' },
    { name: 'Redstone', file: 'redstone' }
  ];

  function instanceIcon(index: number) {
    return itemIcons[index % itemIcons.length];
  }

  function toggleMods(instanceId: string) {
    if (managingMods === instanceId) { managingMods = ''; return; }
    managingMods = instanceId;
    loadInstanceMods(instanceId);
  }

  function searchMods(version: string) {
    searchInstanceMods(modQuery, version);
  }

  function loaderName(instance: { loader?: { type?: string; version?: string } }) {
    if (!instance.loader?.type || instance.loader.type === 'vanilla') return 'Vanilla';
    if (instance.loader.type === 'fabric') return `Fabric ${instance.loader.version ?? ''}`.trim();
    return instance.loader.type;
  }
</script>

<header class="page-heading" in:fly={{ y: 10, duration: app.motion ? 340 : 0 }}>
  <div>
    <p class="eyebrow">YOUR LIBRARY</p>
    <h2>Instances</h2>
    <p class="subheading">Every Minecraft setup, ready when you are.</p>
  </div>
  <div class="heading-meta">
    <span class="count">{app.instances.length} {app.instances.length === 1 ? 'INSTANCE' : 'INSTANCES'}</span>
    <span class="library-mark"><FluentIcon name="grid" size={16} /></span>
  </div>
</header>

<form class="create-form" in:fly={{ y: 12, delay: app.motion ? 70 : 0, duration: app.motion ? 380 : 0 }} onsubmit={submit}>
  <div class="create-icon"><FluentIcon name="plus" size={19} /></div>
  <div class="create-copy">
    <strong>New instance</strong>
    <span>Create a separate Minecraft setup</span>
  </div>
  <input bind:value={name} placeholder="Enter instance name..." aria-label="Instance name" />
  <select bind:value={loader} aria-label="Instance loader"><option value="vanilla">Vanilla</option><option value="fabric">Fabric (latest stable)</option></select>
  <button type="submit" class="pill primary create-button" disabled={!name.trim()}>
    CREATE <FluentIcon name="chevron" size={15} />
  </button>
</form>

{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

<div class="list-heading">
  <div>
    <span class="section-kicker">INSTALLED SETUPS</span>
    <h3>Your instances <span>{app.instances.length}</span></h3>
  </div>
  <span class="sort-label"><FluentIcon name="list" size={14} /> LOCAL LIBRARY</span>
</div>

{#if app.instances.length === 0}
  <section class="empty-state" in:fade={{ duration: app.motion ? 260 : 0 }}>
    <div class="empty-icon"><FluentIcon name="server" size={30} /></div>
    <h3>Your library is empty</h3>
    <p>Create your first instance above and it will appear here.</p>
  </section>
{:else}
  <section class="instance-list" aria-label="Minecraft instances">
    {#each app.instances as instance, i (instance.id)}
      <article class="instance-card" in:fly={{ y: 12, delay: app.motion ? Math.min(i * 55, 330) : 0, duration: app.motion ? 340 : 0 }}>
        <div class="instance-icon" title={instanceIcon(i).name}>
          <img
            src={`https://raw.githubusercontent.com/InventivetalentDev/minecraft-assets/1.21.4/assets/minecraft/textures/item/${instanceIcon(i).file}.png`}
            alt={instanceIcon(i).name}
            loading="lazy"
            referrerpolicy="no-referrer"
          />
        </div>

        <div class="instance-main">
          <div class="name-line">
            <h4>{instance.name}</h4>
            <span class="version-tag">JAVA {instance.mc_version}</span>
          </div>
          <p class="instance-description">Minecraft instance <span class="separator">·</span> {loaderName(instance)}</p>
          <div class="instance-meta">
            <span class="meta-item"><span class="online-dot"></span> LOCAL INSTANCE</span>
            <span class="meta-divider"></span>
            <span class="meta-item">ID <code>{instance.id.slice(-8)}</code></span>
          </div>
        </div>

        <div class="instance-actions">
          <button type="button" class:chosen={app.selectedInstanceId === instance.id} class="select-button" onclick={() => selectInstance(instance.id)}>{app.selectedInstanceId === instance.id ? 'SELECTED' : 'SELECT'}</button>
          {#if app.installedInstanceIds.includes(instance.id)}
            <button type="button" class="select-button chosen" disabled={app.launchingInstanceId === instance.id} onclick={() => launchMinecraftInstance(instance.id)}>{app.launchingInstanceId === instance.id ? 'STARTING…' : 'PLAY'}</button>
            <button type="button" class="select-button" disabled={app.installingInstanceId === instance.id} onclick={() => installMinecraftInstance(instance.id)}>{app.installingInstanceId === instance.id ? 'REPAIRING…' : 'REPAIR'}</button>
          {:else}
            <button type="button" class="select-button chosen" disabled={app.installingInstanceId === instance.id} onclick={() => installMinecraftInstance(instance.id)}>{app.installingInstanceId === instance.id ? 'INSTALLING…' : 'INSTALL'}</button>
          {/if}
          <button type="button" class="select-button" onclick={() => toggleMods(instance.id)}>MODS</button>
          <button type="button" class="manage-button" title="Duplicate instance" aria-label="Duplicate {instance.name}" onclick={() => duplicateInstance(instance.id, `${instance.name} Copy`)}><FluentIcon name="copy" size={16} /></button>
          {#if editing === instance.id}
            <form class="rename-form" onsubmit={(event) => { event.preventDefault(); renameInstance(instance.id, editName); editing = ''; }}>
              <input bind:value={editName} aria-label="New instance name" maxlength="48" />
              <button type="submit" class="pill primary">SAVE</button>
              <button type="button" class="pill" onclick={() => (editing = '')}>CANCEL</button>
            </form>
          {:else}
            <button type="button" class="manage-button" title="Rename instance" aria-label="Rename {instance.name}" onclick={() => { editing = instance.id; editName = instance.name; }}><FluentIcon name="edit" size={16} /></button>
          {/if}
          <span class="ready-label"><span class="ready-dot"></span> LOCAL</span>
          {#if confirming === instance.id}
            <div class="confirm">
              <button type="button" class="pill danger" onclick={() => { deleteInstance(instance.id); confirming = ''; }}>DELETE</button>
              <button type="button" class="pill" onclick={() => (confirming = '')}>CANCEL</button>
            </div>
          {:else}
            <button type="button" class="manage-button" aria-label="Delete {instance.name}" title="Delete instance" onclick={() => (confirming = instance.id)}>
              <FluentIcon name="trash" size={17} />
            </button>
          {/if}
        </div>
      {#if managingMods === instance.id}
        <section class="mods-panel" aria-label={`Mods for ${instance.name}`}>
          <div class="mods-heading"><strong>Installed mods</strong><span>{app.mods.length} JAR{app.mods.length === 1 ? '' : 'S'}</span></div>
          {#if instance.loader?.type === 'fabric'}
          <form class="mod-search" onsubmit={(event) => { event.preventDefault(); searchMods(instance.mc_version); }}>
            <input bind:value={modQuery} placeholder="Search Fabric mods on Modrinth..." aria-label="Search Modrinth mods" />
            <button type="submit" class="pill primary" disabled={!modQuery.trim()}>SEARCH</button>
          </form>
          {#each app.modSearchResults as result (result.project_id)}
            <div class="mod-result">
              <div><strong>{result.title}</strong><small>{result.description}</small></div>
              <button type="button" class="pill primary" onclick={() => installModrinthMod(instance.id, result.project_id, instance.mc_version)}>INSTALL</button>
            </div>
          {/each}
          {:else}
            <p class="mods-empty">Modrinth installs require a Fabric instance. Create one using the loader selector above.</p>
          {/if}
          {#if app.mods.length === 0}
            <p class="mods-empty">No mods found. Put Fabric mod .jar files in this instance's mods folder.</p>
          {:else}
            {#each app.mods as mod (mod.file_name)}
              <div class="mod-row"><span class="mod-name">{mod.file_name}</span><span class="mod-status">{mod.enabled ? 'ENABLED' : 'DISABLED'}</span><button type="button" class="pill" onclick={() => setInstanceModEnabled(instance.id, mod.file_name, !mod.enabled)}>{mod.enabled ? 'DISABLE' : 'ENABLE'}</button><button type="button" class="pill danger" onclick={() => removeInstanceMod(instance.id, mod.file_name)}>REMOVE</button></div>
            {/each}
          {/if}
        </section>
      {/if}
      </article>
    {/each}
  </section>
{/if}

<style>
  .mods-panel { flex: 0 0 100%; margin-top: 12px; padding: 14px; border: 1px solid var(--line); border-radius: 12px; background: rgb(0 0 0 / .16); }
  .mod-search { display:flex; gap:8px; margin:10px 0; }
  .mod-search input { min-width:0; }
  .mod-search .pill { min-height:34px; }
  .mod-result { display:flex; align-items:center; justify-content:space-between; gap:12px; padding:9px 0; border-top:1px solid var(--line); }
  .mod-result div { min-width:0; display:flex; flex-direction:column; gap:3px; }
  .mod-result strong { font-size:11px; }
  .mod-result small { color:var(--text-dim); font-size:9px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; max-width:480px; }
  .mods-heading,.mod-row { display:flex; align-items:center; gap:10px; }
  .mods-heading { justify-content:space-between; margin-bottom:8px; font-size:12px; }
  .mods-heading span,.mod-status { color:var(--text-dim); font-size:9px; letter-spacing:.08em; }
  .mods-empty { color:var(--text-dim); font-size:11px; }
  .mod-row { min-height:38px; border-top:1px solid var(--line); }
  .mod-name { flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-size:11px; }
  .mod-row .pill { min-height:27px; padding:0 9px; font-size:9px; }
  .page-heading { display:flex; align-items:flex-end; justify-content:space-between; gap:20px; margin:8px 0 27px; }
  .eyebrow,.section-kicker { display:block; margin:0 0 5px; color:var(--ember); font-size:10px; font-weight:800; letter-spacing:.16em; }
  h2 { margin:0; font-size:clamp(29px,4vw,39px); letter-spacing:-.045em; }
  .subheading { margin:5px 0 0; color:var(--text-dim); font-size:14px; }
  .heading-meta { display:flex; align-items:center; gap:10px; }
  .count { color:var(--text-dim); border:1px solid var(--line); background:rgb(255 255 255 / .035); padding:8px 12px; border-radius:999px; font-size:10px; font-weight:800; letter-spacing:.09em; white-space:nowrap; }
  .library-mark { display:grid; place-items:center; width:36px; height:36px; color:var(--ember); border:1px solid rgb(255 106 31 / .2); border-radius:12px; background:rgb(255 106 31 / .07); }
  .create-form { display:flex; align-items:center; gap:13px; width:100%; padding:12px 13px; border:1px solid rgb(255 106 31 / .2); border-radius:20px; background:linear-gradient(105deg,rgb(255 106 31 / .09),rgb(255 255 255 / .035) 48%); }
  .create-icon { display:grid; place-items:center; width:42px; height:42px; flex:none; border-radius:13px; background:rgb(255 106 31 / .13); color:var(--ember); }
  .create-copy { display:flex; flex-direction:column; min-width:140px; gap:2px; }
  .create-copy strong { font-size:13px; }
  .create-copy span { color:var(--text-dim); font-size:10px; }
  input,select { flex:1; min-width:80px; padding:10px 12px; color:var(--text); background:rgb(0 0 0 / .15); border:1px solid var(--line); border-radius:12px; outline:0; font:inherit; font-size:12px; }
  select { min-width:125px; padding:10px; color:var(--text); background:#211d1b; border:1px solid var(--line); border-radius:12px; font:inherit; font-size:12px; }
  input::placeholder { color:var(--text-dim); }
  input:focus { border-color:rgb(255 106 31 / .5); box-shadow:0 0 0 3px rgb(255 106 31 / .09); }
  .create-button { min-height:42px; border-radius:12px; padding:0 17px; }
  .create-button :global(svg) { color:inherit; }
  .list-heading { display:flex; align-items:flex-end; justify-content:space-between; gap:16px; margin:31px 2px 13px; }
  .section-kicker { color:var(--text-dim); font-size:9px; margin-bottom:4px; }
  .list-heading h3 { margin:0; font-size:19px; letter-spacing:-.025em; }
  .list-heading h3 span { margin-left:5px; color:var(--text-dim); font-size:12px; font-weight:500; }
  .sort-label { display:flex; align-items:center; gap:7px; color:var(--text-dim); font-size:9px; font-weight:800; letter-spacing:.1em; }
  .instance-list { display:flex; flex-direction:column; gap:11px; }
  .instance-card { position:relative; display:flex; flex-wrap:wrap; align-items:center; gap:19px; min-width:0; padding:17px 19px; overflow:hidden; border:1px solid rgb(255 255 255 / .085); border-radius:20px; background:linear-gradient(100deg,rgb(45 37 32 / .96),rgb(29 25 23 / .96) 70%); box-shadow:0 8px 24px rgb(0 0 0 / .12); transition:transform 220ms var(--motion-spring),border-color 220ms ease,background 220ms ease,box-shadow 220ms ease; }
  .instance-card::before { content:''; position:absolute; inset:0 auto 0 0; width:2px; background:var(--ember); opacity:0; transition:opacity 220ms ease; }
  .instance-card:hover { transform:translateY(-2px); border-color:rgb(255 106 31 / .3); background:linear-gradient(100deg,rgb(54 41 33 / .98),rgb(32 27 24 / .98) 70%); box-shadow:0 13px 30px rgb(0 0 0 / .2); }
  .instance-card:hover::before { opacity:1; }
  .instance-icon { display:grid; place-items:center; width:67px; height:67px; flex:none; border:1px solid rgb(255 255 255 / .08); border-radius:17px; background:radial-gradient(circle at 50% 35%,rgb(255 106 31 / .12),rgb(0 0 0 / .18)); }
  .instance-icon img { display:block; width:43px; height:43px; object-fit:contain; image-rendering:pixelated; filter:drop-shadow(0 4px 7px rgb(0 0 0 / .32)); }
  .instance-main { flex:1; min-width:0; }
  .name-line { display:flex; align-items:center; flex-wrap:wrap; gap:9px; }
  .name-line h4 { overflow:hidden; margin:0; text-overflow:ellipsis; white-space:nowrap; font-size:18px; font-weight:700; letter-spacing:-.025em; }
  .version-tag { padding:4px 7px; border:1px solid rgb(255 106 31 / .2); border-radius:7px; background:rgb(255 106 31 / .08); color:#e7a27e; font-size:9px; font-weight:800; letter-spacing:.06em; white-space:nowrap; }
  .instance-description { margin:4px 0 11px; color:var(--text-dim); font-size:11px; }
  .separator { margin:0 5px; color:var(--ember); }
  .instance-meta { display:flex; align-items:center; gap:10px; color:var(--text-dim); font-size:9px; font-weight:700; letter-spacing:.07em; }
  .meta-item { display:inline-flex; align-items:center; gap:6px; }
  .online-dot,.ready-dot { width:6px; height:6px; border-radius:50%; background:#8ab58a; box-shadow:0 0 8px rgb(138 181 138 / .4); }
  .meta-divider { width:1px; height:11px; background:var(--line); }
  code { color:var(--text); font:inherit; letter-spacing:.05em; }
  .instance-actions { display:flex; align-items:center; gap:13px; flex:none; }
  .ready-label { display:flex; align-items:center; gap:6px; color:#a5c4a0; font-size:9px; font-weight:800; letter-spacing:.09em; }
  .select-button { min-height:32px; padding:0 12px; border:1px solid rgb(255 106 31 / .3); border-radius:9px; color:#e7a27e; background:rgb(255 106 31 / .08); font-size:9px; font-weight:900; letter-spacing:.06em; cursor:pointer; }
  .select-button.chosen { color:#fff; background:#9f4b27; border-color:#c66a3e; }
  .rename-form { display:flex; align-items:center; gap:5px; }
  .rename-form input { width:130px; min-width:0; }
  .manage-button { display:grid; place-items:center; width:36px; height:36px; border:1px solid var(--line); border-radius:11px; color:var(--text-dim); background:rgb(255 255 255 / .035); cursor:pointer; transition:all 180ms ease; }
  .manage-button:hover { color:#ff9a79; border-color:rgb(255 106 31 / .28); background:rgb(255 106 31 / .1); }
  .confirm { display:flex; gap:6px; }
  .confirm .pill { min-height:32px; padding:0 11px; font-size:10px; }
  .danger { background:#7e3026; color:#fff; }
  .empty-state { display:grid; justify-items:center; margin:52px auto; text-align:center; }
  .empty-icon { display:grid; place-items:center; width:68px; height:68px; border:1px solid var(--line); border-radius:22px; background:var(--surface); color:var(--ember); }
  .empty-state h3 { margin:17px 0 3px; font-size:20px; }
  .empty-state p { margin:0; color:var(--text-dim); font-size:13px; }
  @media(max-width:720px) {
    .create-form { flex-wrap:wrap; }
    .create-copy { flex:1; }
    .create-form input { order:3; flex-basis:100%; }
    .create-button { margin-left:auto; }
    .instance-card { gap:13px; padding:14px; }
    .instance-icon { width:57px; height:57px; border-radius:15px; }
    .instance-icon img { width:37px; height:37px; }
    .instance-actions { flex-direction:row; flex-wrap:wrap; justify-content:flex-end; align-items:center; gap:7px; }
    .ready-label { font-size:8px; }
  }
  @media(max-width:480px) {
    .page-heading { align-items:flex-start; flex-direction:column; gap:12px; }
    .heading-meta { align-self:flex-end; margin-top:-48px; }
    .create-copy span { display:none; }
    .create-button { min-height:38px; padding:0 12px; }
    .instance-card { align-items:flex-start; }
    .instance-icon { width:49px; height:49px; }
    .instance-icon img { width:33px; height:33px; }
    .name-line h4 { max-width:100%; font-size:15px; }
    .version-tag { font-size:8px; }
    .instance-description { margin-bottom:8px; }
    .instance-meta { flex-wrap:wrap; gap:6px; font-size:8px; }
    .instance-actions { gap:7px; }
    .ready-label { display:none; }
  }
  @media(prefers-reduced-motion:reduce) { .instance-card,.instance-card::before,.manage-button { transition:none; } }
</style>
