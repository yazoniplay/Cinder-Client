<script lang="ts">
  import Account from '$lib/pages/Account.svelte';
  import Home from '$lib/pages/Home.svelte';
  import Instances from '$lib/pages/Instances.svelte';
  import Settings from '$lib/pages/Settings.svelte';
  import { app } from '$lib/state.svelte';

  const pages = { account: Account, home: Home, instances: Instances, settings: Settings };
  const Current = $derived(pages[app.page]);
</script>

<svelte:head><title>Cinder</title></svelte:head>

<Current />
