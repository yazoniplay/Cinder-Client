<script lang="ts">
  import { app, setMotion } from '../state.svelte';
  import { fly } from 'svelte/transition';
</script>

<h2 in:fly={{ y: 10, duration: app.motion ? 340 : 0 }}>Settings</h2>
<label in:fly={{ y: 12, delay: app.motion ? 90 : 0, duration: app.motion ? 360 : 0 }}>
  <input type="checkbox" checked={app.motion} onchange={(e) => setMotion(e.currentTarget.checked)} />
  <span><strong>Animations</strong><small>Leave off on older computers.</small></span>
</label>

<style>
  label { display: flex; gap: 14px; align-items: center; cursor: pointer; }
  label span { display: flex; flex-direction: column; }
  small { color: var(--text-dim); font-size: 13px; }
  input { width: 20px; height: 20px; accent-color: var(--ember); cursor: pointer; transition: transform 220ms var(--motion-spring), filter 220ms ease; }\n  input:hover { transform: scale(1.12); filter: drop-shadow(0 0 5px rgb(255 106 31 / .38)); }\n  input:active { transform: scale(.92); }
</style>
