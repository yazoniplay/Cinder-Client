<script lang="ts">
  import Account from '$lib/pages/Account.svelte';
  import Home from '$lib/pages/Home.svelte';
  import Instances from '$lib/pages/Instances.svelte';
  import InstanceDetail from '$lib/pages/InstanceDetail.svelte';
  import Settings from '$lib/pages/Settings.svelte';
  import Versions from '$lib/pages/Versions.svelte';
  import { app } from '$lib/state.svelte';
  import { fade, fly } from 'svelte/transition';

  const pages = { account: Account, home: Home, instances: Instances, instance: InstanceDetail, versions: Versions, settings: Settings };
  const Current = $derived(pages[app.page]);
</script>

<svelte:head><title>Cinder</title></svelte:head>

{#key app.page}
  <div class="page-enter" in:fly={{ y: 12, duration: app.motion ? 360 : 0, opacity: 0 }} out:fade={{ duration: app.motion ? 110 : 0 }}>
    <Current />
  </div>
{/key}

<style>
  .page-enter { display: flex; flex: 1; flex-direction: column; min-height: 0; }
</style>
