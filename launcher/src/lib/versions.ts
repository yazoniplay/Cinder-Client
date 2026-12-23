/** A Minecraft release line such as 1.21, with its releases newest first. */
export interface Family {
  id: string;
  versions: string[];
}

/** Older releases use asset layouts and Java setups the launcher doesn't handle. */
const OLDEST = [1, 8];

export function families(releases: string[]): Family[] {
  const byId = new Map<string, string[]>();
  for (const version of releases) {
    const [major, minor] = version.split('.').map(Number);
    if (!Number.isInteger(major) || !Number.isInteger(minor)) continue;
    if (major < OLDEST[0] || (major === OLDEST[0] && minor < OLDEST[1])) continue;
    const id = `${major}.${minor}`;
    byId.set(id, [...(byId.get(id) ?? []), version]);
  }
  return [...byId].map(([id, versions]) => ({ id, versions }));
}

/** Fabric supports 1.14 and newer. */
export function hasFabric(family: string): boolean {
  const [major, minor] = family.split('.').map(Number);
  return major > 1 || minor >= 14;
}
