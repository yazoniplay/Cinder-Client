<script lang="ts">
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import Play from '@lucide/svelte/icons/play';
  import Settings2 from '@lucide/svelte/icons/settings-2';
  import List from '@lucide/svelte/icons/list';
</script>

<svelte:head>
  <title>Play · Cinder</title>
  <meta name="description" content="Your Minecraft world starts here." />
</svelte:head>

<div class="play-page">
  <div class="back-link"><span class="back-dot"></span> YOUR MINECRAFT LAUNCHER</div>
  <section class="intro">
    <div class="eyebrow">MINECRAFT JAVA EDITION <span></span> CINDER CLIENT</div>
    <h1>CINDER<span>.</span></h1>
    <p class="description">Your worlds. Your mods. Your way to play.<br />Everything you need, ready in one place.</p>
    <div class="actions">
      <button class="primary-action" type="button" disabled title="Play becomes available after an instance is installed">
        <Play size={17} fill="currentColor" />
        <span>PLAY</span>
        <ArrowRight size={15} class="arrow" />
      </button>
      <button class="secondary-action" type="button" disabled title="Instance settings are coming soon">
        <Settings2 size={16} />
        <span>CONFIGURE</span>
      </button>
    </div>
    <div class="profile-line">
      <span class="profile-label">DEFAULT INSTANCE</span>
      <span class="profile-name">Not installed yet</span>
      <span class="profile-divider"></span>
      <span class="profile-meta">Minecraft Java</span>
    </div>
  </section>

  <footer class="bottom-bar">
    <button class="mods-link" type="button" disabled title="Mod manager is coming soon"><List size={14} /><span>MOD LIBRARY</span><span class="soon">COMING SOON</span></button>
    <div class="bottom-note"><span class="ember-square"></span> BUILT FOR YOUR NEXT WORLD</div>
  </footer>
</div>

<style>
  .play-page { position: relative; width: 100%; min-height: 100%; display: flex; flex-direction: column; justify-content: center; padding: 12px 0 0; }
  .intro { width: min(590px, 100%); margin-top: -22px; }
  .back-link { position: absolute; top: 8.5%; left: 0; display: flex; align-items: center; gap: 9px; color: #c1b6ae; font-size: 12px; font-weight: 700; letter-spacing: .12em; animation: cinder-rise 680ms 260ms var(--motion-spring) both; }
  .back-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--ember); box-shadow: 0 0 0 4px rgb(255 106 31 / .12); }
  .eyebrow { display: flex; align-items: center; gap: 10px; color: #b6a9a0; font-size: 12px; font-weight: 700; letter-spacing: .16em; animation: cinder-rise 720ms 320ms var(--motion-spring) both; }
  .eyebrow span { width: 4px; height: 4px; border-radius: 50%; background: var(--ember); }
  h1 { margin: 18px 0 10px; color: #f6f1ed; font-size: clamp(68px, 9vw, 112px); font-weight: 700; line-height: .9; letter-spacing: -.075em; text-shadow: 0 8px 35px rgb(0 0 0 / .28); transform-origin: left center; animation: cinder-rise 900ms 380ms var(--motion-spring) both; }
  h1 span { color: var(--ember); }
  .description { margin: 21px 0 0; color: #b8ada6; font-size: 13px; line-height: 1.9; letter-spacing: .015em; animation: cinder-rise 760ms 470ms var(--motion-spring) both; }
  .actions { display: flex; align-items: center; gap: 12px; margin-top: 30px; animation: cinder-rise 760ms 560ms var(--motion-spring) both; }
  .primary-action, .secondary-action { position: relative; isolation: isolate; overflow: hidden; height: 45px; display: inline-flex; align-items: center; justify-content: center; gap: 10px; padding: 0 17px; border: 1px solid transparent; border-radius: 999px; font-size: 12px; font-weight: 700; letter-spacing: .1em; }
  .primary-action { min-width: 137px; color: #21130d; background: var(--ember); opacity: .78; }
  .primary-action :global(.arrow) { margin-left: 9px; transition: transform 340ms var(--motion-spring); }
  .primary-action:not(:disabled), .secondary-action:not(:disabled), .mods-link:not(:disabled) { cursor: pointer; transition: transform 340ms var(--motion-spring), background 240ms ease, border-color 240ms ease; }
  .primary-action:not(:disabled)::after { content: ''; position: absolute; z-index: -1; inset: 0; background: linear-gradient(105deg, transparent 38%, rgb(255 255 255 / .28) 50%, transparent 62%); transform: translateX(-120%); transition: transform 720ms var(--motion-smooth); }
  .primary-action:not(:disabled):hover { transform: translateY(-2px) scale(1.025); background: #ff7b37; }
  .primary-action:not(:disabled):hover::after { transform: translateX(120%); }
  .primary-action:not(:disabled):hover :global(.arrow) { transform: translateX(3px); }
  .primary-action:not(:disabled):active, .secondary-action:not(:disabled):active { transform: translateY(0) scale(.965); transition-duration: 100ms; }
  .secondary-action { color: #e2d9d3; border-color: rgb(255 255 255 / .1); background: rgb(35 32 32 / .62); }
  .secondary-action:not(:disabled):hover { transform: translateY(-2px); background: rgb(54 47 43 / .85); border-color: rgb(255 255 255 / .18); }
  button:disabled { cursor: not-allowed; }
  .profile-line { display: flex; align-items: center; flex-wrap: wrap; gap: 11px; margin-top: 36px; color: #d7cbc3; font-size: 12px; animation: cinder-rise 760ms 650ms var(--motion-spring) both; }
  .profile-label { color: #9a8d85; font-size: 12px; font-weight: 700; letter-spacing: .12em; }
  .profile-name { font-weight: 600; }
  .profile-divider { width: 3px; height: 3px; border-radius: 50%; background: var(--ember); }
  .profile-meta { color: #a99c94; }
  .bottom-bar { position: absolute; right: 0; bottom: 17px; left: 0; display: flex; align-items: center; justify-content: space-between; animation: cinder-rise 760ms 760ms var(--motion-spring) both; }
  .mods-link { display: inline-flex; align-items: center; gap: 9px; min-height: 34px; padding: 0 13px; border: 1px solid rgb(255 255 255 / .06); border-radius: 999px; color: #c3b9b2; background: rgb(29 27 27 / .7); font-size: 12px; font-weight: 700; letter-spacing: .08em; }
  .mods-link:not(:disabled):hover { transform: translateY(-2px); background: rgb(49 43 39 / .88); }
  .soon { margin-left: 5px; color: #8f8178; font-size: 12px; }
  .bottom-note { display: flex; align-items: center; gap: 8px; color: #a99b92; font-size: 12px; font-weight: 700; letter-spacing: .13em; }
  .ember-square { width: 6px; height: 6px; background: var(--ember); }
  @media (max-width: 700px) {
    .play-page { padding-top: 28px; }
    .back-link { top: 5%; font-size: 12px; }
    h1 { font-size: clamp(58px, 17vw, 86px); }
    .description { font-size: 12px; }
    .bottom-bar { align-items: flex-start; flex-direction: column; gap: 14px; }
  }
</style>
