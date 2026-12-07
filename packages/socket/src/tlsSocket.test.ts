import { connectTlsSocket, createTlsSocketOptions } from './tlsSocket.ts';

describe('connectTlsSocket', () => {
  it('requires an explicit TLS capability and forwards the verified name', async () => {
    const connection = {
      closeTcpSocketConnection: vi.fn(),
      readable: new ReadableStream<Uint8Array>(),
      writable: new WritableStream<Uint8Array>(),
    };
    const connect = vi.fn(async () => connection);
    const options = createTlsSocketOptions('127.0.0.1', 443, 'localhost');
    await expect(connectTlsSocket(null, options)).rejects.toMatchObject({ name: 'NotSupportedError' });
    await expect(connectTlsSocket({ connect }, { ...options, serverName: '' })).rejects.toMatchObject({
      name: 'SyntaxError',
    });
    await expect(connectTlsSocket({ connect }, options)).resolves.toBe(connection);
    expect(connect).toHaveBeenCalledTimes(1);
    expect(connect).toHaveBeenCalledWith(options);
  });
});

describe('createTlsSocketOptions', () => {
  it('preserves the caller-provided DER view', () => {
    const certificate = new Uint8Array([2, 4, 7]);
    expect(createTlsSocketOptions('127.0.0.1', 443, 'localhost', certificate).rootCertificate).toBe(certificate);
  });
});
