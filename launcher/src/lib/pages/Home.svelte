<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import FluentIcon from '../FluentIcon.svelte';
  import { app, desktop, launchMinecraftInstance, installMinecraftInstance, selectInstance } from '../state.svelte';

  const instance = $derived(app.instances.find((item) => item.id === app.selectedInstanceId) ?? app.instances[0]);
  const skinUrl = $derived(`https://mc-heads.net/body/${app.account?.uuid ?? '8667ba71b85a4004af54457a9734eed7'}/140`);

  function launch() {\n    if (!instance) { app.page = 'instances'; return; }\n    if (!app.installedInstanceIds.includes(instance.id)) { void installMinecraftInstance(instance.id); return; }\n    if (!app.account) { app.page = 'account'; return; }\n    void launchMinecraftInstance(instance.id);\n  }\n\n  function open(url: string) {
    if (desktop) openUrl(url);
    else window.open(url, '_blank', 'noreferrer');
  }
</script>

<section class="home">
  <div class="topline">
    <div class="quick-links">
      <span class="status-dot"></span>
      <span>CINDER CLIENT</span>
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
        <span class="eyebrow"><span class="live-dot"></span> YOUR MINECRAFT, REFINED</span>
        <h1>Minecraft <span>1.21.4</span></h1>
        <p>A cleaner way to manage your Minecraft experience. Your instances, your setup, all in one place.</p>
        <div class="feature-meta">
          <span><FluentIcon name="server" size={13}/> {app.instances.length} INSTANCE{app.instances.length === 1 ? '' : 'S'}</span>
          <span><FluentIcon name="puzzle" size={13}/> JAVA EDITION</span>
        </div>
        <div class="actions">
          <button type="button" class="launch" disabled={!!instance && (app.installingInstanceId === instance.id || app.launchingInstanceId === instance.id)} onclick={launch}>
            <FluentIcon name={instance && app.installedInstanceIds.includes(instance.id) ? 'play' : 'download'} size={15}/>
            {app.launchingInstanceId === instance?.id ? 'STARTING…' : app.installingInstanceId === instance?.id ? 'INSTALLING…' : !instance ? 'CHOOSE INSTANCE' : app.installedInstanceIds.includes(instance.id) ? 'LAUNCH GAME' : 'INSTALL & PLAY'}
            {#if instance}<span class="launch-version">{instance.mc_version}</span>{/if}
          </button>
          <button type="button" class="secondary" onclick={() => (app.page = 'instances')}><FluentIcon name="grid" size={15}/> MANAGE INSTANCES</button>
        </div>
        <div class="instance-picker">
          <label for="active-instance">ACTIVE INSTANCE</label>
          <select id="active-instance" value={instance?.id ?? ''} onchange={(event) => selectInstance(event.currentTarget.value)}>
            <option value="" disabled>Choose an instance…</option>
            {#each app.instances as item (item.id)}<option value={item.id}>{item.name} · {item.mc_version}</option>{/each}
          </select>
        </div>
        <small class="launch-note">{!instance ? 'Choose an instance to continue.' : app.installingInstanceId === instance.id ? 'Installing Minecraft files…' : app.launchingInstanceId === instance.id ? 'Starting Minecraft…' : !app.account ? 'Add an account to launch after installation.' : app.installedInstanceIds.includes(instance.id) ? 'Ready to play.' : 'The first launch will install the game files.'}</small>
      </div>
    </section>

    <aside class="profile">
      <div class="profile-head"><span>PLAYER PROFILE</span><span class="profile-status"><i></i> LOCAL</span></div>
      <div class="skin-wrap">
        <img src={skinUrl} alt="Minecraft player skin" />
      </div>
      <strong class="player-name">{app.account?.name ?? 'Guest'}</strong>
      <span class="player-sub">{app.account ? 'Offline account' : 'Not signed in'}</span>
      <button class="profile-button" type="button" onclick={() => (app.page = 'account')}>{app.account ? 'MANAGE ACCOUNT' : 'ADD ACCOUNT'} <FluentIcon name="chevron" size={13}/></button>
      <div class="profile-foot"><span>ACTIVE INSTANCE</span><b>{instance?.name ?? 'No instance selected'}</b></div>
    </aside>
  </div>

  <section class="updates">
    <div class="section-heading"><div><span class="eyebrow">WHAT'S HAPPENING</span><h2>Discover Cinder</h2></div><span class="section-caption">LATEST &amp; UPDATES</span></div>
    <div class="cards">
      <button class="news-card release" type="button" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}>
        <div class="card-art"><div class="release-mark"><FluentIcon name="play" size={25}/></div><span class="art-label">CINDER CLIENT</span></div>
        <div class="card-copy"><div><b>Meet Cinder</b><span>Built for your Minecraft setup.</span></div><span class="card-arrow"><FluentIcon name="chevron" size={15}/></span></div>
      </button>
      <button class="news-card setups" type="button" onclick={() => (app.page = 'instances')}>
        <div class="card-art"><div class="stack-cubes"><i></i><i></i><i></i></div><span class="art-label">YOUR SETUPS</span></div>
        <div class="card-copy"><div><b>Your instances</b><span>Manage versions and loaders.</span></div><span class="card-arrow"><FluentIcon name="chevron" size={15}/></span></div>
      </button>
      <button class="news-card community" type="button" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}>
        <div class="card-art"><div class="community-mark"><FluentIcon name="globe" size={27}/></div><span class="art-label">STAY IN THE LOOP</span></div>
        <div class="card-copy"><div><b>Follow development</b><span>See what's being worked on.</span></div><span class="card-arrow"><FluentIcon name="chevron" size={15}/></span></div>
      </button>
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
  .feature,.profile,.news-card { border:1px solid rgb(255 255 255 / .085); border-radius:15px; overflow:hidden; background:rgb(18 17 18 / .86); }
  .feature { min-height:260px; position:relative; isolation:isolate; display:flex; align-items:center; }
  .feature-art { position:absolute; inset:0; z-index:-2; background-image:url('/background.jpg'); background-size:cover; background-position:center 43%; opacity:.72; }
  .feature-shade { position:absolute; inset:0; z-index:-1; background:linear-gradient(90deg,rgba(13,12,13,.97) 0%,rgba(13,12,13,.88) 43%,rgba(13,12,13,.25) 100%),linear-gradient(0deg,rgba(13,12,13,.55),transparent 60%); }
  .feature-copy { width:min(440px,76%); padding:25px 28px; }
  .eyebrow { display:flex; align-items:center; gap:7px; color:#d5a58d; font-size:9px; font-weight:800; letter-spacing:.15em; }
  h1 { margin:13px 0 9px; color:#fff; font-size:clamp(24px,3vw,34px); line-height:1.08; letter-spacing:-.045em; }
  h1 span { color:#e7a078; }
  .feature-copy p { max-width:370px; margin:0; color:#c0b9b5; font-size:11px; line-height:1.7; }
  .feature-meta { display:flex; flex-wrap:wrap; gap:15px; margin-top:14px; color:#c2b9b3; font-size:8px; font-weight:800; letter-spacing:.08em; }
  .feature-meta span { display:flex; align-items:center; gap:5px; }
  .actions { display:flex; align-items:center; gap:8px; margin-top:17px; }
  .launch,.secondary { height:34px; display:flex; align-items:center; gap:8px; padding:0 13px; border-radius:7px; font-size:9px; font-weight:900; letter-spacing:.06em; }
  .launch { border:1px solid rgb(255 255 255 / .13); background:#a64b22; color:#fff; opacity:1; cursor:pointer; transition:background .16s ease,transform .16s ease; }\n  .launch:hover:not(:disabled) { background:#bd5a2c; transform:translateY(-1px); }\n  .launch:disabled { opacity:.55; cursor:not-allowed; }
  .instance-picker { display:flex; align-items:center; gap:9px; margin-top:10px; }\n  .instance-picker label { color:#9b928c; font-size:8px; font-weight:900; letter-spacing:.1em; }\n  .instance-picker select { max-width:245px; min-width:0; padding:7px 9px; border:1px solid rgb(255 255 255 / .14); border-radius:7px; background:#211b19; color:#e8dfda; font:inherit; font-size:9px; }\n  .launch-version { padding-left:7px; border-left:1px solid rgb(255 255 255 / .22); color:#f6c3a6; font-size:8px; }
  .secondary { border:1px solid rgb(255 255 255 / .14); background:rgb(255 255 255 / .07); color:#eee; cursor:pointer; transition:background .16s ease; }
  .secondary:hover { background:rgb(255 255 255 / .13); }
  .launch-note { display:block; margin-top:7px; color:#8d8580; font-size:8px; }
  .profile { display:flex; flex-direction:column; align-items:center; padding:13px 12px 10px; background:linear-gradient(160deg,rgba(38,31,29,.95),rgba(17,16,17,.96)); }
  .profile-head { width:100%; display:flex; justify-content:space-between; align-items:center; color:#918984; font-size:8px; font-weight:900; letter-spacing:.1em; }
  .profile-status { display:flex; align-items:center; gap:4px; color:#c7a18e; font-size:7px; }
  .profile-status i { width:5px; height:5px; border-radius:50%; background:var(--ember); }
  .skin-wrap { height:116px; width:100%; display:flex; justify-content:center; align-items:center; margin-top:5px; overflow:hidden; }
  .skin-wrap img { display:block; height:112px; max-width:100%; object-fit:contain; image-rendering:pixelated; }
  .player-name { color:#fff; font-size:13px; margin-top:0; }
  .player-sub { color:#9b928c; font-size:8px; margin-top:3px; }
  .profile-button { width:100%; height:27px; display:flex; justify-content:center; align-items:center; gap:7px; margin-top:10px; border:1px solid rgb(255 106 31 / .28); border-radius:6px; background:rgb(255 106 31 / .12); color:#e9a17c; font-size:8px; font-weight:900; letter-spacing:.06em; cursor:pointer; }
  .profile-foot { width:100%; margin-top:auto; padding-top:9px; display:flex; flex-direction:column; gap:4px; border-top:1px solid rgb(255 255 255 / .07); }
  .profile-foot span { color:#77716e; font-size:7px; font-weight:800; letter-spacing:.1em; }
  .profile-foot b { color:#cfc7c2; font-size:9px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .updates { display:flex; flex-direction:column; gap:10px; min-height:0; }
  .section-heading { display:flex; align-items:flex-end; justify-content:space-between; }
  .section-heading h2 { margin:4px 0 0; color:#f4efec; font-size:17px; letter-spacing:-.035em; }
  .section-caption { color:#77716e; font-size:8px; font-weight:800; letter-spacing:.12em; padding-bottom:3px; }
  .cards { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:10px; }
  .news-card { min-width:0; padding:0; text-align:left; color:inherit; cursor:pointer; transition:border-color .16s ease,background .16s ease; }
  .news-card:hover { border-color:rgb(255 106 31 / .4); background:#201b19; }
  .card-art { height:83px; position:relative; display:flex; align-items:center; justify-content:center; overflow:hidden; }
  .release .card-art { background:radial-gradient(ellipse at 50% 30%,#794126 0%,#30201b 43%,#181516 100%); }
  .setups .card-art { background:radial-gradient(ellipse at 50% 30%,#5d4637 0%,#29211d 48%,#171516 100%); }
  .community .card-art { background:radial-gradient(ellipse at 50% 30%,#65402e 0%,#2c201c 48%,#171516 100%); }
  .art-label { position:absolute; bottom:9px; right:11px; color:rgb(255 255 255 / .55); font-size:7px; font-weight:900; letter-spacing:.17em; }
  .release-mark,.community-mark { width:42px; height:42px; display:grid; place-items:center; border:1px solid rgb(255 185 144 / .4); border-radius:12px; color:#f4a477; background:rgb(255 106 31 / .12); box-shadow:0 8px 24px #0005; }
  .stack-cubes { position:relative; width:50px; height:42px; }
  .stack-cubes i { position:absolute; width:25px; height:25px; transform:rotate(45deg) skew(-7deg,-7deg); border:1px solid #d89b76; background:linear-gradient(135deg,#bd7045,#603a2b); box-shadow:0 6px 12px #0006; }
  .stack-cubes i:nth-child(1) { left:12px; top:0; }
  .stack-cubes i:nth-child(2) { left:0; top:14px; opacity:.8; }
  .stack-cubes i:nth-child(3) { left:24px; top:14px; opacity:.8; }
  .card-copy { min-height:54px; display:flex; align-items:center; justify-content:space-between; gap:8px; padding:8px 10px; }
  .card-copy div { min-width:0; display:flex; flex-direction:column; gap:4px; }
  .card-copy b { color:#eee7e2; font-size:9px; }
  .card-copy span { color:#958b85; font-size:8px; line-height:1.3; }
  .card-arrow { flex:none; width:23px; height:23px; display:grid; place-items:center; border-radius:6px; background:rgb(255 106 31 / .12); color:#d98a60; }
  @media(max-width:850px) { .feature-row { grid-template-columns:minmax(0,1fr) 160px; } .profile { padding-inline:9px; } .feature-copy { padding:20px; } }
  @media(max-width:650px) { .topline { display:none; } .feature-row { grid-template-columns:1fr; } .profile { display:none; } .feature-copy { width:88%; } .cards { grid-template-columns:1fr; } .card-art { height:65px; } }
  @media(prefers-reduced-motion:reduce) { * { transition:none !important; } }
</style>
