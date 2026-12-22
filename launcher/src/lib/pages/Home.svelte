<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import FluentIcon from '../FluentIcon.svelte';
  import { app, desktop, launchMinecraftInstance, selectInstance } from '../state.svelte';

  const instance = $derived(app.instances.find((item) => item.id === app.selectedInstanceId) ?? app.instances[0]);
  const playerInitial = $derived((app.account?.name ?? 'G').slice(0, 1).toUpperCase());

  function launch() {
    if (!instance) { app.page = 'instances'; return; }
    if (!app.account) { app.page = 'account'; return; }
    void launchMinecraftInstance(instance.id);
  }

  function open(url: string) {
    if (desktop) openUrl(url);
    else window.open(url, '_blank', 'noreferrer');
  }
</script>

<section class="home">
  <div class="topline">
    <div class="quick-links">
      <span class="status-dot"></span>
      <span>CINDER</span>
      <span class="separator">/</span>
      <span class="muted">MINECRAFT JAVA</span>
    </div>
    <div class="top-actions">
      <button class="top-link" type="button" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}><FluentIcon name="globe" size={14}/> WEBSITE</button>
      <button class="top-link" type="button" onclick={() => (app.page = 'settings')}><FluentIcon name="settings" size={14}/> SETTINGS</button>
    </div>
  </div>

  <div class="feature-row">
    <section class="feature">
      <div class="feature-art"></div>
      <div class="feature-shade"></div>
      <div class="feature-copy">
        <span class="eyebrow"><span class="live-dot"></span> MINECRAFT JAVA EDITION</span>
        <h1>Minecraft <span>1.21.4</span></h1>
        <p>Launch Minecraft and manage your installations.</p>
        <div class="feature-meta">
          <span><FluentIcon name="server" size={13}/> {app.instances.length} INSTANCE{app.instances.length === 1 ? '' : 'S'}</span>
          <span><FluentIcon name="puzzle" size={13}/> JAVA EDITION</span>
        </div>
        <div class="actions">
          <button type="button" class="launch" disabled={!!instance && (app.installingInstanceId === instance.id || app.launchingInstanceId === instance.id)} onclick={launch}>
            <FluentIcon name="play" size={15}/>
            {app.launchingInstanceId === instance?.id ? 'PREPARING…' : app.installingInstanceId === instance?.id ? 'INSTALLING…' : !instance ? 'CHOOSE INSTANCE' : 'LAUNCH GAME'}
            {#if instance}<span class="launch-version">{instance.mc_version}</span>{/if}
          </button>
          <button type="button" class="secondary" onclick={() => (app.page = 'instances')}><FluentIcon name="grid" size={15}/> CHOOSE INSTANCE</button>
        </div>
        <div class="instance-picker">
          <label for="active-instance">ACTIVE INSTANCE</label>
          <select id="active-instance" value={instance?.id ?? ''} onchange={(event) => selectInstance(event.currentTarget.value)}>
            <option value="" disabled>Choose an instance…</option>
            {#each app.instances as item (item.id)}<option value={item.id}>{item.name} · {item.mc_version}</option>{/each}
          </select>
        </div>
        <small class="launch-note">{!instance ? 'Choose an instance to continue.' : app.installingInstanceId === instance.id ? 'Installing Minecraft files…' : app.launchingInstanceId === instance.id ? 'Installing missing files and preparing Minecraft…' : !app.account ? 'Add an account to launch Minecraft.' : 'Launch will install missing files automatically.'}</small>
      </div>
    </section>

    <aside class="profile">
      <div class="profile-head"><span>PLAYER PROFILE</span><span class="profile-status"><i></i> LOCAL</span></div>
      <div class="skin-wrap" aria-label="Player avatar">
        <div class="player-avatar">{playerInitial}</div>
      </div>
      <strong class="player-name">{app.account?.name ?? 'Guest'}</strong>
      <span class="player-sub">{app.account ? 'Offline account' : 'Not signed in'}</span>
      <button class="profile-button" type="button" onclick={() => (app.page = 'account')}>{app.account ? 'MANAGE ACCOUNT' : 'ADD ACCOUNT'} <FluentIcon name="chevron" size={13}/></button>
      <div class="profile-foot"><span>ACTIVE INSTANCE</span><b>{instance?.name ?? 'No instance selected'}</b></div>
    </aside>
  </div>

  <section class="recent">
    <div class="recent-head"><h2>Instances</h2><button type="button" onclick={() => (app.page = 'instances')}>View all <FluentIcon name="arrow-up-right" size={14}/></button></div>
    {#if app.instances.length}
      <div class="recent-grid">
        {#each app.instances.slice(0, 3) as item (item.id)}
          <button class="recent-card" type="button" onclick={() => { selectInstance(item.id); app.page = 'instance'; }}>
            <span class="recent-icon"><FluentIcon name={item.loader?.type === 'fabric' ? 'puzzle' : 'box'} size={19}/></span>
            <span class="recent-info"><strong>{item.name}</strong><small>Minecraft {item.mc_version} · {item.loader?.type === 'fabric' ? 'Fabric' : 'Vanilla'}</small></span>
            <span class="recent-status">{app.installedInstanceIds.includes(item.id) ? 'Installed' : 'Not installed'}</span>
            <FluentIcon name="chevron" size={15}/>
          </button>
        {/each}
      </div>
    {:else}
      <button class="recent-empty" type="button" onclick={() => (app.page = 'instances')}>
        <FluentIcon name="plus" size={18}/><span><strong>Create an instance</strong><small>Set up a Minecraft version to get started.</small></span>
      </button>
    {/if}
  </section>

  <section class="overview">
    <div class="overview-head">
      <div><p class="section-kicker">AT A GLANCE</p><h2>Your setup</h2></div>
      <span class="overview-caption">CINDER LIBRARY</span>
    </div>
    <div class="stats-grid">
      <div class="stat"><span class="stat-icon"><FluentIcon name="box" size={17}/></span><div><strong>{app.instances.length}</strong><small>Total instances</small></div></div>
      <div class="stat"><span class="stat-icon"><FluentIcon name="check-circle" size={17}/></span><div><strong>{app.installedInstanceIds.length}</strong><small>Installed</small></div></div>
      <div class="stat"><span class="stat-icon"><FluentIcon name="puzzle" size={17}/></span><div><strong>{app.instances.filter((item) => item.loader?.type === 'fabric').length}</strong><small>Fabric setups</small></div></div>
      <div class="stat"><span class="stat-icon"><FluentIcon name="user" size={17}/></span><div><strong>{app.account ? '1' : '0'}</strong><small>Player accounts</small></div></div>
    </div>
  </section>

  <section class="quick-actions">
    <div class="overview-head"><div><p class="section-kicker">SHORTCUTS</p><h2>Quick actions</h2></div></div>
    <div class="shortcut-grid">
      <button class="shortcut" type="button" onclick={() => (app.page = 'instances')}><span class="shortcut-icon"><FluentIcon name="grid" size={19}/></span><span><strong>Manage instances</strong><small>Create, edit and organize setups</small></span><FluentIcon name="chevron" size={15}/></button>
      <button class="shortcut" type="button" onclick={() => { if (instance) { app.selectedInstanceId = instance.id; app.page = 'instance'; } else { app.page = 'instances'; } }}><span class="shortcut-icon"><FluentIcon name="puzzle" size={19}/></span><span><strong>Manage mods</strong><small>{instance ? 'Open the active instance mod manager' : 'Create an instance to add mods'}</small></span><FluentIcon name="chevron" size={15}/></button>
      <button class="shortcut" type="button" onclick={() => (app.page = 'account')}><span class="shortcut-icon"><FluentIcon name="user" size={19}/></span><span><strong>Player profile</strong><small>Account, skin and appearance</small></span><FluentIcon name="chevron" size={15}/></button>
      <button class="shortcut" type="button" onclick={() => (app.page = 'settings')}><span class="shortcut-icon"><FluentIcon name="settings" size={19}/></span><span><strong>Launcher settings</strong><small>Memory, Java and preferences</small></span><FluentIcon name="chevron" size={15}/></button>
    </div>
  </section>

  <section class="home-bottom">
    <div class="active-setup">
      <div class="bottom-heading"><div><p class="section-kicker">CURRENT CONFIGURATION</p><h2>Active setup</h2></div><span class="setup-pill">{instance ? (app.installedInstanceIds.includes(instance.id) ? 'READY' : 'NOT INSTALLED') : 'NO INSTANCE'}</span></div>
      {#if instance}
        <div class="setup-name">{instance.name}</div>
        <div class="setup-details">
          <div><small>GAME VERSION</small><strong>{instance.mc_version}</strong></div>
          <div><small>LOADER</small><strong>{instance.loader?.type === 'fabric' ? 'Fabric' : 'Vanilla'}</strong></div>
          <div><small>INSTALLATION</small><strong>{app.installedInstanceIds.includes(instance.id) ? 'Installed' : 'Files missing'}</strong></div>
        </div>
        <button class="setup-open" type="button" onclick={() => { selectInstance(instance.id); app.page = 'instance'; }}>OPEN INSTANCE <FluentIcon name="chevron" size={14}/></button>
      {:else}
        <p class="bottom-muted">Create your first instance to configure a Minecraft installation.</p>
        <button class="setup-open" type="button" onclick={() => (app.page = 'instances')}>CREATE INSTANCE <FluentIcon name="plus" size={14}/></button>
      {/if}
    </div>
    <div class="setup-checklist">
      <div class="bottom-heading"><div><p class="section-kicker">GETTING STARTED</p><h2>Setup checklist</h2></div></div>
      <button class="check-row" type="button" onclick={() => (app.page = 'account')}>
        <span class:done={!!app.account} class="check-mark">{#if app.account}<FluentIcon name="check" size={13}/>{:else}<FluentIcon name="user" size={13}/>{/if}</span>
        <span><strong>{app.account ? 'Player account added' : 'Add a player account'}</strong><small>{app.account ? app.account.name : 'Set your in-game username'}</small></span><FluentIcon name="chevron" size={14}/>
      </button>
      <button class="check-row" type="button" onclick={() => (app.page = 'instances')}>
        <span class:done={app.instances.length > 0} class="check-mark">{#if app.instances.length > 0}<FluentIcon name="check" size={13}/>{:else}<FluentIcon name="plus" size={13}/>{/if}</span>
        <span><strong>{app.instances.length > 0 ? 'Instance created' : 'Create an instance'}</strong><small>{app.instances.length > 0 ? app.instances.length + ' in your library' : 'Choose Vanilla or Fabric'}</small></span><FluentIcon name="chevron" size={14}/>
      </button>
      <button class="check-row" type="button" onclick={() => { if (instance) { selectInstance(instance.id); app.page = 'instance'; } else { app.page = 'instances'; } }}>
        <span class:done={!!instance && app.installedInstanceIds.includes(instance.id)} class="check-mark">{#if instance && app.installedInstanceIds.includes(instance.id)}<FluentIcon name="check" size={13}/>{:else}<FluentIcon name="download" size={13}/>{/if}</span>
        <span><strong>{instance && app.installedInstanceIds.includes(instance.id) ? 'Minecraft files installed' : 'Install Minecraft files'}</strong><small>{instance ? 'Launch Game installs missing files' : 'Create an instance first'}</small></span><FluentIcon name="chevron" size={14}/>
      </button>
    </div>
  </section>
  <section class="resources">
    <div><p class="section-kicker">CINDER PROJECT</p><h2>Need a hand?</h2><p>Find the source code, report a problem or follow development.</p></div>
    <div class="resource-actions">
      <button type="button" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}><FluentIcon name="code" size={15}/> SOURCE CODE</button>
      <button type="button" onclick={() => open('https://github.com/yazoniplay/Cinder-Client/issues/new')}><FluentIcon name="message-circle" size={15}/> REPORT A PROBLEM</button>
    </div>
  </section>
</section>

<style>
  .home { flex:1; min-height:0; display:flex; flex-direction:column; gap:18px; padding-bottom:6px; }
  .topline { height:25px; flex:none; display:flex; align-items:center; justify-content:space-between; color:var(--text-dim); font-size:9px; font-weight:800; letter-spacing:.13em; }
  .quick-links,.top-actions { display:flex; align-items:center; gap:10px; }
  .status-dot,.live-dot { width:6px; height:6px; display:inline-block; border-radius:50%; background:var(--ember); box-shadow:0 0 9px rgb(255 106 31 / .55); }
  .separator,.muted { color:#77716e; }
  .top-link { display:flex; align-items:center; gap:6px; border:0; background:transparent; color:var(--text-dim); font:inherit; cursor:pointer; padding:5px 7px; border-radius:7px; transition:background .16s ease,color .16s ease; }
  .top-link:hover { color:var(--text); background:var(--pill); }
  .feature-row { display:grid; grid-template-columns:minmax(0,1fr) 190px; gap:12px; min-height:260px; }
  .feature,.profile { border:1px solid rgb(255 255 255 / .085); border-radius:15px; overflow:hidden; background:rgb(18 17 18 / .86); }
  .feature { min-height:260px; position:relative; isolation:isolate; display:flex; align-items:center; }
  .feature-art { position:absolute; inset:0; z-index:-2; background-image:url('/background.jpg'); background-size:cover; background-position:center 43%; opacity:.72; }
  .feature-shade { position:absolute; inset:0; z-index:-1; background:linear-gradient(90deg,rgba(13,14,16,.96) 0%,rgba(13,14,16,.84) 48%,rgba(13,14,16,.28) 100%); }
  .feature-copy { width:min(440px,76%); padding:25px 28px; }
  .eyebrow { display:flex; align-items:center; gap:7px; color:#d5a58d; font-size:9px; font-weight:800; letter-spacing:.15em; }
  h1 { margin:13px 0 9px; color:#fff; font-size:clamp(24px,3vw,34px); line-height:1.08; letter-spacing:-.045em; }
  h1 span { color:#e7a078; }
  .feature-copy p { max-width:370px; margin:0; color:#c0b9b5; font-size:11px; line-height:1.7; }
  .feature-meta { display:flex; flex-wrap:wrap; gap:15px; margin-top:14px; color:#c2b9b3; font-size:8px; font-weight:800; letter-spacing:.08em; }
  .feature-meta span { display:flex; align-items:center; gap:5px; }
  .actions { display:flex; align-items:center; gap:8px; margin-top:17px; }
  .launch,.secondary { height:34px; display:flex; align-items:center; gap:8px; padding:0 13px; border-radius:7px; font-size:9px; font-weight:900; letter-spacing:.06em; }
  .launch { border:1px solid rgb(255 255 255 / .13); background:#a64b22; color:#fff; opacity:1; cursor:pointer; transition:background .16s ease,transform .16s ease; }
  .launch:hover:not(:disabled) { background:#bd5a2c; transform:translateY(-1px); }
  .launch:disabled { opacity:.55; cursor:not-allowed; }
  .instance-picker { display:flex; align-items:center; gap:9px; margin-top:10px; }
  .instance-picker label { color:#9b928c; font-size:8px; font-weight:900; letter-spacing:.1em; }
  .instance-picker select { max-width:245px; min-width:0; padding:7px 9px; border:1px solid rgb(255 255 255 / .14); border-radius:7px; background:#211b19; color:#e8dfda; font:inherit; font-size:9px; }
  .launch-version { padding-left:7px; border-left:1px solid rgb(255 255 255 / .22); color:#f6c3a6; font-size:8px; }
  .secondary { border:1px solid rgb(255 255 255 / .14); background:rgb(255 255 255 / .07); color:#eee; cursor:pointer; transition:background .16s ease; }
  .secondary:hover { background:rgb(255 255 255 / .13); }
  .launch-note { display:block; margin-top:7px; color:#8d8580; font-size:8px; }
  .profile { display:flex; flex-direction:column; align-items:center; padding:13px 12px 10px; background:#18191c; }
  .profile-head { width:100%; display:flex; justify-content:space-between; align-items:center; color:#918984; font-size:8px; font-weight:900; letter-spacing:.1em; }
  .profile-status { display:flex; align-items:center; gap:4px; color:#c7a18e; font-size:7px; }
  .profile-status i { width:5px; height:5px; border-radius:50%; background:var(--ember); }
  .skin-wrap { height:116px; width:100%; display:flex; justify-content:center; align-items:center; margin-top:5px; overflow:hidden; }
  .player-avatar{width:78px;height:78px;display:grid;place-items:center;border:1px solid rgb(255 106 31 / .32);border-radius:50%;background:radial-gradient(circle at 35% 25%,#493024,#211b19 72%);color:#f2a178;font-size:30px;font-weight:800;letter-spacing:-.06em;}
  .player-name { color:#fff; font-size:13px; margin-top:0; }
  .player-sub { color:#9b928c; font-size:8px; margin-top:3px; }
  .profile-button { width:100%; height:27px; display:flex; justify-content:center; align-items:center; gap:7px; margin-top:10px; border:1px solid rgb(255 106 31 / .28); border-radius:6px; background:rgb(255 106 31 / .12); color:#e9a17c; font-size:8px; font-weight:900; letter-spacing:.06em; cursor:pointer; }
  .profile-foot { width:100%; margin-top:auto; padding-top:9px; display:flex; flex-direction:column; gap:4px; border-top:1px solid rgb(255 255 255 / .07); }
  .profile-foot span { color:#77716e; font-size:7px; font-weight:800; letter-spacing:.1em; }
  .profile-foot b { color:#cfc7c2; font-size:9px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }

  .overview,.quick-actions{display:flex;flex-direction:column;gap:12px}
  .overview-head{display:flex;align-items:flex-end;justify-content:space-between}
  .section-kicker{margin:0 0 4px;color:var(--ember);font-size:8px;font-weight:900;letter-spacing:.15em}
  .overview-head h2{margin:0;font-size:17px;font-weight:650;letter-spacing:-.025em}
  .overview-caption{color:var(--text-dim);font-size:8px;font-weight:800;letter-spacing:.1em}
  .stats-grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:9px}
  .stat{display:flex;align-items:center;gap:10px;min-width:0;padding:13px;border:1px solid var(--line);border-radius:11px;background:#191a1d}
  .stat-icon,.shortcut-icon{width:35px;height:35px;flex:none;display:grid;place-items:center;border-radius:9px;background:rgb(255 106 31 / .1);color:var(--ember)}
  .stat>div{display:flex;min-width:0;flex-direction:column;gap:3px}
  .stat strong{font-size:17px;line-height:1.1;font-weight:750}
  .stat small{color:var(--text-dim);font-size:9px;white-space:nowrap}
  .shortcut-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:9px}
  .shortcut{display:flex;align-items:center;gap:11px;min-width:0;padding:12px;border:1px solid var(--line);border-radius:11px;background:#191a1d;color:var(--text);text-align:left;cursor:pointer;transition:border-color .15s ease,background .15s ease}
  .shortcut:hover{border-color:rgb(255 106 31 / .35);background:#202226}
  .shortcut>span:nth-child(2){display:flex;min-width:0;flex:1;flex-direction:column;gap:4px}
  .shortcut strong{font-size:10px}
  .shortcut small{overflow:hidden;color:var(--text-dim);font-size:9px;text-overflow:ellipsis;white-space:nowrap}
  .shortcut>:global(svg:last-child){color:var(--text-dim)}
\n
  .home-bottom{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:10px}
  .active-setup,.setup-checklist{min-width:0;padding:15px;border:1px solid var(--line);border-radius:12px;background:#191a1d}
  .bottom-heading{display:flex;align-items:center;justify-content:space-between;gap:8px}
  .bottom-heading h2,.resources h2{margin:0;font-size:16px;font-weight:650;letter-spacing:-.025em}
  .setup-pill{padding:5px 7px;border:1px solid rgb(255 106 31 / .2);border-radius:5px;color:#e5a17e;font-size:7px;font-weight:900;letter-spacing:.08em}
  .setup-name{margin-top:16px;font-size:15px;font-weight:750}
  .setup-details{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:7px;margin-top:13px}
  .setup-details>div{display:flex;min-width:0;flex-direction:column;gap:5px;padding:9px;border-radius:8px;background:#222326}
  .setup-details small{color:var(--text-dim);font-size:7px;font-weight:850;letter-spacing:.08em}
  .setup-details strong{overflow:hidden;font-size:10px;text-overflow:ellipsis;white-space:nowrap}
  .setup-open{display:flex;align-items:center;gap:6px;margin-top:13px;padding:7px 9px;border:1px solid rgb(255 106 31 / .24);border-radius:6px;background:rgb(255 106 31 / .09);color:#e9a17c;font-size:8px;font-weight:900;cursor:pointer}
  .bottom-muted{margin:17px 0 0;color:var(--text-dim);font-size:10px;line-height:1.6}
  .check-row{width:100%;display:flex;align-items:center;gap:10px;padding:10px 0;border:0;border-bottom:1px solid rgb(255 255 255 / .055);background:transparent;color:var(--text);text-align:left;cursor:pointer}
  .check-row:last-child{border-bottom:0}
  .check-mark{width:27px;height:27px;flex:none;display:grid;place-items:center;border:1px solid var(--line);border-radius:50%;color:var(--text-dim)}
  .check-mark.done{border-color:rgb(255 106 31 / .3);background:rgb(255 106 31 / .1);color:var(--ember)}
  .check-row>span:nth-child(2){display:flex;min-width:0;flex:1;flex-direction:column;gap:3px}
  .check-row strong{font-size:9px}
  .check-row small{color:var(--text-dim);font-size:8px}
  .check-row>:global(svg:last-child){color:var(--text-dim)}
  .resources{display:flex;align-items:center;justify-content:space-between;gap:15px;padding:15px;border:1px solid var(--line);border-radius:12px;background:#191a1d}
  .resources p:not(.section-kicker){margin:5px 0 0;color:var(--text-dim);font-size:9px}
  .resource-actions{display:flex;flex-wrap:wrap;gap:7px}
  .resource-actions button{display:flex;align-items:center;gap:6px;padding:8px 10px;border:1px solid var(--line);border-radius:6px;background:#222326;color:var(--text);font-size:8px;font-weight:850;cursor:pointer}
  .resource-actions button:hover{border-color:rgb(255 106 31 / .35)}
\n  .recent{display:flex;flex-direction:column;gap:12px}
  .recent-head{display:flex;align-items:center;justify-content:space-between}
  .recent-head h2{margin:0;font-size:17px;font-weight:600;letter-spacing:-.02em}
  .recent-head button{display:flex;align-items:center;gap:6px;border:0;background:transparent;color:var(--text-dim);font-size:11px;cursor:pointer}
  .recent-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:9px}
  .recent-card,.recent-empty{min-width:0;display:flex;align-items:center;gap:10px;padding:12px;border:1px solid var(--line);border-radius:11px;background:#191a1d;color:var(--text);text-align:left;cursor:pointer}
  .recent-card:hover,.recent-empty:hover{border-color:rgb(255 106 31 / .35);background:#202226}
  .recent-icon{width:36px;height:36px;flex:none;display:grid;place-items:center;border-radius:8px;background:#252629;color:var(--ember)}
  .recent-info{display:flex;flex:1;min-width:0;flex-direction:column;gap:4px}
  .recent-info strong,.recent-empty strong{overflow:hidden;font-size:11px;text-overflow:ellipsis;white-space:nowrap}
  .recent-info small,.recent-empty small{color:var(--text-dim);font-size:9px}
  .recent-status{color:var(--text-dim);font-size:8px;white-space:nowrap}
  .recent-card>:global(svg:last-child){color:var(--text-dim)}
  .recent-empty{width:100%;min-height:62px;color:var(--ember)}
  .recent-empty span{display:flex;flex-direction:column;gap:3px;color:var(--text)}
  @media(max-width:850px) { .home-bottom{grid-template-columns:1fr} .stats-grid{grid-template-columns:repeat(2,minmax(0,1fr))} .feature-row { grid-template-columns:minmax(0,1fr) 160px; } .profile { padding-inline:9px; } .feature-copy { padding:20px; } }
  @media(max-width:650px) { .resources{align-items:flex-start;flex-direction:column} .shortcut-grid{grid-template-columns:1fr} .topline { display:none; } .feature-row { grid-template-columns:1fr; } .profile { display:none; } .feature-copy { width:88%; } .recent-grid { grid-template-columns:1fr; } }
  @media(prefers-reduced-motion:reduce) { * { transition:none !important; } }
</style>
