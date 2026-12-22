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
  .shell { position: relative; isolation: isolate; display: flex; height: 100vh; overflow: hidden; background: var(--bg) url('/background.jpg') center / cover no-repeat; }
  .shell::before { content: ''; position: absolute; z-index: 0; inset: -8%; pointer-events: none; background: radial-gradient(ellipse at 76% 32%, rgb(255 94 25 / .19), transparent 34%), radial-gradient(ellipse at 24% 84%, rgb(155 63 20 / .13), transparent 38%); filter: blur(26px); }
  .shell::after { content: ''; position: absolute; z-index: 0; inset: 0; pointer-events: none; background: linear-gradient(115deg, transparent 30%, rgb(255 255 255 / .025) 49%, transparent 62%); background-size: 220% 100%; animation: shell-light-pass 18s ease-in-out infinite; }
  @keyframes shell-light-pass { 0%,35% { background-position: 180% 0; } 75%,100% { background-position: -40% 0; } }
  .rail, main { position: relative; z-index: 1; }
  main { position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column; background: linear-gradient(90deg, rgb(16 14 15 / 0.92), rgb(16 14 15 / 0.74) 55%, rgb(16 14 15 / 0.55)); }
  header { animation: cinder-rise 650ms 80ms var(--motion-spring) both; height: 104px; flex: none; display: flex; justify-content: flex-end; align-items: flex-end; padding: 0 40px 16px; }
  .window { position: absolute; top: 8px; right: 10px; display: flex; gap: 2px; }
  .window button { transition: transform 180ms var(--motion-spring), background 180ms ease, color 180ms ease; width: 32px; height: 28px; display: grid; place-items: center; border: 0; border-radius: 6px; background: transparent; color: #8d8784; cursor: pointer; }
  .window button:hover { background: var(--pill); color: var(--text); transform: translateY(-1px) scale(1.08); }\n  .window button:active { transform: scale(.9); }
  .account { transition: transform 250ms var(--motion-spring); display: flex; align-items: center; gap: 12px; padding: 0; border: 0; background: transparent; cursor: pointer; }
  .who { display: flex; flex-direction: column; align-items: flex-end; line-height: 1.3; }
  .who strong { font-size: 13px; font-weight: 700; }
  .who small { font-size: 12px; color: var(--text-dim); }
  .avatar { transition: transform 280ms var(--motion-spring), box-shadow 280ms ease; width: 42px; height: 42px; display: grid; place-items: center; border-radius: 50%; background: var(--ember); color: #21130d; font-weight: 700; }
  .account:hover .avatar { transform: rotate(-8deg) scale(1.08); box-shadow: 0 0 0 5px rgb(255 106 31 / .16); }\n  .content { flex: 1; min-height: 0; overflow: auto; padding: 0 80px 24px; display: flex; flex-direction: column; }
</style>
