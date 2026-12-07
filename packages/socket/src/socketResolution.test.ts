import { resolveSocketHostname } from './socketResolution.ts';

describe('resolveSocketHostname', () => {
  it('delegates to the provided capability and preserves address order', async () => {
    const resolveHostname = vi.fn(async () => ['::1', '127.0.0.1']);
    await expect(resolveSocketHostname({ resolveHostname }, 'localhost')).resolves.toEqual(['::1', '127.0.0.1']);
    expect(resolveHostname).toHaveBeenCalledWith('localhost');
  });

  it('rejects an absent resolver and invalid input before dispatch', async () => {
    await expect(resolveSocketHostname(undefined, 'localhost')).rejects.toMatchObject({ name: 'NotSupportedError' });
    const resolveHostname = vi.fn();
    for (const name of ['', 'a b', 'é.local']) {
      await expect(resolveSocketHostname({ resolveHostname }, name)).rejects.toMatchObject({ name: 'SyntaxError' });
    }
    expect(resolveHostname).not.toHaveBeenCalled();
  });
});
