<script lang="ts">
  let { size = 28 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  <path
    fill="var(--ember)"
    d="M12.5 2c.4 3 2.2 4.6 3.7 6.4C17.6 10 19 11.8 19 14.5A7 7 0 0 1 5 14.5c0-2.2 1-3.8 2.2-5 .2 1.4.9 2.3 1.9 2.7C8.8 9 9.6 5 12.5 2z"
  />
  <path
    fill="var(--bg)"
    d="M12 21a3.2 3.2 0 0 1-3.2-3.2c0-1.6 1.2-2.5 2.1-3.7.3 1 1 1.5 1.5 1.9.4-.5.7-1 .8-1.7.8.9 1.2 1.9 1.2 3A3.2 3.2 0 0 1 12 21z"
  />
</svg>
