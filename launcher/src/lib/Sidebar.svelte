<script lang="ts">
  import FluentIcon from './FluentIcon.svelte';
  import Logo from './Logo.svelte';
  import type { NavEntry } from './nav';

  let { entries, active, onselect }: { entries: NavEntry[]; active: string; onselect: (id: string) => void } = $props();
</script>

{#snippet item(id: string, label: string, icon: string)}
  <button
    type="button"
    class={['round', id === active && 'active']}
    aria-current={id === active ? 'page' : undefined}
    aria-label={label}
    title={label}
    onclick={() => onselect(id)}
  >
    <FluentIcon name={icon} size={22} />
  </button>
{/snippet}

<aside class="rail">
  <div class="logo" role="img" aria-label="Cinder"><Logo size={34} /></div>
  <nav aria-label="Main navigation">
    {#each entries as entry (entry.id)}
      {@render item(entry.id, entry.label, entry.icon)}
    {/each}
  </nav>
  {@render item('settings', 'Settings', 'settings')}
</aside>

<style>
  .rail { display: flex; width: 76px; flex: none; flex-direction: column; align-items: center; gap: 28px; padding: 18px 0; border-right: 1px solid var(--line); background: #151618; }
  nav { display: flex; flex: 1; flex-direction: column; gap: 10px; }
  .round { position: relative; display: grid; width: 44px; height: 44px; flex: none; place-items: center; border: 0; border-radius: 12px !important; background: var(--surface); color: var(--text-dim); cursor: pointer; }
  .round:hover { background: var(--raised); color: var(--text); }
  .round.active { background: rgb(255 106 31 / 0.16); color: var(--ember); }
  .round.active::before { content: ''; position: absolute; left: -16px; width: 4px; height: 24px; border-radius: 0 4px 4px 0; background: var(--ember); }
  .round :global(svg) { display: block; }
  @media (max-height: 640px) { .rail { gap: 16px; } nav { gap: 6px; } }
</style>
