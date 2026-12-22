<script lang="ts">
  import LogOut from '@lucide/svelte/icons/log-out';
  import User from '@lucide/svelte/icons/user-round';
  import Logo from './Logo.svelte';
  import type { NavEntry } from './nav';

  let {
    entries,
    active,
    signedIn = false,
    onselect,
    onsignout = () => {}
  }: {
    entries: NavEntry[];
    active: string;
    signedIn?: boolean;
    onselect: (id: string) => void;
    onsignout?: () => void;
  } = $props();
</script>

<aside class="rail">
  <div class="logo" role="img" aria-label="Cinder"><Logo size={26} /></div>

  <div class="middle">
    <button
      type="button"
      class={['round', 'solo', active === 'account' && 'active']}
      aria-label="Account"
      title="Account"
      aria-current={active === 'account' ? 'page' : undefined}
      onclick={() => onselect('account')}
    >
      <User size={17} />
    </button>
    <nav aria-label="Main navigation">
      {#each entries as entry (entry.id)}
        <button
          type="button"
          class={['round', entry.id === active && 'active']}
          aria-current={entry.id === active ? 'page' : undefined}
          aria-label={entry.label}
          title={entry.label}
          onclick={() => onselect(entry.id)}
        >
          <entry.icon size={17} />
        </button>
      {/each}
    </nav>
  </div>

  <div class="foot">
    {#if signedIn}
      <button type="button" class="round solo" aria-label="Sign out" title="Sign out" onclick={onsignout}>
        <LogOut size={17} />
      </button>
    {/if}
  </div>
</aside>

<style>
  .rail { width: 76px; flex: none; display: flex; flex-direction: column; align-items: center; justify-content: space-between; padding: 24px 0; background: rgb(12 11 12 / 0.72); }
  .logo { height: 40px; display: grid; place-items: center; transition: transform 350ms var(--motion-spring); }
  :global(:root[data-low-end='false']) .logo { animation: cinder-float 5s ease-in-out infinite; }
  .logo:hover { transform: rotate(-9deg) scale(1.16); filter: drop-shadow(0 0 12px rgb(255 106 31 / .35)); }
  .middle { display: flex; flex-direction: column; align-items: center; gap: 14px; }
  nav { transform-origin: center; display: flex; flex-direction: column; gap: 4px; padding: 4px; border-radius: 999px; background: var(--pill); }
  .round { transition: color 180ms ease, background 180ms ease, transform 240ms var(--motion-spring), box-shadow 240ms ease; width: 40px; height: 40px; display: grid; place-items: center; border: 0; border-radius: 50%; background: transparent; color: #8d8784; cursor: pointer; }
  .solo { background: var(--pill); }
  .round:hover { color: var(--text); transform: scale(1.12); background: rgb(255 255 255 / .06); }
  .round:active { transform: scale(.9); }
  .round.active { color: var(--ember); background: rgb(255 106 31 / .1); box-shadow: inset 0 0 0 1px rgb(255 106 31 / .12); }
  .round svg { transition: transform 260ms var(--motion-spring); }
  .round:hover svg { transform: scale(1.12) rotate(-5deg); }
  .round.active svg { filter: drop-shadow(0 0 5px rgb(255 106 31 / .28)); }
  .foot { min-height: 40px; }
  .foot .round { animation: cinder-rise 380ms var(--motion-spring) both; }
</style>
