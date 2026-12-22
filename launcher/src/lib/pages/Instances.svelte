<script lang="ts">
  import Trash from '@lucide/svelte/icons/trash-2';
  import { app, createInstance, deleteInstance } from '../state.svelte';

  let name = $state('');
  let confirming = $state('');

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await createInstance(name);
    if (!app.error) name = '';
  }
</script>

<h2>Instances</h2>
<form onsubmit={submit}>
  <input class="pill" bind:value={name} placeholder="Instance name" aria-label="Instance name" />
  <button type="submit" class="pill primary" disabled={!name.trim()}>CREATE</button>
</form>
{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

{#if app.instances.length === 0}
  <p class="empty">No instances yet. Name one above to create it.</p>
{:else}
  <ul>
    {#each app.instances as instance (instance.id)}
      <li>
        <span><strong>{instance.name}</strong><small>Minecraft {instance.mc_version}</small></span>
        {#if confirming === instance.id}
          <span class="confirm">
            <button type="button" class="pill primary" onclick={() => deleteInstance(instance.id)}>DELETE {instance.name}</button>
            <button type="button" class="pill" onclick={() => (confirming = '')}>KEEP</button>
          </span>
        {:else}
          <button type="button" class="pill" aria-label="Delete {instance.name}" onclick={() => (confirming = instance.id)}>
            <Trash size={15} />
          </button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  form { display: flex; gap: 10px; }
  ul { list-style: none; margin: 24px 0 0; padding: 0; max-width: 560px; }
  li { display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 14px 0; border-bottom: 1px solid var(--line); }
  li > span:first-child { display: flex; flex-direction: column; }
  small, .empty { color: var(--text-dim); font-size: 13px; }
  .confirm { display: flex; gap: 8px; }
</style>
