<script lang="ts">
  import type { NavEntry } from './nav';

  let {
    entries,
    active,
    onselect
  }: { entries: NavEntry[]; active: string; onselect: (id: string) => void } = $props();
</script>

<aside class="rail">
  <div class="rail-top">
    <div class="brand-mark" aria-label="Cinder">C<span>.</span></div>
    <nav aria-label="Main navigation">
      {#each entries as entry, index (entry.id)}
        <button
          type="button"
          class="rail-button"
          class:active={entry.id === active}
          aria-current={entry.id === active ? 'page' : undefined}
          aria-label={entry.label}
          title={entry.label}
          style="--item-index: {index}"
          onclick={() => onselect(entry.id)}
        >
          <entry.icon size={18} strokeWidth={2} />
        </button>
      {/each}
    </nav>
  </div>
  <div class="rail-foot" aria-hidden="true"><span></span></div>
</aside>

<style>
  .rail { z-index: 2; width: 74px; flex: none; display: flex; flex-direction: column; align-items: center; justify-content: space-between; padding: 18px 0 20px; background: rgb(13 13 14 / .76); border-right: 1px solid rgb(255 255 255 / .055); animation: cinder-rail-arrive 760ms 40ms var(--motion-spring) both; }
  .rail-top { display: flex; flex-direction: column; align-items: center; gap: 25px; }
  .brand-mark { color: #f2e8e0; font-size: 24px; font-weight: 700; letter-spacing: -.1em; transform-origin: center; animation: cinder-mark-arrive 820ms 150ms var(--motion-spring) both; }
  .brand-mark span { color: var(--ember); }
  nav { display: flex; flex-direction: column; align-items: center; gap: 5px; padding: 8px; border: 1px solid rgb(255 255 255 / .055); border-radius: 999px; background: rgb(31 30 31 / .76); }
  .rail-button { position: relative; width: 42px; height: 42px; display: grid; place-items: center; border: 0; border-radius: 50%; color: #aaa5a2; background: transparent; transition: background 260ms ease, color 260ms ease, transform 360ms var(--motion-spring); animation: cinder-icon-arrive 560ms calc(260ms + var(--item-index, 0) * 70ms) var(--motion-spring) both; }
  .rail-button:not(:disabled) { cursor: pointer; }
  .rail-button:hover { color: #fff; background: rgb(255 255 255 / .09); transform: translateY(-2px) scale(1.055); }
  .rail-button:active { transform: translateY(0) scale(.93); transition-duration: 100ms; }
  .rail-button.active { color: var(--ember); background: rgb(255 255 255 / .075); }
  .rail-button.active :global(svg) { filter: none; }
  .rail-button:focus-visible { outline: 2px solid var(--ember); outline-offset: 3px; }
  .rail-foot { width: 5px; height: 5px; border-radius: 50%; background: var(--ember); opacity: .8; }
  @media (max-width: 700px) {
    .rail { width: 60px; padding: 14px 0; }
    nav { padding: 5px; }
    .rail-button { width: 38px; height: 38px; }
  }
</style>
