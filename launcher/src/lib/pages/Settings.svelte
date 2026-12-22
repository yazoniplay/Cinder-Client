<script lang="ts">
  import { app, setMotion } from '../state.svelte';
</script>

<h2>Settings</h2>
<label>
  <input type="checkbox" checked={app.motion} onchange={(e) => setMotion(e.currentTarget.checked)} />
  <span><strong>Animations</strong><small>Leave off on older computers.</small></span>
</label>

<style>
  label { display: flex; gap: 14px; align-items: center; cursor: pointer; }
  label span { display: flex; flex-direction: column; }
  small { color: var(--text-dim); font-size: 13px; }
  input { width: 18px; height: 18px; accent-color: var(--ember); }
</style>
