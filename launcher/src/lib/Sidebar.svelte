<script lang="ts">
  import FluentIcon from './FluentIcon.svelte';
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
      <FluentIcon name="person" size={22} />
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
          <FluentIcon name={entry.icon} size={22} />
        </button>
      {/each}
    </nav>
  </div>

  <div class="foot">
    {#if signedIn}
      <button type="button" class="round solo" aria-label="Sign out" title="Sign out" onclick={onsignout}>
        <FluentIcon name="signout" size={20} />
      </button>
    {/if}
  </div>
</aside>

<style>
  .rail{width:88px;flex:none;display:flex;flex-direction:column;align-items:center;justify-content:space-between;padding:18px 0 20px;background:#111214;border-right:1px solid rgb(255 255 255 / .035)}
  .logo{height:42px;display:grid;place-items:center}
  .middle{display:flex;flex-direction:column;align-items:center;gap:18px}
  nav{display:flex;flex-direction:column;align-items:center;gap:2px;width:62px;padding:7px 0;border-radius:32px;background:#1b1d20}
  .round{width:50px;height:50px;display:grid;place-items:center;border:0;border-radius:50%;background:transparent;color:#a1a3a8;cursor:pointer;transition:background .14s ease,color .14s ease}
  .solo{width:56px;height:56px;background:#1b1d20;color:#a1a3a8}
  .round:hover{background:#282a2e;color:#f2f2f3}
  .round:active{background:#303237}
  .round.active{background:transparent;color:var(--ember)}
  .round :global(svg){display:block}
  .foot{min-height:40px}
  @media(max-height:560px){.rail{padding-block:10px}.middle{gap:9px}nav{padding-block:4px}.round{width:44px;height:44px}}
</style>
