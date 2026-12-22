<script lang="ts">
  import '../lib/theme.css';
  import { onMount } from 'svelte';
  import House from '@lucide/svelte/icons/house';
  import Grid from '@lucide/svelte/icons/layout-grid';
  import Settings from '@lucide/svelte/icons/settings';
  import Shell from '$lib/Shell.svelte';
  import { start } from '$lib/state.svelte';
  import type { NavEntry } from '$lib/nav';

  let { children } = $props();

  // Only pages that exist get an entry.
  const entries: NavEntry[] = [
    { id: 'home', label: 'Home', icon: House },
    { id: 'instances', label: 'Instances', icon: Grid },
    { id: 'settings', label: 'Settings', icon: Settings }
  ];

  onMount(start);
</script>

<Shell {entries}>
  {@render children()}
</Shell>
