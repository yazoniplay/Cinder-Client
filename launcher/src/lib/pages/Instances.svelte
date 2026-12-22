<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { app, createInstance, createFabricInstance, selectInstance } from '../state.svelte';

  let name = $state('');
  let loader = $state('fabric');
  let query = $state('');
  let filter = $state('all');
  let creating = $state(false);
  const filteredInstances = $derived(app.instances.filter((instance) => {
    const matchesQuery = (instance.name + ' ' + instance.mc_version + ' ' + (instance.loader?.type ?? 'vanilla')).toLowerCase().includes(query.trim().toLowerCase());
    const matchesFilter = filter === 'all' || (filter === 'installed' ? app.installedInstanceIds.includes(instance.id) : filter === 'fabric' ? instance.loader?.type === 'fabric' : instance.loader?.type !== 'fabric');
    return matchesQuery && matchesFilter;
  }).sort((a, b) => a.name.localeCompare(b.name)));

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!name.trim() || creating) return;
    creating = true;
    try {
      if (loader === 'fabric') await createFabricInstance(name.trim());
      else await createInstance(name.trim());
      if (!app.error) name = '';
    } finally { creating = false; }
  }

  function openInstance(id: string) {
    selectInstance(id);
    app.error = '';
    app.page = 'instance';
  }

  function loaderName(instance: { loader?: { type?: string; version?: string } }) {
    if (instance.loader?.type === 'fabric') return 'FABRIC';
    return 'VANILLA';
  }
</script>

<header class="heading">
  <div><p class="eyebrow">LIBRARY</p><h1>Instances</h1><p class="sub">Manage your Minecraft installations.</p></div>
  <span class="count">{app.instances.length} {app.instances.length === 1 ? 'INSTANCE' : 'INSTANCES'}</span>
</header>

{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

<form class="create" onsubmit={submit}>
  <div class="create-mark"><FluentIcon name="plus" size={20}/></div>
  <div class="create-copy"><strong>New instance</strong><small>Choose a name and mod loader.</small></div>
  <input bind:value={name} maxlength="48" placeholder="Name your instance…" aria-label="Instance name"/>
  <select bind:value={loader} aria-label="Mod loader"><option value="fabric">Fabric</option><option value="vanilla">Vanilla</option></select>
  <button class="create-button" type="submit" disabled={!name.trim() || creating}>{creating ? "CREATING…" : "CREATE"} <FluentIcon name="chevron" size={14}/></button>
</form>

<div class="library-toolbar">
  <label class="instance-search"><FluentIcon name="search" size={17}/><input bind:value={query} placeholder="Search your instances…" aria-label="Search instances"/>{#if query}<button type="button" aria-label="Clear search" onclick={() => query = ''}><FluentIcon name="close" size={14}/></button>{/if}</label>
  <select bind:value={filter} aria-label="Filter instances">
    <option value="all">All instances</option><option value="installed">Installed</option><option value="fabric">Fabric</option><option value="vanilla">Vanilla</option>
  </select>
  <span class="result-count">{filteredInstances.length} SHOWN</span>
</div>

{#if app.instances.length === 0}
  <section class="empty"><div><FluentIcon name="box" size={28}/></div><h3>No instances yet</h3><p>Create your first Minecraft setup above.</p></section>
{:else}
  {#if filteredInstances.length}
    <section class="grid" aria-label="Minecraft instances">
      {#each filteredInstances as instance (instance.id)}
        <button class="instance-card" type="button" onclick={() => openInstance(instance.id)}>
          <div class="card-top"><span class="instance-icon"><FluentIcon name={instance.loader?.type === 'fabric' ? 'puzzle' : 'box'} size={23}/></span><span class="loader">{loaderName(instance)}</span></div>
          <div class="card-copy"><h3>{instance.name}</h3><p>Minecraft {instance.mc_version}</p></div>
          <div class="card-bottom"><span class="local"><i></i> {app.installedInstanceIds.includes(instance.id) ? "INSTALLED" : "NOT INSTALLED"}</span><span class="open"><FluentIcon name="arrow-up-right" size={17}/></span></div>
        </button>
      {/each}
    </section>
  {:else}
    <section class="empty filtered-empty"><div><FluentIcon name="search" size={24}/></div><h3>No matching instances</h3><p>Try a different search or filter.</p><button type="button" onclick={() => { query = ''; filter = 'all'; }}>CLEAR FILTERS</button></section>
  {/if}
{/if}

<style>
  .library-toolbar{display:flex;align-items:center;gap:10px;margin-top:24px}
  .instance-search{height:42px;display:flex;align-items:center;gap:9px;flex:1;min-width:0;padding:0 12px;border:1px solid var(--line);border-radius:13px;background:#191a1d;color:var(--text-dim)}
  .instance-search input{flex:1;min-width:0;border:0;outline:0;background:transparent;color:var(--text);font:inherit;font-size:11px}
  .instance-search button{display:grid;place-items:center;width:25px;height:25px;border:0;border-radius:8px;background:#292a2d;color:var(--text-dim);cursor:pointer}
  .library-toolbar select{height:42px;padding:0 12px;border:1px solid var(--line);border-radius:13px;background:#191a1d;color:var(--text);font:inherit;font-size:10px}
  .result-count{color:var(--text-dim);font-size:8px;font-weight:850;letter-spacing:.08em;white-space:nowrap}
  .heading{display:flex;align-items:flex-end;justify-content:space-between;gap:18px;margin:7px 0 24px}.eyebrow{margin:0 0 5px;color:var(--ember);font-size:9px;font-weight:900;letter-spacing:.16em}.heading h1{margin:0;font-size:clamp(28px,4vw,38px);letter-spacing:-.045em}.sub{margin:6px 0 0;color:var(--text-dim);font-size:12px}.count{padding:8px 11px;border:1px solid var(--line);border-radius:999px;color:var(--text-dim);font-size:9px;font-weight:900;letter-spacing:.08em;white-space:nowrap}.create{display:flex;align-items:center;gap:12px;padding:13px;border:1px solid rgb(255 106 31 / .22);border-radius:16px;background:#191a1d}.create-mark{width:42px;height:42px;flex:none;display:grid;place-items:center;border-radius:12px;background:#252629;color:var(--ember)}.create-copy{display:flex;min-width:140px;flex-direction:column;gap:4px}.create-copy strong{font-size:12px}.create-copy small{color:var(--text-dim);font-size:9px}.create input,.create select{height:39px;min-width:0;flex:1;padding:0 11px;border:1px solid var(--line);border-radius:9px;background:#201b19;color:var(--text);font:inherit;font-size:11px}.create-button{height:39px;display:flex;align-items:center;gap:7px;padding:0 15px;border:1px solid rgb(255 106 31 / .4);border-radius:9px;background:#a64b22;color:white;font-size:9px;font-weight:900;letter-spacing:.07em;cursor:pointer}.create-button:disabled{opacity:.45;cursor:not-allowed}.section-head{display:flex;align-items:flex-end;justify-content:space-between;margin:29px 1px 13px}.section-head h2{margin:0;font-size:19px;letter-spacing:-.03em}.section-head>span{color:var(--text-dim);font-size:8px;font-weight:900;letter-spacing:.1em}.grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}.instance-card{min-height:172px;display:flex;flex-direction:column;align-items:stretch;padding:16px;text-align:left;border:1px solid var(--line);border-radius:15px;background:#191a1d;color:var(--text);cursor:pointer;transition:border-color .15s ease,background .15s ease,transform .15s ease}.instance-card:hover{border-color:rgb(255 106 31 / .38);background:#202226;transform:translateY(-2px)}.card-top,.card-bottom{display:flex;align-items:center;justify-content:space-between}.instance-icon{width:42px;height:42px;display:grid;place-items:center;border-radius:11px;background:rgb(255 106 31 / .12);color:var(--ember)}.loader{padding:5px 8px;border:1px solid var(--line);border-radius:999px;color:var(--text-dim);font-size:8px;font-weight:900;letter-spacing:.08em}.card-copy{margin:auto 0 16px}.card-copy h3{margin:0 0 5px;font-size:17px;letter-spacing:-.025em}.card-copy p{margin:0;color:var(--text-dim);font-size:10px}.card-bottom{padding-top:10px;border-top:1px solid var(--line)}.local{display:flex;align-items:center;gap:6px;color:var(--text-dim);font-size:8px;font-weight:900;letter-spacing:.08em}.local i{width:6px;height:6px;border-radius:50%;background:#c78b61}.open{width:27px;height:27px;display:grid;place-items:center;border-radius:8px;background:rgb(255 106 31 / .1);color:var(--ember)}.empty{display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:230px;border:1px dashed var(--line);border-radius:15px;color:var(--text-dim)}.empty>div{color:var(--ember)}.empty h3{margin:12px 0 4px;color:var(--text);font-size:15px}.empty p{margin:0;font-size:11px}.filtered-empty button{margin-top:13px;padding:8px 12px;border:1px solid var(--line);border-radius:12px;background:#222326;color:var(--text);font:inherit;font-size:9px;font-weight:800;cursor:pointer}.error{padding:10px 12px;border:1px solid rgb(218 92 65 / .3);border-radius:10px;color:#e58b77;background:rgb(218 92 65 / .08);font-size:11px}@media(max-width:850px){.grid{grid-template-columns:repeat(2,minmax(0,1fr))}}@media(max-width:620px){.library-toolbar{flex-wrap:wrap}.instance-search{flex-basis:100%}.result-count{margin-left:auto}.create{flex-wrap:wrap}.create-copy{flex:1}.create input{flex-basis:100%}.grid{grid-template-columns:1fr}.heading{align-items:flex-start;flex-direction:column}}
</style>
