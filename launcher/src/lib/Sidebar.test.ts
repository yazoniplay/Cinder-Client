import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Sidebar from './Sidebar.svelte';

const entries = [
  { id: 'play', label: 'Play', icon: 'play' },
  { id: 'versions', label: 'Versions', icon: 'box' }
];

describe('Sidebar', () => {
  afterEach(cleanup);

  it('renders only the entries it is given', () => {
    render(Sidebar, { entries, active: 'play', onselect: () => {} });
    const navigation = within(screen.getByRole('navigation', { name: 'Main navigation' }));
    expect(navigation.getAllByRole('button').map((button) => button.getAttribute('aria-label'))).toEqual([
      'Play',
      'Versions'
    ]);
  });

  it('marks the active entry as the current page', () => {
    render(Sidebar, { entries, active: 'versions', onselect: () => {} });
    const navigation = within(screen.getByRole('navigation', { name: 'Main navigation' }));
    expect(navigation.getByRole('button', { name: 'Versions' }).getAttribute('aria-current')).toBe('page');
    expect(navigation.getByRole('button', { name: 'Play' }).getAttribute('aria-current')).toBeNull();
  });

  it('always offers Settings', async () => {
    const onselect = vi.fn();
    render(Sidebar, { entries: [entries[0]], active: 'play', onselect });
    await fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
    expect(onselect).toHaveBeenCalledWith('settings');
  });

  it('reports the id of the clicked entry', async () => {
    const onselect = vi.fn();
    render(Sidebar, { entries, active: 'play', onselect });
    const navigation = within(screen.getByRole('navigation', { name: 'Main navigation' }));
    await fireEvent.click(navigation.getByRole('button', { name: 'Versions' }));
    expect(onselect).toHaveBeenCalledWith('versions');
  });
});
