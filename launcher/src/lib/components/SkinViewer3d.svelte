<script lang="ts">
  import { onMount } from 'svelte';
  import type { SkinViewer } from 'skinview3d';
  import SkinFigure from './SkinFigure.svelte';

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

<canvas bind:this={canvas} hidden={failed} aria-label="3D preview of your skin. Drag to turn it."></canvas>
<!-- Some sites don't let 3D graphics read their images. A flat view still works there. -->
{#if failed}<SkinFigure {skin} height={240} />{/if}

<style>
  canvas:not([hidden]) { display: block; cursor: grab; }
  canvas:active { cursor: grabbing; }
</style>
