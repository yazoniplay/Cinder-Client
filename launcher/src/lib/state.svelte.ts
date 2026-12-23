import { invoke, isTauri } from '@tauri-apps/api/core';

export interface Instance {
  id: string;
  name: string;
  mc_version: string;
  loader?: { type: 'vanilla' | 'fabric'; version?: string };
  mods?: string[];
}

export interface ModEntry { file_name: string; enabled: boolean; }
export interface LauncherSettings { memory_mb: number; java_path: string | null; }
export interface ModrinthHit { project_id: string; slug: string; title: string; description: string; downloads: number; icon_url?: string | null; }

export interface Account {
  name: string;
  uuid: string;
}

export type Page = 'account' | 'home' | 'instances' | 'instance' | 'versions' | 'settings';

const ACCOUNT_KEY = 'cinder.offlineAccount';
const MOTION_KEY = 'cinder.motion.v2';
const COMPACT_KEY = 'cinder.compactMode';
const BACKGROUND_KEY = 'cinder.showBackground';

function read(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(key: string, value: string | null) {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {
    // Storage is a convenience; the launcher still works without it.
  }
}

export const app = $state({
  page: 'home' as Page,
  ready: false,
  releases: [] as string[],
  account: null as Account | null,
  instances: [] as Instance[],
  motion: false,
  compactMode: read(COMPACT_KEY) === 'on',
  showBackground: read(BACKGROUND_KEY) !== 'off',
  error: '',
  selectedInstanceId: read('cinder.selectedInstance') ?? '',
  mods: [] as ModEntry[],
  modSearchResults: [] as ModrinthHit[],
  settings: { memory_mb: 1024, java_path: null } as LauncherSettings,
  installedInstanceIds: [] as string[],
  installingInstanceId: '',
  launchingInstanceId: '',
  lastLaunchPid: null as number | null,
  launchMessage: ''
});

export const desktop = isTauri();

/** Runs a backend action and shows its error in the interface. */
async function run(action: () => Promise<void>) {
  app.error = '';
  try {
    if (!desktop) throw new Error('Open the desktop app to use this.');
    await action();
  } catch (error) {
    app.error = error instanceof Error ? error.message : String(error);
  }
}

export async function start() {
  setMotion(read(MOTION_KEY) === 'on');
  setCompactMode(app.compactMode);
  setShowBackground(app.showBackground);
  const name = read(ACCOUNT_KEY);
  if (desktop) {
    await run(async () => {
      app.instances = await invoke<Instance[]>('list_instances');
      app.installedInstanceIds = await invoke<string[]>('list_installed_instances');
      app.settings = await invoke<LauncherSettings>('get_launcher_settings');
      if (name) app.account = await invoke<Account>('offline_account', { name });
    });
  } else if (name) {
    app.account = { name, uuid: '' };
  }
  app.ready = true;
}

const MANIFEST = 'https://piston-meta.mojang.com/mc/game/version_manifest_v2.json';

export async function loadReleases() {
  if (app.releases.length) return;
  app.error = '';
  try {
    if (desktop) {
      app.releases = await invoke<string[]>('list_versions');
    } else {
      // The browser preview has no backend, so it reads Mojang's list directly.
      const manifest = await (await fetch(MANIFEST)).json();
      app.releases = manifest.versions
        .filter((version: { type: string }) => version.type === 'release')
        .map((version: { id: string }) => version.id);
    }
  } catch {
    app.error = "Couldn't load the version list from Mojang. Check your connection and try again.";
  }
}

export function setMotion(on: boolean) {
  app.motion = on;
  write(MOTION_KEY, on ? 'on' : 'off');
  document.documentElement.dataset.lowEnd = String(!on);
}

export function setCompactMode(on: boolean) {
  app.compactMode = on;
  write(COMPACT_KEY, on ? 'on' : 'off');
  document.documentElement.dataset.compact = String(on);
}

export function setShowBackground(on: boolean) {
  app.showBackground = on;
  write(BACKGROUND_KEY, on ? 'on' : 'off');
  document.documentElement.dataset.background = String(on);
}

export async function signIn(name: string) {
  if (!desktop) {
    // Preview only: there is no backend to work out the player ID.
    app.error = '';
    app.account = { name, uuid: '' };
    write(ACCOUNT_KEY, name);
    return;
  }
  await run(async () => {
    app.account = await invoke<Account>('offline_account', { name });
    write(ACCOUNT_KEY, app.account.name);
  });
}

export function signOut() {
  app.account = null;
  write(ACCOUNT_KEY, null);
}

export function createInstance(name: string, version: string) {
  return run(async () => {
    const created = await invoke<Instance>('create_instance', { name, version });
    app.instances = [...app.instances, created];
  });
}

export function renameInstance(id: string, name: string) {
  return run(async () => {
    const updated = await invoke<Instance>('rename_instance', { id, name });
    app.instances = app.instances.map((item) => item.id === id ? updated : item);
  });
}

export function duplicateInstance(id: string, name: string) {
  return run(async () => {
    const created = await invoke<Instance>('duplicate_instance', { id, name });
    app.instances = [...app.instances, created];
  });
}

export function selectInstance(id: string) {
  app.selectedInstanceId = id;
  write('cinder.selectedInstance', id);
}

export function deleteInstance(id: string) {
  return run(async () => {
    await invoke('delete_instance', { id });
    app.instances = app.instances.filter((instance) => instance.id !== id);
  });
}

export function loadInstanceMods(instanceId: string) {
  return run(async () => {
    app.mods = await invoke<ModEntry[]>('list_instance_mods', { instanceId });
  });
}

export function setInstanceModEnabled(instanceId: string, fileName: string, enabled: boolean) {
  return run(async () => {
    await invoke('set_instance_mod_enabled', { instanceId, fileName, enabled });
    app.mods = app.mods.map((mod) => mod.file_name === fileName ? { ...mod, enabled } : mod);
  });
}

export function removeInstanceMod(instanceId: string, fileName: string) {
  return run(async () => {
    await invoke('remove_instance_mod', { instanceId, fileName });
    app.mods = app.mods.filter((mod) => mod.file_name !== fileName);
  });
}

export function searchInstanceMods(query: string, minecraftVersion: string) {
  return run(async () => {
    app.modSearchResults = await invoke<ModrinthHit[]>('search_modrinth_mods', {
      query,
      minecraftVersion
    });
  });
}

export function installModrinthMod(instanceId: string, projectId: string, minecraftVersion: string) {
  return run(async () => {
    await invoke<string>('install_modrinth_mod', {
      instanceId,
      projectId,
      minecraftVersion
    });
    app.mods = await invoke<ModEntry[]>('list_instance_mods', { instanceId });
  });
}

export function saveLauncherSettings(settings: LauncherSettings) {
  return run(async () => {
    await invoke('save_launcher_settings', { settings });
    app.settings = settings;
  });
}

export function createFabricInstance(name: string, version: string) {
  return run(async () => {
    const created = await invoke<Instance>('create_fabric_instance', { name, version });
    app.instances = [...app.instances, created];
  });
}


export function installMinecraftInstance(instanceId: string) {
  return run(async () => {
    app.installingInstanceId = instanceId;
    try {
      await invoke('install_instance', { instanceId });
      app.installedInstanceIds = [...new Set([...app.installedInstanceIds, instanceId])];
    } finally {
      app.installingInstanceId = '';
    }
  });
}

export function launchMinecraftInstance(instanceId: string) {
  return run(async () => {
    if (!app.account) throw new Error('Add an offline player account before launching Minecraft.');
    app.launchingInstanceId = instanceId;
    app.launchMessage = 'Checking files, installing missing components and preparing Minecraft…';
    app.lastLaunchPid = null;
    try {
      app.lastLaunchPid = await invoke<number>('launch_instance', { instanceId, username: app.account.name });
      app.installedInstanceIds = [...new Set([...app.installedInstanceIds, instanceId])];
      app.launchMessage = `Minecraft started (process ${app.lastLaunchPid}).`;
    } catch (error) {
      app.launchMessage = '';
      throw error;
    } finally {
      app.launchingInstanceId = '';
    }
  });
}

/** Starts a version, creating its instance the first time it's picked. */
export async function playVersion(version: string, fabric: boolean) {
  const type = fabric ? 'fabric' : 'vanilla';
  const find = () => app.instances.find((item) => item.mc_version === version && (item.loader?.type ?? 'vanilla') === type);
  if (!find()) {
    const name = `${version} ${fabric ? 'Fabric' : 'Vanilla'}`;
    await (fabric ? createFabricInstance(name, version) : createInstance(name, version));
  }
  const instance = find();
  if (!instance) return;
  selectInstance(instance.id);
  await launchMinecraftInstance(instance.id);
}
