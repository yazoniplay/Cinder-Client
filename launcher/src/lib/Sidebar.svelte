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
  .logo { height: 40px; display: grid; place-items: center; }
  .middle { display: flex; flex-direction: column; align-items: center; gap: 14px; }
  nav { display: flex; flex-direction: column; gap: 4px; padding: 4px; border-radius: 999px; background: var(--pill); }
  .round { width: 40px; height: 40px; display: grid; place-items: center; border: 0; border-radius: 50%; background: transparent; color: #8d8784; cursor: pointer; }
  .solo { background: var(--pill); }
  .round:hover { color: var(--text); }
  .round.active { color: var(--ember); }
  .foot { min-height: 40px; }
</style>
