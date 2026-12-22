<script lang="ts">
  let { size = 28 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 100 100" role="img" aria-label="Cinder">
  <path fill="#292d36" d="M50 2 94 27v46L50 98 6 73V27z"/>
  <path fill="#ff5a00" d="M50 12 84 32v13L50 65 26 51v25l24 14 34-20v12L50 98 6 73V27z"/>
  <path fill="#ff7900" d="M50 12v28L26 54V39z"/>
  <path fill="#171b23" d="M50 40 75 54 50 69 25 54z"/>
</svg>
