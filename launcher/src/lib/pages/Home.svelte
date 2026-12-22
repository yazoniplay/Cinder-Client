<script lang="ts">
  import { onMount } from 'svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import FluentIcon from '../FluentIcon.svelte';
  import { app, desktop } from '../state.svelte';

  const instance = $derived(app.instances[0]);
  let canvas: HTMLCanvasElement;
  let viewer = $state.raw<any>(null);
  let loadError = $state(false);

  function open(url: string) {
    if (desktop) openUrl(url);
    else window.open(url, '_blank', 'noreferrer');
  }

  onMount(() => {
    let disposed = false;
    const script = document.createElement('script');
    script.src = 'https://cdn.jsdelivr.net/npm/skinview3d@3.4.1/bundles/skinview3d.bundle.js';
    script.async = true;
    script.onload = () => {
      if (disposed || !canvas) return;
      try {
        const skinview3d = (window as any).skinview3d;
        if (!skinview3d) throw new Error('Skin renderer did not load');
        viewer = new skinview3d.SkinViewer({
          canvas,
          width: 360,
          height: 440,
          renderPaused: true,
          skin: 'https://mc-heads.net/skin/8667ba71b85a4004af54457a9734eed7'
        });
        viewer.controls.enableRotate = true;
        viewer.controls.enableZoom = false;
        viewer.controls.enablePan = false;
        viewer.autoRotate = false;
        viewer.animation = null;
        viewer.zoom = 0.9;
        viewer.render();
      } catch {
        loadError = true;
      }
    };
    script.onerror = () => { loadError = true; };
    document.head.appendChild(script);
    return () => {
      disposed = true;
      viewer?.dispose();
      script.remove();
    };
  });

  function launch() {
    if (!instance) {
      app.page = 'instances';
      return;
    }
    app.error = 'Game launching is not connected yet. The launcher UI is ready; the launch backend is the next step.';
  }
</script>

<section class="home">
  <div class="home-top">
    <div class="hero">
      <div class="eyebrow"><span class="status-dot"></span> CINDER CLIENT <span class="eyebrow-divider">/</span> MINECRAFT JAVA</div>
      <h1>Ready to<br /><span>play?</span></h1>
      <p class="intro">
        Your Minecraft, your setup. Everything is ready in one place.
      </p>

      <div class="launch-row">
        <button type="button" class="launch-button" onclick={launch}>
          <span class="launch-icon"><FluentIcon name="play" size={22} /></span>
          <span class="launch-copy"><strong>LAUNCH</strong><small>{instance ? instance.name : 'CREATE AN INSTANCE FIRST'}</small></span>
          <span class="launch-arrow"><FluentIcon name="chevron" size={19} /></span>
        </button>
        <button type="button" class="configure-button" onclick={() => (app.page = 'instances')} aria-label="Configure instances">
          <FluentIcon name="sliders" size={19} />
        </button>
      </div>
      {#if app.error}
        <p class="launch-message" role="status">{app.error}</p>
      {/if}

      <div class="current-instance">
        <div class="instance-icon"><FluentIcon name="server" size={19} /></div>
        <div class="instance-copy">
          <span class="meta-label">SELECTED INSTANCE</span>
          <strong>{instance?.name ?? 'No instance selected'}</strong>
          <small>{instance ? `Minecraft ${instance.mc_version}` : 'Create your first instance to get started'}</small>
        </div>
        <button type="button" class="instance-action" onclick={() => (app.page = 'instances')} aria-label="Manage instances">
          <FluentIcon name="chevron" size={17} />
        </button>
      </div>
    </div>

    <div class="skin-stage" onpointerdown={() => { if (viewer) viewer.renderPaused = false; }} onpointerup={() => { if (viewer) { viewer.renderPaused = true; viewer.render(); } }} onpointercancel={() => { if (viewer) { viewer.renderPaused = true; viewer.render(); } }} onpointerleave={() => { if (viewer) { viewer.renderPaused = true; viewer.render(); } }}>
      <div class="player-tag">{app.account?.name ?? 'Steve'}</div>
      <canvas bind:this={canvas} aria-label="Interactive 3D preview of the default Minecraft Steve skin"></canvas>
      {#if loadError}
        <div class="skin-error">Skin preview couldn't load.</div>
      {/if}
      <div class="skin-shadow"></div>
      <span class="drag-hint">DRAG TO ROTATE</span>
      <div class="skin-caption"><span class="caption-dot"></span> PLAYER PREVIEW</div>
    </div>
  </div>

  <div class="bottom-strip">
    <div class="feature-item">
      <span class="feature-icon"><FluentIcon name="grid" size={18} /></span>
      <span><small>YOUR SETUP</small><strong>{app.instances.length} {app.instances.length === 1 ? 'INSTANCE' : 'INSTANCES'}</strong></span>
    </div>
    <div class="feature-separator"></div>
    <div class="feature-item">
      <span class="feature-icon"><FluentIcon name="globe" size={18} /></span>
      <span><small>GAME VERSION</small><strong>{instance?.mc_version ?? 'NOT SET'}</strong></span>
    </div>
    <div class="feature-separator"></div>
    <button type="button" class="feature-item feature-button" onclick={() => (app.page = 'settings')}>
      <span class="feature-icon"><FluentIcon name="settings" size={18} /></span>
      <span><small>PERFORMANCE</small><strong>{app.motion ? 'ANIMATIONS ON' : 'LOW MOTION'}</strong></span>
      <FluentIcon name="chevron" size={16} />
    </button>
    <div class="bottom-links">
      <button type="button" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}>GITHUB <FluentIcon name="chevron" size={13} /></button>
      <button type="button" onclick={() => open('https://yazoniplay.github.io/Cinder-Client/')}>WEBSITE <FluentIcon name="chevron" size={13} /></button>
    </div>
  </div>
</section>

<style>
  .home { display:flex; flex:1; min-height:0; flex-direction:column; gap:20px; }
  .home-top { position:relative; flex:1; min-height:430px; display:flex; align-items:center; overflow:visible; }
  .hero { position:relative; z-index:3; width:min(48%, 510px); display:flex; flex-direction:column; align-items:flex-start; padding:24px 0 12px 8px; }
  .eyebrow { display:flex; align-items:center; gap:9px; color:#e4b7a0; font-size:10px; font-weight:800; letter-spacing:.19em; }
  .status-dot,.caption-dot { width:7px; height:7px; flex:none; border-radius:50%; background:#ff7a3d; box-shadow:0 0 13px #ff7a3d99; }
  .eyebrow-divider { color:#ffffff40; }
  h1 { margin:25px 0 14px; font-size:clamp(58px,7vw,88px); line-height:.91; letter-spacing:-.065em; font-weight:800; }
  h1 span { color:var(--ember); }
  .intro { max-width:350px; margin:0; color:#d0c4bd; font-size:14px; line-height:1.75; }
  .launch-row { display:flex; gap:12px; align-items:stretch; margin-top:34px; }
  .launch-button { display:flex; align-items:center; gap:15px; min-width:260px; min-height:76px; padding:10px 18px 10px 12px; border:1px solid #ff9a664d; border-radius:19px; color:#20120c; background:linear-gradient(135deg,#ff8a4c,#ff641f); box-shadow:0 12px 34px #ff641f38,inset 0 1px #ffffff65; cursor:pointer; text-align:left; transition:transform 180ms var(--motion-spring),box-shadow 180ms ease,filter 180ms ease; }
  .launch-button:hover { transform:translateY(-3px); box-shadow:0 17px 38px #ff641f50,inset 0 1px #ffffff75; filter:brightness(1.05); }
  .launch-button:active { transform:translateY(0) scale(.98); }
  .launch-icon { display:grid; place-items:center; width:48px; height:48px; border-radius:14px; background:#27170f20; }
  .launch-copy { display:flex; flex:1; flex-direction:column; gap:3px; }
  .launch-copy strong { font-size:16px; letter-spacing:.12em; font-weight:900; }
  .launch-copy small { color:#3e2418c7; font-size:9px; font-weight:800; letter-spacing:.09em; }
  .launch-arrow { display:grid; place-items:center; width:32px; height:32px; border-radius:11px; background:#27170f18; }
  .configure-button { width:76px; min-height:76px; display:grid; place-items:center; border:1px solid #ffffff20; border-radius:19px; background:#171313a8; color:#f5e8df; cursor:pointer; transition:background 180ms ease,transform 180ms var(--motion-spring); }
  .configure-button:hover { background:#ffffff18; transform:translateY(-2px); }
  .current-instance { display:flex; align-items:center; gap:13px; width:min(100%,390px); margin-top:28px; padding:13px 15px; border:1px solid #ffffff18; border-radius:17px; background:#151111a6; box-shadow:0 10px 35px #0002; backdrop-filter:blur(12px); }
  .instance-icon,.feature-icon { display:grid; place-items:center; flex:none; width:40px; height:40px; border-radius:13px; background:#ffffff0d; color:#ff9b6b; }
  .instance-copy { min-width:0; display:flex; flex:1; flex-direction:column; gap:2px; }
  .meta-label,.feature-item small { color:#ffffff75; font-size:9px; font-weight:800; letter-spacing:.13em; }
  .instance-copy strong { overflow:hidden; color:#fff5ef; font-size:13px; text-overflow:ellipsis; white-space:nowrap; }
  .instance-copy small { color:#c6b7ae; font-size:11px; }
  .instance-action { width:34px; height:34px; display:grid; place-items:center; border:0; border-radius:11px; background:#ffffff0c; color:#ffffffb5; cursor:pointer; }
  .instance-action:hover { background:#ffffff20; }
  .launch-message { max-width:390px; margin:12px 0 0; padding:10px 13px; border:1px solid #ff9b6b45; border-radius:12px; background:#20130fc9; color:#ffd0b9; font-size:11px; line-height:1.5; }
  .skin-stage { position:absolute; z-index:1; top:0; right:-1%; bottom:0; width:min(57%,610px); display:flex; align-items:center; justify-content:center; cursor:grab; user-select:none; isolation:isolate; }
  .skin-stage::before { content:''; position:absolute; z-index:0; width:86%; aspect-ratio:1; border-radius:50%; border:1px solid #ffffff12; background:radial-gradient(circle,#ff6a1f2c,#ff6a1f0c 46%,transparent 72%); box-shadow:0 0 90px #ff581414,inset 0 0 70px #ffffff08; pointer-events:none; }
  .skin-stage::after { content:''; position:absolute; z-index:0; left:18%; right:18%; bottom:9%; height:20%; border-radius:50%; background:radial-gradient(ellipse,#ff672e36,transparent 70%); filter:blur(24px); pointer-events:none; }
  .skin-stage canvas { position:relative; z-index:2; width:min(100%,440px); height:min(100%,470px); object-fit:contain; filter:drop-shadow(0 22px 32px #0008); }
  .skin-stage:active { cursor:grabbing; }
  .player-tag { position:absolute; z-index:4; top:9%; left:50%; transform:translateX(-50%); padding:7px 12px; border:1px solid #ffffff20; border-radius:10px; background:#100e0edb; color:#fff; font-family:"Minecraft","Minecraftia","Courier New",monospace; font-size:16px; font-weight:700; text-shadow:2px 2px 0 #252525; box-shadow:0 7px 22px #0006; white-space:nowrap; pointer-events:none; }
  .skin-shadow { position:absolute; bottom:8%; left:50%; width:240px; height:35px; transform:translateX(-50%); border-radius:50%; background:radial-gradient(ellipse,#d8dce277 0%,#aeb4c333 43%,transparent 72%); filter:blur(7px); pointer-events:none; }
  .drag-hint { position:absolute; z-index:3; bottom:7%; left:50%; transform:translateX(-50%); color:#ffffff85; font-size:9px; font-weight:800; letter-spacing:.16em; opacity:0; transition:opacity 180ms ease; white-space:nowrap; pointer-events:none; }
  .skin-stage:hover .drag-hint { opacity:1; }
  .skin-caption { position:absolute; z-index:3; right:4%; bottom:11%; display:flex; align-items:center; gap:8px; color:#ffffff85; font-size:9px; font-weight:800; letter-spacing:.14em; }
  .caption-dot { width:6px; height:6px; }
  .skin-error { position:absolute; z-index:5; bottom:2%; color:#ffffffaa; font-size:11px; }
  .bottom-strip { display:flex; align-items:center; gap:22px; min-height:76px; padding:12px 18px; border:1px solid #ffffff17; border-radius:20px; background:#120f0fc7; box-shadow:0 12px 34px #0002; backdrop-filter:blur(14px); }
  .feature-item { display:flex; align-items:center; gap:11px; min-width:0; }
  .feature-icon { width:38px; height:38px; border-radius:12px; }
  .feature-item > span:last-child:not(.feature-icon) { display:flex; flex-direction:column; gap:2px; }
  .feature-item strong { color:#f7ece5; font-size:10px; letter-spacing:.08em; white-space:nowrap; }
  .feature-separator { width:1px; height:34px; flex:none; background:#ffffff18; }
  .feature-button { padding:0; border:0; background:transparent; color:inherit; cursor:pointer; text-align:left; }
  .feature-button > :last-child { margin-left:5px; color:#ffffff70; }
  .feature-button:hover .feature-icon { background:#ff6a1f25; }
  .bottom-links { display:flex; gap:15px; margin-left:auto; }
  .bottom-links button { display:flex; align-items:center; gap:3px; padding:8px 0; border:0; background:transparent; color:#ffffff80; font-size:9px; font-weight:800; letter-spacing:.1em; cursor:pointer; }
  .bottom-links button:hover { color:#fff; }
  @media(max-width:900px) {
    .hero { width:54%; }
    .skin-stage { right:-8%; width:58%; }
    .bottom-strip { gap:13px; padding:10px 12px; }
    .feature-item { gap:8px; }
    .bottom-links { gap:8px; }
  }
  @media(max-width:680px) {
    .home-top { min-height:580px; align-items:flex-start; }
    .hero { width:100%; padding:28px 4px 0; }
    h1 { font-size:62px; }
    .intro { max-width:290px; }
    .skin-stage { top:180px; right:-12%; bottom:0; width:75%; opacity:.72; }
    .skin-stage canvas { height:380px; }
    .current-instance { width:min(100%,350px); }
    .bottom-strip { flex-wrap:wrap; gap:12px; }
    .feature-separator { display:none; }
    .bottom-links { width:100%; margin-left:0; padding-left:5px; }
  }
  @media(prefers-reduced-motion:reduce) {
    .launch-button,.configure-button { transition:none; }
  }
</style>
