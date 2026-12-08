import { createSignal } from '@flighthq/signals/contract';

import {
  closeTcpSocketConnection,
  closeTcpSocketListener,
  connectTcpSocket,
  createTcpSocketAccepted,
  createTcpSocketOptions,
  getTcpSocketAcceptedHost,
  getTcpSocketAcceptedPort,
  getTcpSocketListenerLocalHost,
  getTcpSocketListenerLocalPort,
  listenTcpSocket,
  takeTcpSocketConnection,
} from './tcpSocket.ts';
import type { TcpSocketAccepted } from './types.ts';

function fixtureConnection() {
  return {
    closeTcpSocketConnection: vi.fn(),
    readable: new ReadableStream<Uint8Array>(),
    writable: new WritableStream<Uint8Array>(),
  };
}

function fixtureListener() {
  return {
    close: vi.fn(),
    localHost: '127.0.0.1',
    localPort: 30101,
    onTcpSocketAccepted: createSignal<TcpSocketAccepted>(),
    onTcpSocketListenerClose: createSignal<void>(),
  };
}

describe('closeTcpSocketConnection', () => {
  it('closes the supplied underlying stream pair', () => {
    const connection = fixtureConnection();
    closeTcpSocketConnection(connection);
    expect(connection.closeTcpSocketConnection).toHaveBeenCalledTimes(1);
  });
});

describe('closeTcpSocketListener', () => {
  it('closes the listener through its backend', () => {
    const listener = fixtureListener();
    closeTcpSocketListener(listener);
    expect(listener.close).toHaveBeenCalledTimes(1);
  });
});

describe('connectTcpSocket', () => {
  it('passes options to an explicit TCP capability and diagnoses absence', async () => {
    const connection = fixtureConnection();
    const connect = vi.fn(async () => connection);
    const options = createTcpSocketOptions('localhost', 30000);
    await expect(connectTcpSocket(undefined, options)).rejects.toMatchObject({ name: 'NotSupportedError' });
    await expect(connectTcpSocket({ connect }, options)).resolves.toBe(connection);
    expect(connect).toHaveBeenCalledWith(options);
  });
});

describe('createTcpSocketAccepted', () => {
  it('captures the remote address and emits the supplied connection', () => {
    const connection = fixtureConnection();
    expect(createTcpSocketAccepted('::1', 40203, connection)).toEqual({
      connection,
      host: '::1',
      port: 40203,
    });
  });
});

describe('createTcpSocketOptions', () => {
  it('preserves an explicit bind address and ephemeral port', () => {
    expect(createTcpSocketOptions('::1', 0)).toEqual({ host: '::1', port: 0 });
  });
});

describe('getTcpSocketAcceptedHost', () => {
  it('reads the remote address', () => {
    expect(getTcpSocketAcceptedHost(createTcpSocketAccepted('::1', 21, fixtureConnection()))).toBe('::1');
  });
});

describe('getTcpSocketAcceptedPort', () => {
  it('reads the remote port', () => {
    expect(getTcpSocketAcceptedPort(createTcpSocketAccepted('::1', 21, fixtureConnection()))).toBe(21);
  });
});

describe('getTcpSocketListenerLocalHost', () => {
  it('reads the local bind address', () => {
    expect(getTcpSocketListenerLocalHost(fixtureListener())).toBe('127.0.0.1');
  });
});

describe('getTcpSocketListenerLocalPort', () => {
  it('reads the assigned local port', () => {
    expect(getTcpSocketListenerLocalPort(fixtureListener())).toBe(30101);
  });
});

describe('listenTcpSocket', () => {
  it('only opens listeners through the supplied capability', () => {
    const listener = fixtureListener();
    const listen = vi.fn(() => listener);
    const options = createTcpSocketOptions('127.0.0.1', 0);
    expect(listenTcpSocket(null, options)).toBeNull();
    expect(listenTcpSocket({ listen }, options)).toBe(listener);
    expect(listen).toHaveBeenCalledWith(options);
  });

  it('rejects invalid ports before calling the provider', () => {
    const listen = vi.fn(() => fixtureListener());
    for (const port of [-1, 65_536, 1.5, Number.NaN]) {
      expect(listenTcpSocket({ listen }, createTcpSocketOptions('127.0.0.1', port))).toBeNull();
    }
    expect(listen).not.toHaveBeenCalled();
  });
});

describe('takeTcpSocketConnection', () => {
  it('moves the connection out once', () => {
    const connection = fixtureConnection();
    const accepted = createTcpSocketAccepted('::1', 40203, connection);
    expect(takeTcpSocketConnection(accepted)).toBe(connection);
    expect(takeTcpSocketConnection(accepted)).toBeNull();
  });
});
