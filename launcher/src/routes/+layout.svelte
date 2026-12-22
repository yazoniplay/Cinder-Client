<script lang="ts">
  import '../lib/theme.css';
  import { onMount } from 'svelte';

  import Shell from '$lib/Shell.svelte';
  import { start } from '$lib/state.svelte';
  import type { NavEntry } from '$lib/nav';

  let { children } = $props();

  // Only pages that exist get an entry.
  const entries: NavEntry[] = [
    { id: 'home', label: 'Home', icon: 'home' },
    { id: 'instances', label: 'Instances', icon: 'grid' },
    { id: 'settings', label: 'Settings', icon: 'settings' }
  ];

  onMount(() => {
    // Surface Pro 1 / 4 GB RAM baseline: disable decorative motion globally.
    document.documentElement.dataset.lowEnd = 'true';
    start();
  });
</script>

<Shell {entries}>
  {@render children()}
</Shell>
