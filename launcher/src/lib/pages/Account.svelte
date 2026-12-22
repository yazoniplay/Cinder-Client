<script lang="ts">
  import { app, signIn, signOut } from '../state.svelte';
  import { fade, fly } from 'svelte/transition';

  let name = $state('');

  function submit(event: SubmitEvent) {
    event.preventDefault();
    signIn(name);
  }
</script>

<h2 in:fly={{ y: 10, duration: app.motion ? 340 : 0 }}>Account</h2>
<p>
  Offline accounts are for testing. They work in singleplayer and on servers with online mode
  turned off. Microsoft sign-in is not built yet.
</p>

{#if app.account}
  <p in:fly={{ y: 10, duration: app.motion ? 320 : 0 }}>Signed in as <strong>{app.account.name}</strong>.</p>
  <button type="button" class="pill" in:fly={{ y: 10, delay: app.motion ? 70 : 0, duration: app.motion ? 320 : 0 }} onclick={signOut}>SIGN OUT</button>
{:else}
  <form in:fly={{ y: 12, duration: app.motion ? 360 : 0 }} onsubmit={submit}>
    <input class="pill" bind:value={name} placeholder="Username" aria-label="Username" maxlength="16" />
    <button type="submit" class="pill primary" disabled={!name}>USE OFFLINE ACCOUNT</button>
  </form>
{/if}
{#if app.error}<p class="error" in:fade={{ duration: app.motion ? 220 : 0 }} role="alert">{app.error}</p>{/if}

<style>
  input.pill { transition: box-shadow 220ms ease, transform 220ms var(--motion-spring); }\n  input.pill:focus { transform: translateY(-2px); }\n  p { max-width: 420px; color: var(--text-dim); font-size: 13px; line-height: 1.8; }
  form { display: flex; gap: 10px; }
  button { align-self: flex-start; }
</style>
