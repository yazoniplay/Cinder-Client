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
    // Keep motion disabled on dual-core/unknown hardware; capable PCs get the full motion language.
    const cores = navigator.hardwareConcurrency || 2;
    document.documentElement.dataset.lowEnd = String(cores <= 2);
  });
</script>

<Shell {entries} {active} onselect={(id) => (active = id)}>
  {@render children()}
</Shell>
