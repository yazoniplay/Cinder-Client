<script lang="ts">
  let { name, size = 18 }: { name: string; size?: number } = $props();
</script>
<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#if name === 'home'}
    <path d="m3 10.7 8.1-7a1.4 1.4 0 0 1 1.8 0l8.1 7a1.2 1.2 0 0 1-1.6 1.8l-.9-.8v7.1a1.8 1.8 0 0 1-1.8 1.8h-3.2v-6.1h-3v6.1H7.3a1.8 1.8 0 0 1-1.8-1.8v-7.1l-.9.8A1.2 1.2 0 1 1 3 10.7Z" fill="currentColor" stroke="none"/>
  {:else if name === 'grid'}
    <rect x="3.5" y="3.5" width="7.2" height="7.2" rx="2" fill="currentColor" stroke="none"/><rect x="13.3" y="3.5" width="7.2" height="7.2" rx="2" fill="currentColor" stroke="none"/><rect x="3.5" y="13.3" width="7.2" height="7.2" rx="2" fill="currentColor" stroke="none"/><rect x="13.3" y="13.3" width="7.2" height="7.2" rx="2" fill="currentColor" stroke="none"/>
  {:else if name === 'settings'}
    <path d="M10.1 2.8h3.8l.55 2.25c.6.2 1.15.52 1.65.95l2.2-.55 1.9 3.3-1.65 1.65c.12.65.12 1.3 0 1.95l1.65 1.65-1.9 3.3-2.2-.55c-.5.43-1.05.75-1.65.95l-.55 2.25h-3.8l-.55-2.25c-.6-.2-1.15-.52-1.65-.95l-2.2.55-1.9-3.3 1.65-1.65a5.4 5.4 0 0 1 0-1.95L3.8 8.75l1.9-3.3 2.2.55c.5-.43 1.05-.75 1.65-.95l.55-2.25Z" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="3" fill="#1b1d20" stroke="none"/>
  {:else if name === 'person'}
    <circle cx="12" cy="7.5" r="4" fill="currentColor" stroke="none"/><path d="M4.2 20c.35-4.1 3.15-6.4 7.8-6.4s7.45 2.3 7.8 6.4c.05.65-.45 1.15-1.1 1.15H5.3c-.65 0-1.15-.5-1.1-1.15Z" fill="currentColor" stroke="none"/>
  {:else if name === 'signout'}
    <path d="M10 4.25H6.5a1.75 1.75 0 0 0-1.75 1.75v12A1.75 1.75 0 0 0 6.5 19.75H10M14.25 8.25 18 12l-3.75 3.75M18 12H9"/>
  {:else if name === 'play'}
    <path d="M7.5 5.75a1 1 0 0 1 1.5-.86l9.1 5.25a2.15 2.15 0 0 1 0 3.72L9 19.11a1 1 0 0 1-1.5-.86V5.75Z" fill="currentColor" stroke="none"/>
  {:else if name === 'sliders'}
    <path d="M4 6.5h6m4 0h6M4 12h2m4 0h10M4 17.5h8m4 0h4"/><circle cx="12" cy="6.5" r="2" fill="var(--bg)"/><circle cx="8" cy="12" r="2" fill="var(--bg)"/><circle cx="14" cy="17.5" r="2" fill="var(--bg)"/>
  {:else if name === 'list'}
    <path d="M9 6h11M9 12h11M9 18h11"/><path d="M4.25 6h.01M4.25 12h.01M4.25 18h.01" stroke-width="2.8"/>
  {:else if name === 'trash'}
    <path d="M4.5 7h15M9 7V4.75h6V7m-8.5 0 .8 12a1.5 1.5 0 0 0 1.5 1.4h6.4a1.5 1.5 0 0 0 1.5-1.4l.8-12M10 10.5v6.5m4-6.5v6.5"/>
  {:else if name === 'folder'}
    <path d="M3.75 7a1.75 1.75 0 0 1 1.75-1.75h4l2 2h7A1.75 1.75 0 0 1 20.25 9v8a2 2 0 0 1-2 2H5.75a2 2 0 0 1-2-2V7Z"/>
  {:else if name === 'download'}
    <path d="M12 3.75v11m-4-4 4 4 4-4M4.75 17v2A1.25 1.25 0 0 0 6 20.25h12A1.25 1.25 0 0 0 19.25 19v-2"/>
  {:else if name === 'puzzle'}
    <path d="M9 4.5a2 2 0 1 1 4 0v1.25h3.25A1.75 1.75 0 0 1 18 7.5v3.25h1.25a2 2 0 1 1 0 4H18V18a1.75 1.75 0 0 1-1.75 1.75H13v-1.25a2 2 0 1 0-4 0v1.25H6A1.75 1.75 0 0 1 4.25 18v-3.25H3a2 2 0 1 1 0-4h1.25V7.5A1.75 1.75 0 0 1 6 5.75h3V4.5Z"/>
  {:else if name === 'server'}
    <rect x="4" y="4.25" width="16" height="6" rx="1.5"/><rect x="4" y="13.75" width="16" height="6" rx="1.5"/><path d="M7.5 7.25h.01M7.5 16.75h.01M11 7.25h5M11 16.75h5" stroke-width="2"/>
  {:else if name === 'globe'}
    <circle cx="12" cy="12" r="8.25"/><path d="M3.9 12h16.2M12 3.75c2.1 2.2 3.1 4.95 3.1 8.25s-1 6.05-3.1 8.25c-2.1-2.2-3.1-4.95-3.1-8.25s1-6.05 3.1-8.25Z"/>
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14"/>
  {:else if name === 'search'}
    <circle cx="10.75" cy="10.75" r="6.25"/><path d="m15.5 15.5 4.25 4.25"/>
  {:else if name === 'close'}
    <path d="m6 6 12 12M18 6 6 18"/>
  {:else if name === 'chevron'}
    <path d="m9 5 7 7-7 7"/>
  {:else if name === 'box'}
    <path d="m12 3.75 8 4.5v7.5l-8 4.5-8-4.5v-7.5l8-4.5Z"/><path d="m4.25 8.25 7.75 4.5 7.75-4.5M12 12.75v7.1"/>
  {:else if name === 'edit'}
    <path d="m14.5 5.5 4 4M4 20l4.25-.9L19 7.4a2.1 2.1 0 0 0-3-3L5.25 15.1 4 20Z"/>
  {:else if name === 'copy'}
    <rect x="8" y="8" width="11.5" height="12" rx="1.7"/><path d="M15.5 8V5.8A1.8 1.8 0 0 0 13.7 4H5.8A1.8 1.8 0 0 0 4 5.8v8A1.8 1.8 0 0 0 5.8 15.6H8"/>
  {:else if name === 'arrow-up-right'}
    <path d="M7 17 17 7M7 7h10v10"/>
  {:else if name === 'image'}
    <rect x="3.5" y="4.5" width="17" height="15" rx="2"/><circle cx="9" cy="9" r="1.5"/><path d="m4.5 17 5-5 3.2 3 2.3-2 4.5 4"/>
  {:else if name === 'check-circle' || name === 'circle-check'}
    <circle cx="12" cy="12" r="9"/><path d="m8 12.2 2.6 2.6 5.5-5.7"/>
  {:else if name === 'user' || name === 'user-round'}
    <circle cx="12" cy="8" r="3.5"/><path d="M4.8 20c.5-3.5 3-5.4 7.2-5.4s6.7 1.9 7.2 5.4"/>
  {:else if name === 'code'}
    <path d="m8 8-4 4 4 4m8-8 4 4-4 4m-2.5-11-3 14"/>
  {:else if name === 'message-circle'}
    <path d="M20 11.5a7.5 7.5 0 0 1-7.5 7.5 8 8 0 0 1-3.4-.8L4 20l1.5-4.1a7.5 7.5 0 1 1 14.5-4.4Z"/>
  {:else if name === 'check'}
    <path d="m5 12 4.5 4.5L19 7"/>
  {:else if name === 'shield'}
    <path d="M12 3.5 19 6v5.3c0 4.2-2.7 7.3-7 9.2-4.3-1.9-7-5-7-9.2V6l7-2.5Z"/><path d="m9 12 2 2 4-4"/>
  {/if}
</svg>
