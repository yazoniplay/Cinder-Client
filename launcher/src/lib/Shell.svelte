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
  <Sidebar {entries} {active} {onselect} />
  <main>{@render children()}</main>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
  }

  main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: var(--space-5);
  }
</style>
