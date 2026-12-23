<script lang="ts">
  // Flat front view of a Minecraft skin. A 2D canvas costs nothing on old GPUs.
  let { skin, height = 190 }: { skin: string; height?: number } = $props();
  let canvas: HTMLCanvasElement;

  $effect(() => {
    const context = canvas.getContext('2d');
    if (!context) return;
    context.clearRect(0, 0, 16, 32);
    const image = new Image();
    image.onload = () => {
      context.imageSmoothingEnabled = false;
      const legacy = image.height === 32;
      const part = (sx: number, sy: number, w: number, h: number, x: number, y: number) =>
        context.drawImage(image, sx, sy, w, h, x, y, w, h);
      part(8, 8, 8, 8, 4, 0);
      part(20, 20, 8, 12, 4, 8);
      part(44, 20, 4, 12, 0, 8);
      part(4, 20, 4, 12, 4, 20);
      // Legacy 64x32 skins reuse the right arm and leg for the left side.
      part(legacy ? 44 : 36, legacy ? 20 : 52, 4, 12, 12, 8);
      part(legacy ? 4 : 20, legacy ? 20 : 52, 4, 12, 8, 20);
      part(40, 8, 8, 8, 4, 0);
    };
    image.src = skin;
  });
</script>

<canvas bind:this={canvas} width="16" height="32" style:height="{height}px" aria-label="Your Minecraft skin"></canvas>

<style>
  canvas { display: block; aspect-ratio: 1 / 2; image-rendering: pixelated; }
</style>
