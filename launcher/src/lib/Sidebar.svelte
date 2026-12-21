<script lang="ts">
  import UserRound from '@lucide/svelte/icons/user-round';
  import House from '@lucide/svelte/icons/house';
  import Grid2X2 from '@lucide/svelte/icons/grid-2x2';
  import Settings from '@lucide/svelte/icons/settings';
  import LogOut from '@lucide/svelte/icons/log-out';
  import type { NavEntry } from './nav';

  let {
    entries,
    active,
    onselect
  }: { entries: NavEntry[]; active: string; onselect: (id: string) => void } = $props();
</script>

<aside class="rail">
  <div class="rail-top">
    <button class="rail-button" type="button" aria-label="Account" disabled title="Account management is coming soon"><UserRound size={17} /></button>
    <nav aria-label="Main navigation">
      {#each entries as entry (entry.id)}
        <button type="button" class:active={entry.id === active} class="rail-button" aria-current={entry.id === active ? 'page' : undefined} aria-label={entry.label} title={entry.label} onclick={() => onselect(entry.id)}>
          <entry.icon size={18} strokeWidth={2} />
        </button>
      {/each}
      <button class="rail-button muted" type="button" aria-label="Instances" disabled title="Instance manager is coming soon"><Grid2X2 size={17} /></button>
      <button class="rail-button muted" type="button" aria-label="Settings" disabled title="Settings are coming soon"><Settings size={17} /></button>
    </nav>
  </div>
  <button class="rail-button exit" type="button" aria-label="Exit" disabled title="Close the launcher using the window controls"><LogOut size={17} /></button>
</aside>

<style>
  .rail { z-index: 2; width: 74px; flex: none; display: flex; flex-direction: column; align-items: center; justify-content: space-between; padding: 16px 0 20px; background: rgb(13 13 14 / .76); border-right: 1px solid rgb(255 255 255 / .035); }
  .rail-top { display: flex; flex-direction: column; align-items: center; gap: 20px; }
  nav { display: flex; flex-direction: column; align-items: center; gap: 5px; padding: 8px; border: 1px solid rgb(255 255 255 / .055); border-radius: 999px; background: rgb(31 30 31 / .76); }
  .rail-button { position: relative; width: 42px; height: 42px; display: grid; place-items: center; border: 0; border-radius: 50%; color: #aaa5a2; background: transparent; transition: background 150ms ease, color 150ms ease, transform 150ms ease; }
  .rail-button:not(:disabled) { cursor: pointer; }
  .rail-button:not(:disabled):hover { color: #fff; background: rgb(255 255 255 / .09); transform: translateY(-1px); }
  .rail-button.active { color: var(--ember); background: rgb(255 255 255 / .075); }
  .rail-button:disabled { opacity: .68; cursor: default; }
  .rail-button.muted { color: #8d8986; }
  .exit { border: 1px solid rgb(255 255 255 / .07); background: rgb(31 30 31 / .7); }
  @media (max-width: 700px) {
    .rail { width: 60px; padding: 12px 0 14px; }
    nav { padding: 5px; }
    .rail-button { width: 38px; height: 38px; }
  }
</style>
