<script lang="ts">
  import type { Snippet } from 'svelte';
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
  <div class="backdrop" aria-hidden="true"></div>
  <Sidebar {entries} {active} {onselect} />
  <main>
    <header class="topbar">
      <div class="account">
        <span class="account-copy"><strong>LOCAL PROFILE</strong><small>Account not connected</small></span>
        <span class="avatar" aria-hidden="true"><i></i><b></b></span>
      </div>
    </header>
    <div class="content">{@render children()}</div>
  </main>
</div>

<style>
  .shell { position: relative; isolation: isolate; display: flex; width: 100%; height: 100vh; min-height: 0; overflow: hidden; background: #100e0d; }
  .backdrop { position: absolute; z-index: -2; inset: -10px; background: url('https://media2.9minecraft.net/wall/golden-sunbeams-through-tall-spruce-trees/golden-sunbeams-through-tall-spruce-trees-3840x2160.jpg') center 53% / cover no-repeat; transform: scale(1.025); animation: cinder-world-arrive 1.45s var(--motion-smooth) both; }
  .backdrop::after { content: ''; position: absolute; inset: 0; background: linear-gradient(90deg, rgb(13 12 12 / .94) 0%, rgb(13 12 12 / .76) 42%, rgb(13 12 12 / .67) 100%), linear-gradient(0deg, rgb(10 9 9 / .65), transparent 55%, rgb(10 9 9 / .5)); animation: cinder-overlay-arrive 1.1s ease-out both; }
  main { position: relative; display: flex; flex: 1; min-width: 0; min-height: 0; flex-direction: column; }
  .topbar { height: 78px; flex: none; display: grid; grid-template-columns: 1fr; align-items: center; padding: 0 34px; animation: cinder-rise 760ms 100ms var(--motion-spring) both; }
  .account { display: flex; justify-content: flex-end; align-items: center; gap: 12px; }
  .account-copy { display: flex; flex-direction: column; align-items: flex-end; line-height: 1.35; }
  .account-copy strong { font-size: 12px; letter-spacing: .04em; }
  .account-copy small { color: #9c918a; font-size: 12px; }
  .avatar { position: relative; display: block; width: 38px; height: 38px; overflow: hidden; border: 1px solid rgb(255 255 255 / .18); border-radius: 50%; background: linear-gradient(145deg, #a76c43, #533126); box-shadow: 0 3px 14px #0007; }
  .avatar::before { content: ''; position: absolute; width: 22px; height: 24px; top: 7px; left: 8px; background: #d69a67; box-shadow: inset -6px -4px #a96643; }
  .avatar i { position: absolute; z-index: 1; width: 24px; height: 9px; top: 5px; left: 7px; background: #35251f; }
  .avatar b { position: absolute; z-index: 2; width: 5px; height: 4px; top: 17px; left: 12px; background: #28201d; box-shadow: 11px 0 #28201d; }
  .content { position: relative; display: flex; flex: 1; min-height: 0; overflow: auto; padding: 0 clamp(32px, 7.5vw, 112px) 72px; }
  @media (max-width: 700px) {
    .topbar { height: 68px; padding: 0 18px; grid-template-columns: 1fr; }
    .account-copy { display: none; }
    .content { padding: 0 24px 64px; }
  }
</style>
