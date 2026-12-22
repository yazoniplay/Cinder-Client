<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Play from '@lucide/svelte/icons/play';
  import Settings from '@lucide/svelte/icons/settings';
  import List from '@lucide/svelte/icons/list';
  import { app, desktop } from '../state.svelte';

  const instance = $derived(app.instances[0]);
  let rotation = $state(-18);
  let dragging = $state(false);
  let pointerX = 0;

  function open(url: string) {
    if (desktop) openUrl(url);
    else window.open(url, '_blank', 'noreferrer');
  }

  function beginDrag(event: PointerEvent) {
    dragging = true;
    pointerX = event.clientX;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  function drag(event: PointerEvent) {
    if (!dragging) return;
    rotation += (event.clientX - pointerX) * 0.75;
    pointerX = event.clientX;
  }

  function endDrag() {
    dragging = false;
  }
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

  <div
    class:dragging
    class="skin-stage"
    role="img"
    aria-label="Rotatable preview of the default Minecraft Steve skin"
    onpointerdown={beginDrag}
    onpointermove={drag}
    onpointerup={endDrag}
    onpointercancel={endDrag}
  >
    <div class="player-tag">Steve</div>
    <div class="skin-shadow"></div>
    <div class="steve" style={`--rotation: ${rotation}deg`}>
      <div class="head">
        <div class="hair-cap"></div>
        <div class="face">
          <i class="eye left"></i><i class="eye right"></i><i class="nose"></i>
          <i class="beard"></i>
        </div>
      </div>
      <div class="torso">
        <div class="shirt-neck"></div>
      </div>
      <div class="arm left-arm"><span class="hand"></span></div>
      <div class="arm right-arm"><span class="hand"></span></div>
      <div class="leg left-leg"></div>
      <div class="leg right-leg"></div>
    </div>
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
  .hero { position: relative; z-index: 2; max-width: 390px; display: flex; flex-direction: column; align-items: flex-start; }
  .tag { min-height: 30px; cursor: default; color: var(--text-dim); }
  h1 { margin: 20px 0 12px; font-size: 64px; line-height: 1; letter-spacing: -0.02em; }
  p { margin: 0; font-size: 13px; line-height: 1.8; color: var(--text-dim); }
  .actions { display: flex; gap: 10px; margin-top: 32px; }
  footer { display: flex; justify-content: space-between; margin: 0 -40px; }
  .links { display: flex; gap: 8px; }

  .skin-stage {
    position: absolute;
    z-index: 1;
    top: 3%; right: 0; bottom: 1%; width: min(48%, 470px);
    display: flex; align-items: center; justify-content: center;
    perspective: 900px; cursor: grab; touch-action: pan-y; user-select: none;
  }
  .skin-stage.dragging { cursor: grabbing; }
  .player-tag {
    position: absolute; z-index: 4; top: 10%; left: 50%;
    transform: translateX(-50%);
    padding: 9px 13px; border-radius: 9px;
    background: #bcbcbc; color: #fff;
    font-size: 19px; font-weight: 500; letter-spacing: -.02em;
    box-shadow: 0 5px 20px #0005;
    white-space: nowrap;
  }
  .player-tag::after {
    content: ''; position: absolute; left: 50%; bottom: -7px;
    width: 14px; height: 14px; background: inherit;
    transform: translateX(-50%) rotate(45deg); border-radius: 2px;
  }
  .steve {
    position: relative; width: 190px; height: 330px;
    transform-style: preserve-3d;
    transform: rotateY(var(--rotation)) rotateX(-3deg);
    transition: filter .2s ease;
    filter: drop-shadow(18px 24px 12px #0005);
    animation: steve-float 4s ease-in-out infinite;
  }
  .dragging .steve { animation: none; }
  .head {
    position: absolute; z-index: 5; top: 0; left: 57px;
    width: 76px; height: 76px;
    background: linear-gradient(90deg,#9b6749 0 8%,#bd8763 8% 92%,#805039 92%);
    border: 3px solid #553a2d; box-sizing: border-box;
    box-shadow: inset -8px 0 #80533d, inset 0 -7px #996448;
  }
  .face { position: absolute; inset: 14px 5px 7px; background: #bd8965; }
  .face .eye { position:absolute; top:22px; width:12px; height:8px; background:#fff; }
  .face .eye::after { content:''; position:absolute; right:0; top:0; width:5px; height:8px; background:#3a7180; }
  .face .left { left:7px; }.face .right { right:7px; }
  .nose { position:absolute; top:31px; left:30px; width:10px; height:10px; background:#a96e50; }
  .beard { position:absolute; left:12px; right:12px; bottom:0; height:12px; background:#79503d; }
  .hair-cap { position:absolute; z-index:2; top:0; left:0; right:0; height:18px; background:#503529; border-bottom:5px solid #67422f; }
  .torso {
    position:absolute; top:79px; left:42px; width:106px; height:112px;
    background: linear-gradient(90deg,#245a9a 0 9%,#3978b8 9% 91%,#214e83 91%);
    border:3px solid #244c76; box-sizing:border-box;
    box-shadow: inset 0 -9px #2d639e;
  }
  .shirt-neck { position:absolute; top:0; left:31px; width:38px; height:12px; background:#a87858; }
  .arm {
    position:absolute; top:82px; width:35px; height:108px;
    background:linear-gradient(90deg,#a87555 0 12%,#bd8965 12% 85%,#80543e 85%);
    border:3px solid #654532; box-sizing:border-box;
  }
  .left-arm { left:5px; transform:rotate(3deg); transform-origin:top center; }
  .right-arm { right:5px; transform:rotate(-3deg); transform-origin:top center; }
  .hand { position:absolute; bottom:0; left:0; right:0; height:25px; background:#bd8965; border-top:3px solid #8a5d44; }
  .leg {
    position:absolute; top:193px; width:48px; height:125px;
    background:linear-gradient(90deg,#263d65 0 12%,#344e7b 12% 88%,#1e3152 88%);
    border:3px solid #1d2e4a; box-sizing:border-box;
  }
  .left-leg { left:42px; }.right-leg { right:42px; }
  .leg::after { content:''; position:absolute; bottom:0; left:-3px; right:-3px; height:19px; background:#4a392e; border-top:4px solid #594638; }
  .skin-shadow {
    position:absolute; bottom:8%; left:50%; width:230px; height:34px;
    transform:translateX(-50%) rotateX(68deg);
    background:radial-gradient(ellipse,#d8dce2a8 0%,#aeb4c34d 43%,transparent 72%);
    filter:blur(5px);
  }
  .drag-hint {
    position:absolute; bottom:3%; left:50%; transform:translateX(-50%);
    color:#ffffff70; font-size:9px; font-weight:700; letter-spacing:.14em;
    opacity:0; transition:opacity .2s ease; white-space:nowrap;
  }
  .skin-stage:hover .drag-hint { opacity:1; }
  @keyframes steve-float { 0%,100% { translate:0 0; } 50% { translate:0 -7px; } }

  @media (max-width: 760px) {
    .skin-stage { right:-28px; width:48%; opacity:.88; }
    .steve { transform:scale(.8) rotateY(var(--rotation)); }
    .player-tag { font-size:15px; }
    .hero { max-width:52%; }
    h1 { font-size:52px; }
    footer { margin-left:-24px; margin-right:-24px; }
  }
  @media (prefers-reduced-motion: reduce) { .steve { animation:none; } }
</style>
