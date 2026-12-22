import type { Component } from 'svelte';

export interface NavEntry {
  id: string;
  label: string;
  icon: Component<{ size?: number; strokeWidth?: number }>;
}
