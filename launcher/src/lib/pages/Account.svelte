<script lang="ts">
  import { app, signIn, signOut } from '../state.svelte';

  let name = $state('');

  function submit(event: SubmitEvent) {
    event.preventDefault();
    signIn(name);
  }
</script>

<h2>Account</h2>
<p>
  Offline accounts are for testing. They work in singleplayer and on servers with online mode
  turned off. Microsoft sign-in is not built yet.
</p>

{#if app.account}
  <p>Signed in as <strong>{app.account.name}</strong>.</p>
  <button type="button" class="pill" onclick={signOut}>SIGN OUT</button>
{:else}
  <form onsubmit={submit}>
    <input class="pill" bind:value={name} placeholder="Username" aria-label="Username" maxlength="16" />
    <button type="submit" class="pill primary" disabled={!name}>USE OFFLINE ACCOUNT</button>
  </form>
{/if}
{#if app.error}<p class="error" role="alert">{app.error}</p>{/if}

<style>
  p { max-width: 420px; color: var(--text-dim); font-size: 13px; line-height: 1.8; }
  form { display: flex; gap: 10px; }
  button { align-self: flex-start; }
</style>
