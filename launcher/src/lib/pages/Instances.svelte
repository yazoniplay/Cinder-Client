<script lang="ts">
  import FluentIcon from '../FluentIcon.svelte';
  import { fade, fly } from 'svelte/transition';
  import { app, createInstance, deleteInstance } from '../state.svelte';

  let name = $state('');
  let confirming = $state('');

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await createInstance(name);
    if (!app.error) name = '';
  }
</script>

<h2 in:fly={{ y: 10, duration: app.motion ? 340 : 0 }}>Instances</h2>
<form in:fly={{ y: 12, delay: app.motion ? 80 : 0, duration: app.motion ? 380 : 0 }} onsubmit={submit}>
  <input class="pill" bind:value={name} placeholder="Instance name" aria-label="Instance name" />
  <button type="submit" class="pill primary" disabled={!name.trim()}>CREATE</button>
</form>
{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

{#if app.instances.length === 0}
  <p class="empty" in:fade={{ duration: app.motion ? 260 : 0 }}>No instances yet. Name one above to create it.</p>
{:else}
  <ul>
    {#each app.instances as instance, i (instance.id)}
      <li in:fly={{ y: 14, delay: app.motion ? Math.min(i * 65, 360) : 0, duration: app.motion ? 360 : 0 }} out:fade={{ duration: app.motion ? 130 : 0 }}>
        <span><strong>{instance.name}</strong><small>Minecraft {instance.mc_version}</small></span>
        {#if confirming === instance.id}
          <span class="confirm">
            <button type="button" class="pill primary" onclick={() => deleteInstance(instance.id)}>DELETE {instance.name}</button>
            <button type="button" class="pill" onclick={() => (confirming = '')}>KEEP</button>
          </span>
        {:else}
          <button type="button" class="pill" aria-label="Delete {instance.name}" onclick={() => (confirming = instance.id)}>
            <FluentIcon name="trash" size={16} />
          </button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  form { display: flex; gap: 10px; }
  ul { list-style: none; margin: 24px 0 0; padding: 0; max-width: 560px; }
  li { transition: background 220ms ease, padding 220ms var(--motion-spring), transform 220ms var(--motion-spring); display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 14px 0; border-bottom: 1px solid var(--line); }
  li:hover { background: rgb(255 255 255 / .025); padding-left: 10px; padding-right: 10px; }
  li > span:first-child { display: flex; flex-direction: column; }
  small, .empty { color: var(--text-dim); font-size: 13px; }
  .confirm { display: flex; gap: 8px; }
</style>
