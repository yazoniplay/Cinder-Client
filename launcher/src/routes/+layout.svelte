<script lang="ts">
  import '../lib/theme.css';
  import { onMount } from 'svelte';

  import Shell from '$lib/Shell.svelte';
  import SignIn from '$lib/SignIn.svelte';
  import { app, start } from '$lib/state.svelte';
  import type { NavEntry } from '$lib/nav';

  let { children } = $props();

  // Only pages that exist get an entry.
  const entries: NavEntry[] = [
    { id: 'home', label: 'Home', icon: 'play' },
    { id: 'account', label: 'Account', icon: 'person' },
    { id: 'instances', label: 'Instances', icon: 'grid' },
    { id: 'versions', label: 'Versions', icon: 'box' }
  ];

  onMount(() => {
    start();
  });
</script>

{#if !app.ready}
  <!-- Wait for the saved account, so the sign-in screen doesn't flash. -->
{:else if !app.account}
  <SignIn />
{:else}
  <Shell {entries}>
    {@render children()}
  </Shell>
{/if}
