<script lang="ts">
  import Logo from './Logo.svelte';
  import type { NavEntry } from './nav';

  let {
    entries,
    active,
    onselect
  }: { entries: NavEntry[]; active: string; onselect: (id: string) => void } = $props();
</script>

<aside class="sidebar">
  <div class="brand">
    <Logo size={28} />
    <span class="wordmark">Cinder</span>
  </div>

  <nav aria-label="Main">
    {#each entries as entry (entry.id)}
      <button
        type="button"
        class={['item', entry.id === active && 'active']}
        aria-current={entry.id === active ? 'page' : undefined}
        onclick={() => onselect(entry.id)}
      >
        <entry.icon size={18} />
        <span>{entry.label}</span>
      </button>
    {/each}
  </nav>
</aside>

<style>
  .sidebar {
    width: 216px;
    flex: none;
    display: flex;
    flex-direction: column;
    padding: var(--space-4) var(--space-3);
    background: var(--surface);
    border-right: 1px solid var(--line);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-2) var(--space-5);
  }

  .wordmark {
    font-size: var(--text-lg);
    font-weight: 700;
    letter-spacing: -0.01em;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 40px;
    padding: 0 var(--space-3);
    border: 0;
    border-radius: var(--radius);
    background: transparent;
    color: var(--text-dim);
    font-weight: 500;
    text-align: left;
    cursor: pointer;
  }

  .item:hover {
    background: var(--raised);
    color: var(--text);
  }

  /* The ember indicator grows from the centre with transform only. */
  .item::before {
    content: '';
    position: absolute;
    left: 0;
    top: 8px;
    bottom: 8px;
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--ember);
    transform: scaleY(0);
    transition: transform 140ms ease-out;
  }

  .item.active {
    background: var(--raised);
    color: var(--text);
  }

  .item.active::before {
    transform: scaleY(1);
  }
</style>
