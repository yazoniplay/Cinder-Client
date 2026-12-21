<script lang="ts">
  import '../lib/theme.css';
  import { onMount } from 'svelte';
  import Play from '@lucide/svelte/icons/play';
  import Shell from '$lib/Shell.svelte';
  import type { NavEntry } from '$lib/nav';

  let { children } = $props();

  // Only pages that exist get an entry.
  const entries: NavEntry[] = [{ id: 'play', label: 'Play', icon: Play }];
  let active = $state('play');

  onMount(() => {
    // Low-end mode is on until settings are loaded.
    document.documentElement.dataset.lowEnd = 'true';
  });
</script>

<Shell {entries} {active} onselect={(id) => (active = id)}>
  {@render children()}
</Shell>
