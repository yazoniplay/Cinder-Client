<script lang="ts">
  import type { Snippet } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import Minus from '@lucide/svelte/icons/minus';
  import X from '@lucide/svelte/icons/x';
  import Sidebar from './Sidebar.svelte';
  import type { NavEntry } from './nav';
  import { app, desktop, signOut, type Page } from './state.svelte';

  let { entries, children }: { entries: NavEntry[]; children: Snippet } = $props();
</script>

<div class="shell">
  <Sidebar
    {entries}
    active={app.page}
    signedIn={app.account !== null}
    onselect={(id) => ((app.page = id as Page), (app.error = ''))}
    onsignout={signOut}
  />
  <main>
    <header data-tauri-drag-region>
      {#if desktop}
        <div class="window">
          <button type="button" aria-label="Minimise" onclick={() => getCurrentWindow().minimize()}><Minus size={16} /></button>
          <button type="button" aria-label="Close" onclick={() => getCurrentWindow().close()}><X size={16} /></button>
        </div>
      {/if}
      <button type="button" class="account" onclick={() => (app.page = 'account')}>
        <span class="who">
          <strong>{app.account?.name ?? 'Not signed in'}</strong>
          <small>{app.account ? 'Offline account' : 'Add an account'}</small>
        </span>
        <span class="avatar" aria-hidden="true">{app.account?.name[0].toUpperCase() ?? '?'}</span>
      </button>
    </header>
    <div class="content">{@render children()}</div>
  </main>
</div>

<style>
  .shell { display: flex; height: 100vh; overflow: hidden; background: var(--bg) url('/background.jpg') center / cover no-repeat; }
  main { position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column; background: linear-gradient(90deg, rgb(16 14 15 / 0.92), rgb(16 14 15 / 0.74) 55%, rgb(16 14 15 / 0.55)); }
  header { height: 104px; flex: none; display: flex; justify-content: flex-end; align-items: flex-end; padding: 0 40px 16px; }
  .window { position: absolute; top: 8px; right: 10px; display: flex; gap: 2px; }
  .window button { width: 32px; height: 28px; display: grid; place-items: center; border: 0; border-radius: 6px; background: transparent; color: #8d8784; cursor: pointer; }
  .window button:hover { background: var(--pill); color: var(--text); }
  .account { display: flex; align-items: center; gap: 12px; padding: 0; border: 0; background: transparent; cursor: pointer; }
  .who { display: flex; flex-direction: column; align-items: flex-end; line-height: 1.3; }
  .who strong { font-size: 13px; font-weight: 700; }
  .who small { font-size: 12px; color: var(--text-dim); }
  .avatar { width: 42px; height: 42px; display: grid; place-items: center; border-radius: 50%; background: var(--ember); color: #21130d; font-weight: 700; }
  .content { flex: 1; min-height: 0; overflow: auto; padding: 0 80px 24px; display: flex; flex-direction: column; }
</style>
