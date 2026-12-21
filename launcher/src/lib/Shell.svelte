<script lang="ts">
  import type { Snippet } from 'svelte';
  import CircleHelp from '@lucide/svelte/icons/circle-help';
  import Sidebar from './Sidebar.svelte';
  import type { NavEntry } from './nav';

  let {
    entries,
    active,
    onselect,
    children
  }: {
    entries: NavEntry[];
    active: string;
    onselect: (id: string) => void;
    children: Snippet;
  } = $props();
</script>

<div class="shell">
  <Sidebar {entries} {active} {onselect} />
  <main>
    <header class="topbar">
      <div class="breadcrumb"><span>CINDER</span><i></i><strong>LAUNCHER</strong></div>
      <div class="topbar-right">
        <span class="build-status"><span></span> EARLY ACCESS</span>
        <div class="topbar-divider"></div>
        <span class="platform">WINDOWS DESKTOP</span>
        <CircleHelp size={16} strokeWidth={1.7} />
      </div>
    </header>
    <div class="content">{@render children()}</div>
  </main>
</div>

<style>
  .shell { display: flex; height: 100vh; min-height: 0; overflow: hidden; background: var(--bg); }
  main { display: flex; flex: 1; min-width: 0; min-height: 0; flex-direction: column; }
  .topbar { height: 58px; flex: none; display: flex; align-items: center; justify-content: space-between; padding: 0 30px; border-bottom: 1px solid var(--line); background: #171411; }
  .breadcrumb, .topbar-right { display: flex; align-items: center; gap: 11px; }
  .breadcrumb { color: #82776e; font-size: 9px; font-weight: 700; letter-spacing: .15em; }
  .breadcrumb i { width: 3px; height: 3px; border-radius: 50%; background: var(--ember); }
  .breadcrumb strong { color: #d9cec5; font-weight: 700; }
  .topbar-right { color: #92867d; }
  .build-status { display: flex; align-items: center; gap: 7px; color: #c3a18a; font-size: 9px; font-weight: 700; letter-spacing: .1em; }
  .build-status span { width: 6px; height: 6px; border-radius: 50%; background: var(--ember); }
  .topbar-divider { height: 16px; width: 1px; background: var(--line); }
  .platform { font-size: 9px; letter-spacing: .1em; }
  .content { flex: 1; min-height: 0; overflow-y: auto; padding: 30px clamp(22px, 3vw, 46px) 0; }
  @media (max-width: 700px) {
    .topbar { height: 52px; padding: 0 18px; }
    .platform, .topbar-divider { display: none; }
    .content { padding: 23px 18px 0; }
  }
</style>
