import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Play from '@lucide/svelte/icons/play';
import Settings from '@lucide/svelte/icons/settings';
import Sidebar from './Sidebar.svelte';

const entries = [
  { id: 'play', label: 'Play', icon: Play },
  { id: 'settings', label: 'Settings', icon: Settings }
];

describe('Sidebar', () => {
  afterEach(cleanup);

  it('renders only the entries it is given', () => {
    render(Sidebar, { entries, active: 'play', onselect: () => {} });
    const navigation = within(screen.getByRole('navigation', { name: 'Main navigation' }));
    expect(navigation.getAllByRole('button').map((button) => button.getAttribute('aria-label'))).toEqual([
      'Play',
      'Settings'
    ]);
  });

  it('marks the active entry as the current page', () => {
    render(Sidebar, { entries, active: 'settings', onselect: () => {} });
    const navigation = within(screen.getByRole('navigation', { name: 'Main navigation' }));
    expect(navigation.getByRole('button', { name: 'Settings' }).getAttribute('aria-current')).toBe('page');
    expect(navigation.getByRole('button', { name: 'Play' }).getAttribute('aria-current')).toBeNull();
  });

  it('offers sign out only when signed in', () => {
    render(Sidebar, { entries, active: 'play', onselect: () => {} });
    expect(screen.queryByRole('button', { name: 'Sign out' })).toBeNull();
    cleanup();
    render(Sidebar, { entries, active: 'play', signedIn: true, onselect: () => {} });
    expect(screen.getByRole('button', { name: 'Sign out' })).toBeTruthy();
  });

  it('reports the id of the clicked entry', async () => {
    const onselect = vi.fn();
    render(Sidebar, { entries, active: 'play', onselect });
    const navigation = within(screen.getByRole('navigation', { name: 'Main navigation' }));
    await fireEvent.click(navigation.getByRole('button', { name: 'Settings' }));
    expect(onselect).toHaveBeenCalledWith('settings');
  });
});
