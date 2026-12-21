<script lang="ts">
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import Check from '@lucide/svelte/icons/check';
  import CircleDashed from '@lucide/svelte/icons/circle-dashed';
  import Cpu from '@lucide/svelte/icons/cpu';
  import HardDrive from '@lucide/svelte/icons/hard-drive';
  import Layers3 from '@lucide/svelte/icons/layers-3';
  import Play from '@lucide/svelte/icons/play';

  const setup = [
    { label: 'Game files', detail: 'Minecraft 1.21.4', icon: HardDrive, state: 'Not installed' },
    { label: 'Java runtime', detail: 'Java 21', icon: Cpu, state: 'Not installed' },
    { label: 'Cinder client', detail: 'Fabric 0.16.10', icon: Layers3, state: 'Not installed' }
  ];
</script>

<svelte:head>
  <title>Play · Cinder</title>
  <meta name="description" content="Your Minecraft setup, ready when you are." />
</svelte:head>

<div class="page">
  <header class="page-heading">
    <div>
      <div class="eyebrow"><span class="eyebrow-line"></span> THE CINDER EXPERIENCE</div>
      <h1>Make room for <span>another world.</span></h1>
      <p class="intro">Your Minecraft setup, without the busywork.</p>
    </div>
    <div class="edition">
      <span class="edition-mark"><CircleDashed size={15} strokeWidth={1.8} /></span>
      <span><strong>JAVA EDITION</strong><small>Windows · Desktop</small></span>
    </div>
  </header>

  <section class="hero" aria-label="Cinder launcher welcome">
    <div class="hero-copy">
      <div class="hero-kicker"><span class="live-dot"></span> YOUR NEXT SESSION STARTS HERE</div>
      <h2>One click<br />closer to <em>playing.</em></h2>
      <p class="hero-description">A cleaner way to manage your Minecraft worlds, mods and game profiles. Everything in its place.</p>
      <div class="hero-actions">
        <button class="play-button" type="button" disabled aria-describedby="play-status">
          <Play size={17} fill="currentColor" />
          <span>Play</span>
          <span class="button-arrow"><ArrowRight size={16} /></span>
        </button>
        <span id="play-status" class="button-note">Available after setup</span>
      </div>
      <div class="hero-version">
        <span>SELECTED PROFILE</span>
        <strong>Minecraft 1.21.4</strong>
        <i></i>
        <strong>Fabric 0.16.10</strong>
      </div>
    </div>

    <div class="world-art" aria-hidden="true">
      <div class="art-label"><span>01</span> THE OVERWORLD</div>
      <svg class="landscape" viewBox="0 0 900 600" preserveAspectRatio="xMidYMid slice" role="presentation">
        <defs>
          <linearGradient id="sky" x1="0" y1="0" x2="0.9" y2="1">
            <stop offset="0" stop-color="#553326" />
            <stop offset=".48" stop-color="#b65c32" />
            <stop offset="1" stop-color="#ed9850" />
          </linearGradient>
          <linearGradient id="horizon" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#a95a37" />
            <stop offset="1" stop-color="#412b27" />
          </linearGradient>
          <linearGradient id="front" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#564238" />
            <stop offset="1" stop-color="#201d1c" />
          </linearGradient>
          <pattern id="grid" width="46" height="46" patternUnits="userSpaceOnUse">
            <path d="M46 0H0V46" fill="none" stroke="#f8d3ad" stroke-opacity=".08" stroke-width="1" />
          </pattern>
        </defs>
        <rect width="900" height="600" fill="url(#sky)" />
        <circle cx="650" cy="170" r="82" fill="#ffd7a3" opacity=".8" />
        <circle cx="650" cy="170" r="108" fill="none" stroke="#ffd7a3" stroke-opacity=".12" stroke-width="2" />
        <path d="M0 310 120 210 206 290 320 155 450 300 560 205 675 300 790 185 900 275V600H0Z" fill="#704337" opacity=".7" />
        <path d="M0 380 150 280 250 355 390 245 515 360 650 265 780 360 900 285V600H0Z" fill="url(#horizon)" />
        <path d="M0 430 140 370 250 415 380 330 520 420 660 350 780 415 900 355V600H0Z" fill="#47342e" />
        <path d="M0 465 120 430 235 468 360 405 500 465 640 405 790 460 900 420V600H0Z" fill="url(#front)" />
        <g opacity=".95">
          <path d="M520 362h58v-44h-58zM532 318v-48h34v48M542 270v-38h14v38" fill="#342b29" />
          <path d="M514 362h70v9h-70zM528 318h42v8h-42zM538 270h22v7h-22z" fill="#c47b4b" />
          <rect x="540" y="338" width="13" height="24" fill="#e99a5c" opacity=".8" />
          <path d="M535 232h28l-14-20z" fill="#d58a55" />
        </g>
        <g>
          <path d="M90 424h52v-34H90zM100 390v-40h32v40" fill="#272522" />
          <path d="M84 424h64v8H84zM96 390h40v7H96z" fill="#8d5c3d" />
          <rect x="111" y="402" width="10" height="22" fill="#e5a56d" />
          <path d="M720 390h42v-30h-42zM728 360v-35h26v35" fill="#2c2925" />
          <path d="M714 390h54v8h-54zM724 360h34v7h-34z" fill="#a16b43" />
          <rect x="735" y="372" width="9" height="18" fill="#e6a56c" />
        </g>
        <path d="M0 500 150 468 275 500 390 454 530 510 670 460 810 505 900 475V600H0Z" fill="#272322" />
        <path d="M0 520 180 500 310 530 470 492 620 540 760 500 900 530V600H0Z" fill="#1e1b1a" />
        <path d="M0 0h900v600H0z" fill="url(#grid)" />
        <path d="M0 0h900v600H0z" fill="none" stroke="#f8d3ad" stroke-opacity=".12" stroke-width="2" />
      </svg>
      <div class="art-caption"><span class="caption-square"></span><span>BUILT FOR THE WAY YOU PLAY</span></div>
    </div>
  </section>

  <section class="setup-section">
    <div class="section-heading">
      <div>
        <div class="eyebrow">YOUR CONFIGURATION</div>
        <h3>Ready when you are.</h3>
      </div>
      <span class="setup-count"><CircleDashed size={14} /> SETUP INCOMPLETE</span>
    </div>
    <div class="setup-grid">
      {#each setup as item, i}
        <article class="setup-item">
          <div class="setup-icon"><svelte:component this={item.icon} size={18} strokeWidth={1.7} /></div>
          <div class="setup-info">
            <span class="setup-label">{item.label}</span>
            <strong>{item.detail}</strong>
            <small><span class="status-dot"></span>{item.state}</small>
          </div>
          <span class="step-number">0{i + 1}</span>
        </article>
      {/each}
    </div>
    <div class="setup-foot">
      <span><Check size={14} /> Your profile is saved locally on this device.</span>
      <span>INSTALLATION SERVICES ARE BEING CONNECTED</span>
    </div>
  </section>
</div>

<style>
  .page { width: min(100%, 1320px); margin: 0 auto; padding: 6px 0 36px; }
  .page-heading { display: flex; justify-content: space-between; align-items: flex-end; gap: 24px; margin: 4px 0 28px; }
  .eyebrow { display: flex; align-items: center; gap: 9px; color: #b7a69a; font-size: 10px; font-weight: 700; letter-spacing: .16em; }
  .eyebrow-line { width: 18px; height: 1px; background: var(--ember); }
  h1 { margin: 11px 0 5px; font-size: clamp(27px, 3vw, 39px); line-height: 1.1; letter-spacing: -.055em; font-weight: 700; }
  h1 span { color: #d3a184; }
  .intro { margin: 0; color: var(--text-dim); font-size: 14px; }
  .edition { display: flex; align-items: center; gap: 10px; padding: 10px 13px; border: 1px solid var(--line); background: #191613; border-radius: 5px; }
  .edition-mark { width: 32px; height: 32px; display: grid; place-items: center; color: var(--ember); background: #302019; border-radius: 4px; }
  .edition strong, .edition small { display: block; }
  .edition strong { font-size: 10px; letter-spacing: .1em; }
  .edition small { color: var(--text-dim); font-size: 11px; margin-top: 2px; }
  .hero { min-height: 390px; position: relative; overflow: hidden; display: grid; grid-template-columns: minmax(330px, .92fr) 1.08fr; border: 1px solid #4a3024; border-radius: 7px; background: #211916; }
  .hero-copy { position: relative; z-index: 2; padding: clamp(28px, 4vw, 54px); display: flex; flex-direction: column; align-items: flex-start; }
  .hero-kicker { display: flex; align-items: center; gap: 9px; color: #d2a58b; font-size: 9px; font-weight: 700; letter-spacing: .15em; }
  .live-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--ember); box-shadow: 0 0 0 4px #ff6a1f20; }
  h2 { margin: 25px 0 13px; font-size: clamp(38px, 4.7vw, 62px); line-height: .98; letter-spacing: -.065em; font-weight: 700; }
  h2 em { color: #ff9a61; font-style: normal; }
  .hero-description { max-width: 345px; margin: 0; color: #b7a69a; font-size: 13px; line-height: 1.75; }
  .hero-actions { display: flex; align-items: center; gap: 14px; margin-top: 29px; }
  .play-button { display: flex; align-items: center; gap: 11px; height: 46px; padding: 0 15px; border: 0; border-radius: 4px; background: var(--ember); color: #1d120d; font-weight: 700; font-size: 13px; opacity: .58; cursor: not-allowed; }
  .button-arrow { display: grid; place-items: center; margin-left: 12px; }
  .button-note { color: #9c897d; font-size: 11px; }
  .hero-version { display: flex; align-items: center; flex-wrap: wrap; gap: 9px; margin-top: auto; padding-top: 27px; color: #e6d6c9; font-size: 11px; }
  .hero-version span { color: #9f8b7f; font-size: 9px; font-weight: 700; letter-spacing: .1em; margin-right: 5px; }
  .hero-version i { width: 3px; height: 3px; border-radius: 50%; background: var(--ember); }
  .world-art { position: relative; min-height: 390px; overflow: hidden; background: #704337; }
  .world-art::before { content: ''; position: absolute; z-index: 1; inset: 0 auto 0 0; width: 28%; background: linear-gradient(90deg, #211916 0%, #21191600 100%); pointer-events: none; }
  .landscape { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .art-label { position: absolute; z-index: 2; top: 22px; right: 24px; color: #f0c4a4; font-size: 9px; font-weight: 700; letter-spacing: .14em; }
  .art-label span { color: #ff9a61; margin-right: 9px; }
  .art-caption { position: absolute; z-index: 2; right: 24px; bottom: 22px; display: flex; align-items: center; gap: 9px; color: #f0c4a4; font-size: 9px; letter-spacing: .13em; font-weight: 700; }
  .caption-square { width: 7px; height: 7px; background: var(--ember); }
  .setup-section { margin-top: 34px; }
  .section-heading { display: flex; align-items: flex-end; justify-content: space-between; gap: 20px; margin-bottom: 15px; }
  h3 { margin: 6px 0 0; font-size: 21px; letter-spacing: -.035em; }
  .setup-count { display: flex; align-items: center; gap: 7px; color: #b79b87; font-size: 9px; font-weight: 700; letter-spacing: .1em; }
  .setup-count :global(svg) { color: var(--ember); }
  .setup-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
  .setup-item { min-width: 0; min-height: 100px; display: flex; align-items: flex-start; gap: 13px; position: relative; padding: 17px; border: 1px solid var(--line); border-radius: 5px; background: #1a1715; }
  .setup-icon { width: 35px; height: 35px; flex: none; display: grid; place-items: center; border: 1px solid #463027; border-radius: 4px; color: #d98b5f; background: #2a201b; }
  .setup-info { min-width: 0; display: flex; flex-direction: column; align-items: flex-start; }
  .setup-label { color: #aa9b90; font-size: 11px; }
  .setup-info strong { margin-top: 2px; font-size: 13px; font-weight: 600; }
  .setup-info small { display: flex; align-items: center; gap: 6px; margin-top: 7px; color: #95877d; font-size: 10px; }
  .status-dot { width: 5px; height: 5px; border-radius: 50%; background: #9b7460; }
  .step-number { margin-left: auto; color: #6e5e53; font-size: 10px; font-weight: 700; letter-spacing: .08em; }
  .setup-foot { display: flex; justify-content: space-between; gap: 14px; margin-top: 14px; color: #8e8178; font-size: 10px; }
  .setup-foot span:first-child { display: flex; align-items: center; gap: 7px; }
  .setup-foot :global(svg) { color: #bd8869; }
  .setup-foot span:last-child { letter-spacing: .09em; font-size: 9px; }
  @media (max-width: 900px) {
    .hero { grid-template-columns: 1fr; }
    .hero-copy { min-height: 355px; }
    .world-art { position: absolute; inset: 0 0 0 38%; opacity: .38; }
    .world-art::before { width: 100%; background: linear-gradient(90deg, #211916 0%, #211916aa 60%, #21191630 100%); }
    .setup-grid { grid-template-columns: 1fr; }
    .setup-item { min-height: 82px; }
  }
  @media (max-width: 600px) {
    .page-heading { align-items: flex-start; flex-direction: column; }
    .edition { display: none; }
    .hero-copy { padding: 27px 22px; }
    h2 { font-size: 44px; }
    .world-art { inset: 0 0 0 15%; opacity: .28; }
    .hero-version { gap: 7px; }
    .setup-foot { flex-direction: column; }
  }
</style>
