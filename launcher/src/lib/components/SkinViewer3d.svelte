<script lang="ts">
  import { onMount } from 'svelte';
  import type { SkinViewer } from 'skinview3d';

  // Draws only when the skin changes or the user drags, so it costs nothing while idle.
  let { skin }: { skin: string } = $props();
  let canvas: HTMLCanvasElement;
  let viewer = $state.raw<SkinViewer | null>(null);
  let failed = $state(false);

  onMount(() => {
    let closed = false;
    let created: SkinViewer | null = null;
    import('skinview3d')
      .then(({ SkinViewer }) => {
        if (closed) return;
        created = new SkinViewer({ canvas, width: 220, height: 280, renderPaused: true });
        created.controls.enableZoom = false;
        created.playerObject.rotation.y = 0.5;
        created.controls.addEventListener('change', () => created?.render());
        viewer = created;
      })
      .catch(() => (failed = true));
    return () => {
      closed = true;
      created?.dispose();
    };
  });

  $effect(() => {
    const current = viewer;
    if (!current) return;
    Promise.resolve(current.loadSkin(skin))
      .then(() => current.render())
      .then(() => (failed = false))
      .catch(() => (failed = true));
  });
</script>

<canvas bind:this={canvas} aria-label="3D preview of your skin. Drag to turn it."></canvas>
{#if failed}<p class="error" role="alert">The 3D preview couldn't load this skin.</p>{/if}

<style>
  canvas { display: block; cursor: grab; }
  canvas:active { cursor: grabbing; }
</style>
