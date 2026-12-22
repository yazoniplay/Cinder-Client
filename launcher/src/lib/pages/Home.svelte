<script lang="ts">
  import { onMount } from 'svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Play from '@lucide/svelte/icons/play';
  import Settings from '@lucide/svelte/icons/settings';
  import List from '@lucide/svelte/icons/list';
  import { app, desktop } from '../state.svelte';

  const instance = $derived(app.instances[0]);
  let canvas: HTMLCanvasElement;
  let viewer: any;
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
          skin: 'https://mc-heads.net/skin/8667ba71b85a4004af54457a9734eed7'
        });
        viewer.controls.enableRotate = true;
        viewer.controls.enableZoom = false;
        viewer.controls.enablePan = false;
        viewer.autoRotate = true;
        viewer.autoRotateSpeed = 0.65;
        viewer.animation = new skinview3d.IdleAnimation();
        viewer.zoom = 0.9;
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
</script>

<div class="home">
  <div class="hero">
    <span class="pill tag">Minecraft 1.21.4</span>
    <h1>CINDER</h1>
    <p>
      Your own Minecraft setup, built to stay smooth on older computers.
      {instance ? `Ready instance: ${instance.name}.` : 'Create an instance to get started.'}
    </p>
    <div class="actions">
      <button type="button" class="pill primary" disabled title="Launching the game is not built yet">
        <Play size={15} fill="currentColor" /> PLAY
      </button>
      <button type="button" class="pill" onclick={() => (app.page = 'instances')}>
        <Settings size={15} /> CONFIGURE
      </button>
    </div>
  </div>

  <div class="skin-stage">
    <div class="player-tag">{app.account?.name ?? 'Steve'}</div>
    <canvas bind:this={canvas} aria-label="Interactive 3D preview of the default Minecraft Steve skin"></canvas>
    {#if loadError}
      <div class="skin-error">Skin preview couldn't load. Check your internet connection.</div>
    {/if}
    <div class="skin-shadow"></div>
    <span class="drag-hint">DRAG TO ROTATE</span>
  </div>
</div>

<footer>
  <button type="button" class="pill" disabled title="The mod list arrives with the mod manager">
    <List size={15} /> MOD LIST (SOON)
  </button>
  <div class="links">
    <button type="button" class="pill" onclick={() => open('https://github.com/yazoniplay/Cinder-Client')}>GITHUB</button>
    <button type="button" class="pill" onclick={() => open('https://yazoniplay.github.io/Cinder-Client/')}>OUR SITE</button>
  </div>
</footer>

<style>
  .home { position: relative; flex: 1; min-height: 390px; display: flex; align-items: center; }
  .hero { position: relative; animation: cinder-rise 620ms var(--motion-spring) both; z-index: 2; max-width: 390px; display: flex; flex-direction: column; align-items: flex-start; }
  .tag { min-height: 30px; cursor: default; color: var(--text-dim); }
  h1 { margin: 20px 0 12px; font-size: 64px; line-height: 1; letter-spacing: -0.02em; }
  p { margin: 0; font-size: 13px; line-height: 1.8; color: var(--text-dim); }
  .actions { display: flex; gap: 10px; margin-top: 32px; }
  footer { animation: cinder-rise 650ms 180ms var(--motion-spring) both; display: flex; justify-content: space-between; margin: 0 -40px; }
  .links { display: flex; gap: 8px; }
  .skin-stage {
    position: absolute; z-index: 1; top: 1%; right: 0; bottom: 0;
    width: min(48%, 470px); display: flex; align-items: center; justify-content: center;
    cursor: grab; user-select: none;
  }
  .skin-stage canvas { position: relative; z-index: 2; width: min(100%, 390px); height: min(100%, 440px); object-fit: contain; }
  .player-tag {
    position: absolute; z-index: 4; top: 9%; left: 50%; transform: translateX(-50%);
    padding: 5px 9px; border-radius: 2px; background: rgb(12 12 12 / 78%); color: #f5f5f5;
    border: 1px solid rgb(255 255 255 / 13%);
    font-family: "Minecraft", "Minecraftia", "Courier New", monospace;
    font-size: 17px; font-weight: 700; letter-spacing: .01em;
    text-shadow: 2px 2px 0 #252525, -1px -1px 0 #252525, 1px -1px 0 #252525, -1px 1px 0 #252525;
    box-shadow: 0 3px 12px #0009; white-space: nowrap; pointer-events: none; image-rendering: pixelated;
  }
  .player-tag::after { content: none; }
  .skin-shadow {
    position: absolute; bottom: 8%; left: 50%; width: 230px; height: 34px;
    transform: translateX(-50%); background: radial-gradient(ellipse,#d8dce2a8 0%,#aeb4c34d 43%,transparent 72%);
    filter: blur(5px); pointer-events: none;
  }
  .drag-hint {
    position: absolute; z-index: 3; bottom: 3%; left: 50%; transform: translateX(-50%);
    color: #ffffff70; font-size: 9px; font-weight: 700; letter-spacing: .14em;
    opacity: 0; transition: opacity .2s ease; white-space: nowrap; pointer-events:none;
  }
  .skin-stage:hover .drag-hint { opacity: 1; }
  .skin-error { position:absolute; z-index:5; bottom:0; color:#fff9; font-size:10px; text-align:center; }
  @media (max-width:760px) {
    .skin-stage { right:-28px; width:48%; opacity:.88; }
    .skin-stage canvas { transform:scale(.8); }
    .player-tag { font-size:13px; padding:4px 7px; }
    .hero { max-width:52%; }
    h1 { font-size:52px; }
    footer { margin-left:-24px; margin-right:-24px; }
  }
  @media (prefers-reduced-motion: reduce) { .skin-stage :global(canvas) { animation:none; } }
</style>
