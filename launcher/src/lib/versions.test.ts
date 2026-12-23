import { describe, expect, it } from 'vitest';
import { families, hasFabric } from './versions';

describe('families', () => {
  it('groups releases by line and keeps their order', () => {
    expect(families(['26.1.1', '26.1', '1.21.4', '1.21', '1.20.1'])).toEqual([
      { id: '26.1', versions: ['26.1.1', '26.1'] },
      { id: '1.21', versions: ['1.21.4', '1.21'] },
      { id: '1.20', versions: ['1.20.1'] }
    ]);
  });

  it('leaves out releases older than 1.8', () => {
    expect(families(['1.8.9', '1.7.10', '1.0']).map((family) => family.id)).toEqual(['1.8']);
  });

  it('knows where Fabric starts', () => {
    expect([hasFabric('1.13'), hasFabric('1.14'), hasFabric('26.1')]).toEqual([false, true, true]);
  });
});
