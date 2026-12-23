<script lang="ts">
  import { app, setMotion, setCompactMode, setShowBackground, saveLauncherSettings } from '../state.svelte';

  let saved = $state(false);

  async function save(event: SubmitEvent) {
    event.preventDefault();
    saved = false;
    await saveLauncherSettings({ ...app.settings });
    saved = !app.error;
  }
</script>

<div class="page">
  <h1 class="page-title">Settings</h1>
  {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

  <section>
    <h2 class="section-title">Game</h2>
    <form class="panel rows" onsubmit={save} oninput={() => (saved = false)}>
      <label class="row">
        <div><strong>Memory</strong><small>Maximum for Minecraft, 512 to 2048 MB.</small></div>
        <span class="unit"><input class="field memory" type="number" min="512" max="2048" step="256" bind:value={app.settings.memory_mb} /> MB</span>
      </label>
      <label class="row">
        <div><strong>Java executable</strong><small>Leave empty and Cinder manages Java for you.</small></div>
        <input class="field path" value={app.settings.java_path ?? ''} placeholder="Automatic" spellcheck="false" oninput={(event) => (app.settings.java_path = event.currentTarget.value || null)} />
      </label>
      <div class="row end">
        {#if saved}<small role="status">Saved</small>{/if}
        <button class="btn primary" type="submit">Save</button>
      </div>
    </form>
  </section>

  <section>
    <h2 class="section-title">Launcher</h2>
    <div class="panel rows">
      <label class="row">
        <div><strong>Animations</strong><small>Off by default to keep older PCs smooth.</small></div>
        <input type="checkbox" checked={app.motion} onchange={(event) => setMotion(event.currentTarget.checked)} />
      </label>
      <label class="row">
        <div><strong>Compact layout</strong><small>Tighter spacing.</small></div>
        <input type="checkbox" checked={app.compactMode} onchange={(event) => setCompactMode(event.currentTarget.checked)} />
      </label>
      <label class="row">
        <div><strong>Home artwork</strong><small>Show the background picture on Home.</small></div>
        <input type="checkbox" checked={app.showBackground} onchange={(event) => setShowBackground(event.currentTarget.checked)} />
      </label>
    </div>
  </section>
</div>

<style>
  .page { display: flex; width: 100%; max-width: 720px; flex-direction: column; gap: 22px; }
  h2 { margin-bottom: 8px; }
  .unit { display: flex; align-items: center; gap: 8px; color: var(--text-dim); font-size: 12px; }
  .memory { width: 100px; }
  .path { width: 270px; }
  .end { justify-content: flex-end; }
  input[type='checkbox'] { width: 18px; height: 18px; accent-color: var(--ember); }
</style>
