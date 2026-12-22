<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Play from '@lucide/svelte/icons/play';
  import Settings from '@lucide/svelte/icons/settings';
  import List from '@lucide/svelte/icons/list';
  import { app, desktop } from '../state.svelte';

  const instance = $derived(app.instances[0]);

  function open(url: string) {
    if (desktop) openUrl(url);
    else window.open(url, '_blank', 'noreferrer');
  }
</script>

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
  .hero { margin: auto 0; max-width: 360px; display: flex; flex-direction: column; align-items: flex-start; }
  .tag { min-height: 30px; cursor: default; color: var(--text-dim); }
  h1 { margin: 20px 0 12px; font-size: 64px; line-height: 1; letter-spacing: -0.02em; }
  p { margin: 0; font-size: 13px; line-height: 1.8; color: var(--text-dim); }
  .actions { display: flex; gap: 10px; margin-top: 32px; }
  footer { display: flex; justify-content: space-between; margin: 0 -40px; }
  .links { display: flex; gap: 8px; }
</style>
