<script lang="ts">
  import Logo from './Logo.svelte';
  import type { NavEntry } from './nav';

  let {
    entries,
    active,
    onselect
  }: { entries: NavEntry[]; active: string; onselect: (id: string) => void } = $props();
</script>

<aside class="sidebar">
  <div class="brand">
    <div class="logo-wrap"><Logo size={29} /></div>
    <div class="brand-copy"><span class="wordmark">Cinder</span><span class="brand-subtitle">CLIENT LAUNCHER</span></div>
  </div>

  <div class="nav-label">WORKSPACE</div>
  <nav aria-label="Main">
    {#each entries as entry (entry.id)}
      <button
        type="button"
        class={['item', entry.id === active && 'active']}
        aria-current={entry.id === active ? 'page' : undefined}
        onclick={() => onselect(entry.id)}
      >
        <entry.icon size={17} strokeWidth={1.8} />
        <span>{entry.label}</span>
        {#if entry.id === active}<span class="active-mark"></span>{/if}
      </button>
    {/each}
  </nav>

  <div class="sidebar-bottom">
    <div class="client-card">
      <div class="client-card-top"><span class="client-mark"><Logo size={16} /></span><span>YOUR CLIENT</span><span class="client-version">0.1.0</span></div>
      <strong>Cinder Client</strong>
      <small><span class="status-dot"></span> Installation not configured</small>
    </div>
    <div class="sidebar-foot"><span>MADE FOR YOUR NEXT WORLD</span><span>© CINDER</span></div>
  </div>
</aside>

<style>
  .sidebar { width: 224px; flex: none; display: flex; flex-direction: column; padding: 23px 13px 15px; background: #191613; border-right: 1px solid var(--line); }
  .brand { display: flex; align-items: center; gap: 11px; padding: 0 9px 31px; }
  .logo-wrap { width: 37px; height: 37px; display: grid; place-items: center; border: 1px solid #59331f; border-radius: 5px; background: #2a1c16; }
  .brand-copy { display: flex; flex-direction: column; gap: 1px; }
  .wordmark { font-size: 18px; line-height: 1.1; font-weight: 700; letter-spacing: -.04em; }
  .brand-subtitle { color: #95877c; font-size: 8px; font-weight: 700; letter-spacing: .16em; }
  .nav-label { padding: 0 11px 9px; color: #786e66; font-size: 8px; font-weight: 700; letter-spacing: .16em; }
  nav { display: flex; flex-direction: column; gap: 4px; }
  .item { position: relative; display: flex; align-items: center; gap: 12px; height: 42px; padding: 0 12px; border: 1px solid transparent; border-radius: 4px; background: transparent; color: #a3978d; font-size: 12px; font-weight: 500; text-align: left; cursor: pointer; transition: background 140ms ease, color 140ms ease, border-color 140ms ease; }
  .item:hover { background: #24201c; color: var(--text); }
  .item.active { border-color: #3a2a21; background: #2b211b; color: #f4e9e1; }
  .item.active :global(svg) { color: var(--ember); }
  .active-mark { width: 5px; height: 5px; margin-left: auto; border-radius: 50%; background: var(--ember); }
  .sidebar-bottom { margin-top: auto; }
  .client-card { padding: 12px; border: 1px solid var(--line); border-radius: 5px; background: #1d1916; }
  .client-card-top { display: flex; align-items: center; gap: 7px; color: #8e8076; font-size: 8px; font-weight: 700; letter-spacing: .1em; }
  .client-mark { display: grid; place-items: center; width: 22px; height: 22px; border-radius: 3px; background: #302119; }
  .client-version { margin-left: auto; color: #71665e; font-size: 8px; }
  .client-card strong { display: block; margin-top: 11px; font-size: 12px; }
  .client-card small { display: flex; align-items: center; gap: 6px; margin-top: 5px; color: #97897f; font-size: 9px; }
  .status-dot { width: 5px; height: 5px; border-radius: 50%; background: #bd7953; }
  .sidebar-foot { display: flex; justify-content: space-between; padding: 15px 3px 0; color: #6e645c; font-size: 7px; font-weight: 700; letter-spacing: .1em; }
  @media (max-width: 700px) {
    .sidebar { width: 66px; padding: 17px 8px 12px; align-items: center; }
    .brand { padding: 0 0 28px; }
    .brand-copy, .nav-label, .item span, .client-card, .sidebar-foot { display: none; }
    nav, .item { width: 100%; }
    .item { justify-content: center; padding: 0; }
    .item :global(svg) { width: 19px; height: 19px; }
    .active-mark { display: block !important; position: absolute; right: 5px; width: 4px; height: 4px; }
  }
</style>
