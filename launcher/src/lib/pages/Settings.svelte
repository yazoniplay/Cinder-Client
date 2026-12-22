<script lang="ts">
  import { app, setMotion, setCompactMode, setShowBackground, saveLauncherSettings } from '../state.svelte';
  import { fly } from 'svelte/transition';

  function save(event: SubmitEvent) {
    event.preventDefault();
    saveLauncherSettings({ ...app.settings });
  }
</script>

<header in:fly={{ y: 8, duration: app.motion ? 240 : 0 }}>
  <p class="eyebrow">LAUNCHER</p>
  <h2>Settings</h2>
  <p class="intro">Configure the launcher and Minecraft runtime.</p>
</header>

{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

<form class="settings" onsubmit={save}>
  <section class="setting-row">
    <div><strong>Memory allocation</strong><small>Maximum memory available to Minecraft.</small></div>
    <label class="memory"><input type="number" min="512" max="2048" step="256" bind:value={app.settings.memory_mb} /> <span>MB</span></label>
  </section>
  <section class="setting-row">
    <div><strong>Java executable</strong><small>Leave blank to let Cinder manage the required Java runtime automatically.</small></div>
    <input class="java-path" value={app.settings.java_path ?? ''} placeholder="Automatic Java runtime" spellcheck="false" oninput={(event) => app.settings.java_path = event.currentTarget.value || null} />
  </section>
  <section class="setting-row">
    <div><strong>Interface animations</strong><small>Enable page transitions and motion effects. Disabled by default for low-end PCs.</small></div>
    <input class="toggle" type="checkbox" checked={app.motion} onchange={(event) => setMotion(event.currentTarget.checked)} />
  </section>
  <section class="setting-row">
    <div><strong>Compact layout</strong><small>Reduce spacing in the instance library and launcher panels.</small></div>
    <input class="toggle" type="checkbox" checked={app.compactMode} onchange={(event) => setCompactMode(event.currentTarget.checked)} />
  </section>
  <section class="setting-row">
    <div><strong>Background artwork</strong><small>Turn off the launcher background image to reduce visual effects.</small></div>
    <input class="toggle" type="checkbox" checked={app.showBackground} onchange={(event) => setShowBackground(event.currentTarget.checked)} />
  </section>
  <div class="footer"><span>Settings are stored locally on this PC.</span><button class="pill primary" type="submit">SAVE SETTINGS</button></div>
</form>

<style>
  header { margin:8px 0 25px; }
  .eyebrow { margin:0 0 6px; color:var(--ember); font-size:10px; font-weight:800; letter-spacing:.15em; }
  h2 { margin:0; font-size:34px; letter-spacing:-.04em; }
  .intro { margin:6px 0 0; color:var(--text-dim); font-size:13px; }
  .settings { max-width:760px; border:1px solid var(--line); border-radius:16px; background:var(--panel); padding:0 18px; }
  .setting-row { display:flex; align-items:center; justify-content:space-between; gap:24px; min-height:84px; border-bottom:1px solid var(--line); }
  .setting-row > div { display:flex; flex-direction:column; gap:5px; }
  strong { font-size:13px; }
  small { max-width:440px; color:var(--text-dim); font-size:11px; line-height:1.5; }
  .memory { display:flex; align-items:center; gap:7px; color:var(--text-dim); font-size:11px; }
  input[type="number"],.java-path { width:190px; min-width:0; padding:9px 10px; border:1px solid var(--line); border-radius:9px; color:var(--text); background:rgb(0 0 0 / .18); font:inherit; font-size:12px; }
  .java-path { width:270px; }
  .toggle { width:18px; height:18px; accent-color:var(--ember); }
  .footer { display:flex; align-items:center; justify-content:space-between; gap:12px; padding:15px 0; }
  .footer span { color:var(--text-dim); font-size:10px; }
  @media (max-width:680px) { .setting-row { align-items:flex-start; flex-direction:column; justify-content:center; gap:10px; padding:14px 0; } .java-path { width:100%; } .footer { align-items:flex-start; flex-direction:column; } }
</style>
