<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { app, loadReleases, playVersion } from '../state.svelte';
  import { families, hasFabric, type Family } from '../versions';

  let fabric = $state(true);
  let picked = $state<Record<string, string>>({});

  const lines = $derived(families(app.releases));
  const busy = $derived(!!app.launchingInstanceId || !!app.installingInstanceId);
  let starting = $state('');

  $effect(() => {
    loadReleases();
  });

  async function play(family: string, version: string) {
    starting = family;
    try {
      await playVersion(version, fabric && hasFabric(family));
    } finally {
      starting = '';
    }
  }

  const chosen = (line: Family) => picked[line.id] ?? line.versions[0];

  // Each card shows a different part of the artwork.
  const crop = (index: number) => `${(index * 37) % 100}% ${(index * 61) % 100}%`;
</script>

<div class="page">
  <header>
    <h1 class="page-title">Versions</h1>
    <div class="switch" role="group" aria-label="Mod loader">
      <button type="button" aria-pressed={fabric} onclick={() => (fabric = true)}>Fabric</button>
      <button type="button" aria-pressed={!fabric} onclick={() => (fabric = false)}>Vanilla</button>
    </div>
  </header>

  {#if app.error}
    <p class="error" role="alert">{app.error}</p>
    {#if !lines.length}<button class="btn" type="button" onclick={loadReleases}>Try again</button>{/if}
  {:else if app.launchMessage}
    <p class="muted" role="status">{app.launchMessage}</p>
  {:else if !lines.length}
    <p class="muted" role="status">Loading versions…</p>
  {/if}

  <div class="grid">
    {#each lines as line, index (line.id)}
      <article>
        <div class="art" style:background-position={crop(index)} aria-hidden="true"></div>
        <select value={chosen(line)} onchange={(event) => (picked[line.id] = event.currentTarget.value)} aria-label="{line.id} release">
          {#each line.versions as release (release)}
            <option value={release}>{release}</option>
          {/each}
        </select>
        <strong aria-hidden="true">{line.id}</strong>
        <div class="foot">
          <span>{fabric && hasFabric(line.id) ? 'Fabric' : 'Vanilla'}</span>
          <button class="btn primary" type="button" disabled={busy || starting !== ''} onclick={() => (app.account ? play(line.id, chosen(line)) : (app.page = 'account'))} aria-label="Play {chosen(line)}">
            <FluentIcon name="play" size={13} />
            {starting === line.id ? 'Starting…' : 'Play'}
          </button>
        </div>
      </article>
    {/each}
  </div>
</div>

<style>
  .page { display: flex; flex-direction: column; gap: 14px; }
  header { display: flex; align-items: center; justify-content: space-between; }
  .switch { display: flex; gap: 2px; padding: 3px; border-radius: 999px; background: var(--surface); }
  .switch button { padding: 5px 16px; border: 0; border-radius: 999px !important; background: none; color: var(--text-dim); font-size: 13px; font-weight: 700; cursor: pointer; }
  .switch button[aria-pressed='true'] { background: var(--raised); color: var(--text); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 12px; }
  article { position: relative; display: flex; height: 150px; flex-direction: column; align-items: flex-start; justify-content: space-between; overflow: hidden; padding: 10px; border: 1px solid var(--line); border-radius: 12px; isolation: isolate; }
  article:hover, article:focus-within { border-color: var(--ember); }
  .art { position: absolute; inset: 0; z-index: -1; background-image: url('/background.jpg'); background-size: 260%; opacity: 0.34; }
  article:hover .art, article:focus-within .art { opacity: 0.6; }
  select { height: 28px; padding: 0 8px; border: 0; border-radius: 7px !important; background: rgb(10 9 10 / 0.8); color: var(--text); font: inherit; font-size: 12px; font-weight: 700; }
  article > strong { align-self: center; font-size: 34px; font-weight: 800; letter-spacing: -0.02em; }
  .foot { display: flex; width: 100%; align-items: center; justify-content: space-between; }
  .foot span { color: #cfcac7; font-size: 12px; font-weight: 650; }
  .foot .btn { min-height: 30px; padding: 0 14px; }
</style>
