<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { fade, fly } from 'svelte/transition';
  import { app, createInstance, deleteInstance } from '../state.svelte';

  let name = $state('');
  let confirming = $state('');

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await createInstance(name);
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

  function loaderName(instance: { loader?: { type?: string; version?: string } }) {
    if (!instance.loader?.type || instance.loader.type === 'vanilla') return 'Vanilla';
    if (instance.loader.type === 'fabric') return `Fabric ${instance.loader.version ?? ''}`.trim();
    return instance.loader.type;
  }

  function previewMods(instance: { mods?: string[] }) {
    return (instance.mods ?? []).slice(0, 3);
  }
</script>

<header class="page-heading" in:fly={{ y: 10, duration: app.motion ? 340 : 0 }}>
  <div>
    <p class="eyebrow">YOUR LIBRARY</p>
    <h2>Instances</h2>
    <p class="subheading">Your Minecraft worlds, versions and mod setups.</p>
  </div>
  <span class="count">{app.instances.length} {app.instances.length === 1 ? 'INSTANCE' : 'INSTANCES'}</span>
</header>

<form class="create-form" in:fly={{ y: 12, delay: app.motion ? 80 : 0, duration: app.motion ? 380 : 0 }} onsubmit={submit}>
  <FluentIcon name="plus" size={18} />
  <input bind:value={name} placeholder="Give your instance a name..." aria-label="Instance name" />
  <button type="submit" class="pill primary create-button" disabled={!name.trim()}>
    CREATE INSTANCE <FluentIcon name="chevron" size={15} />
  </button>
</form>

{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

{#if app.instances.length === 0}
  <section class="empty-state" in:fade={{ duration: app.motion ? 260 : 0 }}>
    <div class="empty-icon"><FluentIcon name="server" size={30} /></div>
    <h3>No instances yet</h3>
    <p>Create your first Minecraft instance to get started.</p>
  </section>
{:else}
  <section class="instance-grid" aria-label="Minecraft instances">
    {#each app.instances as instance, i (instance.id)}
      <article class="instance-card" in:fly={{ y: 14, delay: app.motion ? Math.min(i * 65, 360) : 0, duration: app.motion ? 360 : 0 }}>
        <div class="card-topline">
          <span class="instance-type"><span class="status-dot"></span> GAME INSTANCE</span>
          {#if confirming === instance.id}
            <div class="confirm">
              <button type="button" class="pill danger" onclick={() => { deleteInstance(instance.id); confirming = ''; }}>DELETE</button>
              <button type="button" class="pill" onclick={() => (confirming = '')}>CANCEL</button>
            </div>
          {:else}
            <button type="button" class="icon-button" aria-label="Delete {instance.name}" onclick={() => (confirming = instance.id)}>
              <FluentIcon name="trash" size={17} />
            </button>
          {/if}
        </div>

        <div class="identity">
          <div class="mob-icon" aria-hidden="true" title={instanceIcon(i).name}>
            <img
              src={`https://raw.githubusercontent.com/InventivetalentDev/minecraft-assets/1.21.4/assets/minecraft/textures/item/${instanceIcon(i).file}.png`}
              alt={instanceIcon(i).name}
              loading="lazy"
              referrerpolicy="no-referrer"
            />
          </div>
          <div class="instance-name">
            <h3>{instance.name}</h3>
            <p>Minecraft <strong>{instance.mc_version}</strong></p>
          </div>
        </div>

        <div class="details">
          <div class="detail-block">
            <span class="detail-label">LOADER</span>
            <span class="loader-chip">{loaderName(instance)}</span>
          </div>
          <div class="detail-block mods-block">
            <span class="detail-label">MODS</span>
            {#if previewMods(instance).length}
              <div class="mod-list">
                {#each previewMods(instance) as mod}
                  <span class="mod-chip">{mod}</span>
                {/each}
                {#if (instance.mods?.length ?? 0) > 3}
                  <span class="mod-chip more">+{(instance.mods?.length ?? 0) - 3}</span>
                {/if}
              </div>
            {:else}
              <span class="mods-empty">Mod list not available yet</span>
            {/if}
          </div>
        </div>
        <div class="card-footer">
          <span>INSTANCE ID <code>{instance.id.slice(-8)}</code></span>
          <span class="open-label">READY TO CONFIGURE <FluentIcon name="chevron" size={14} /></span>
        </div>
      </article>
    {/each}
  </section>
{/if}

<style>
  .page-heading { display:flex; align-items:flex-end; justify-content:space-between; gap:20px; margin: 8px 0 26px; }
  .eyebrow { margin:0 0 5px; color:var(--ember); font-size:10px; font-weight:800; letter-spacing:.16em; }
  h2 { margin:0; font-size:clamp(28px,4vw,38px); letter-spacing:-.04em; }
  .subheading { margin:5px 0 0; color:var(--text-dim); font-size:14px; }
  .count { color:var(--text-dim); border:1px solid var(--line); background:rgb(255 255 255 / .035); padding:8px 12px; border-radius:999px; font-size:10px; font-weight:800; letter-spacing:.09em; white-space:nowrap; }
  .create-form { display:flex; align-items:center; gap:12px; width:min(100%,760px); padding:9px 10px 9px 16px; border:1px solid var(--line); border-radius:19px; background:rgb(255 255 255 / .045); }
  .create-form :global(svg) { color:var(--text-dim); flex:none; }
  input { flex:1; min-width:0; padding:10px 2px; color:var(--text); background:transparent; border:0; outline:0; font:inherit; }
  input::placeholder { color:var(--text-dim); }
  .create-button { min-height:42px; border-radius:13px; padding:0 17px; }
  .create-button :global(svg) { color:inherit; }
  .instance-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(min(100%,390px),1fr)); gap:18px; margin-top:26px; }
  .instance-card { min-width:0; padding:21px; border:1px solid rgb(255 255 255 / .085); border-radius:24px; background:linear-gradient(145deg,rgb(37 35 48 / .96),rgb(23 22 31 / .98)); box-shadow:0 12px 34px rgb(0 0 0 / .16); transition:transform 240ms var(--motion-spring),border-color 240ms ease,box-shadow 240ms ease; }
  .instance-card:hover { transform:translateY(-3px); border-color:rgb(255 106 31 / .32); box-shadow:0 18px 42px rgb(0 0 0 / .24); }
  .card-topline,.card-footer { display:flex; align-items:center; justify-content:space-between; gap:12px; }
  .instance-type,.detail-label { color:var(--text-dim); font-size:9px; font-weight:800; letter-spacing:.13em; }
  .instance-type { display:flex; align-items:center; gap:8px; }
  .status-dot { width:7px; height:7px; border-radius:50%; background: #9b83ff; box-shadow:0 0 10px rgb(155 131 255 / .5); }
  .icon-button { display:grid; place-items:center; width:34px; height:34px; border:1px solid var(--line); border-radius:11px; color:var(--text-dim); background:rgb(255 255 255 / .035); cursor:pointer; }
  .icon-button:hover { color:#ff9a79; background:rgb(255 106 31 / .1); }
  .identity { display:flex; align-items:center; gap:17px; margin:23px 0 22px; }
  .mob-icon { display:grid; place-items:center; width:76px; height:76px; flex:none; border-radius:20px; border:1px solid rgb(155 131 255 / .2); background:radial-gradient(circle at 50% 35%,rgb(115 91 200 / .24),rgb(49 39 83 / .2)); }
  .mob-icon img { display:block; width:52px; height:52px; object-fit:contain; image-rendering:pixelated; filter:drop-shadow(0 5px 8px rgb(0 0 0 / .3)); }
  .instance-name { min-width:0; }
  .instance-name h3 { overflow:hidden; margin:0; text-overflow:ellipsis; white-space:nowrap; font-size:23px; letter-spacing:-.035em; }
  .instance-name p { margin:5px 0 0; color:var(--text-dim); font-size:13px; }
  .instance-name strong { color:var(--text); font-weight:700; }
  .details { display:grid; grid-template-columns:112px minmax(0,1fr); gap:14px; padding:15px 0; border-top:1px solid var(--line); border-bottom:1px solid var(--line); }
  .detail-block { display:flex; flex-direction:column; align-items:flex-start; gap:9px; min-width:0; }
  .loader-chip,.mod-chip { display:inline-flex; align-items:center; max-width:100%; min-height:27px; padding:4px 9px; overflow:hidden; border:1px solid var(--line); border-radius:9px; background:rgb(255 255 255 / .055); color:var(--text); font-size:11px; text-overflow:ellipsis; white-space:nowrap; }
  .mod-list { display:flex; flex-wrap:wrap; gap:6px; min-width:0; }
  .mods-empty { color:var(--text-dim); font-size:11px; }
  .mod-chip.more { color:var(--ember); border-color:rgb(255 106 31 / .22); }
  .card-footer { margin-top:15px; color:var(--text-dim); font-size:9px; font-weight:700; letter-spacing:.08em; }
  code { color:var(--text); font:inherit; letter-spacing:.04em; }
  .open-label { display:flex; align-items:center; gap:5px; color:#b9aaff; }
  .confirm { display:flex; gap:7px; }
  .danger { background:#6a3d9b; color:#fff; }
  .empty-state { display:grid; justify-items:center; margin:55px auto; text-align:center; }
  .empty-icon { display:grid; place-items:center; width:68px; height:68px; border:1px solid var(--line); border-radius:22px; background:var(--surface); color:var(--ember); }
  .empty-state h3 { margin:17px 0 3px; font-size:20px; }
  .empty-state p { margin:0; color:var(--text-dim); font-size:13px; }
  @media(max-width:560px) {
    .page-heading { align-items:flex-start; flex-direction:column; gap:12px; }
    .create-form { flex-wrap:wrap; }
    .create-form input { flex-basis:calc(100% - 40px); }
    .create-button { width:100%; justify-content:center; }
    .instance-card { padding:17px; border-radius:21px; }
    .details { grid-template-columns:90px minmax(0,1fr); }
    .card-footer { align-items:flex-start; flex-direction:column; }
  }
  @media(prefers-reduced-motion:reduce) { .instance-card { transition:none; } }
</style>
