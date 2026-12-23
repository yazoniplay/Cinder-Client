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
  .shell { display: flex; height: 100vh; overflow: hidden; background: var(--bg); }
  main { display: flex; flex: 1; min-width: 0; flex-direction: column; }
  header { display: flex; flex: none; height: 72px; align-items: center; justify-content: flex-end; gap: 16px; padding: 0 12px 0 24px; }
  .account { order: 1; display: flex; align-items: center; gap: 10px; margin-right: 14px; padding: 0; border: 0; background: transparent; cursor: pointer; }
  .window { order: 2; align-self: flex-start; display: flex; margin-top: 8px; }
  .window button { display: grid; width: 34px; height: 28px; place-items: center; border: 0; border-radius: 6px !important; background: transparent; color: var(--text-dim); cursor: pointer; }
  .window button:hover { background: var(--raised); color: var(--text); }
  .who { display: flex; flex-direction: column; align-items: flex-end; line-height: 1.3; }
  .who strong { font-size: 13px; }
  .who small { color: var(--text-dim); font-size: 12px; }
  .avatar { display: grid; width: 38px; height: 38px; place-items: center; border-radius: 50%; background: var(--raised); font-weight: 800; }
  .account:hover .avatar { background: #303238; }
  .content { display: flex; flex: 1; min-height: 0; flex-direction: column; overflow: auto; padding: 0 26px 24px 24px; }
</style>
