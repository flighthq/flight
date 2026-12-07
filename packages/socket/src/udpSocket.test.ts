import { createSignal } from '@flighthq/signals/contract';

import type { UdpDatagram } from './types.ts';
import {
  bindUdpSocket,
  closeUdpSocket,
  createUdpSocketOptions,
  getUdpDatagramData,
  getUdpDatagramHost,
  getUdpDatagramPort,
  getUdpSocketLocalHost,
  getUdpSocketLocalPort,
  sendUdpDatagram,
} from './udpSocket.ts';

function fixtureSocket() {
  return {
    close: vi.fn(),
    localHost: '127.0.0.1',
    localPort: 31234,
    onUdpDatagram: createSignal<UdpDatagram>(),
    onUdpSocketClose: createSignal<void>(),
    send: vi.fn(() => true),
  };
}

const packet: UdpDatagram = {
  data: new Uint8Array([4, 9]),
  host: '::1',
  port: 21,
};

describe('bindUdpSocket', () => {
  it('requests the supplied address from the capability and preserves web absence', () => {
    const options = createUdpSocketOptions('127.0.0.1', 0);
    const socket = fixtureSocket();
    const bind = vi.fn(() => socket);
    expect(bindUdpSocket(null, options)).toBeNull();
    expect(bindUdpSocket({ bind }, options)).toBe(socket);
    expect(bindUdpSocket({ bind }, { ...options, port: -1 })).toBeNull();
    expect(bind).toHaveBeenCalledTimes(1);
    expect(bind).toHaveBeenCalledWith(options);
  });
});

describe('closeUdpSocket', () => {
  it('closes the backend handle', () => {
    const socket = fixtureSocket();
    closeUdpSocket(socket);
    expect(socket.close).toHaveBeenCalledTimes(1);
  });
});

describe('createUdpSocketOptions', () => {
  it('preserves an explicit address and ephemeral port request', () => {
    expect(createUdpSocketOptions('::1', 0)).toEqual({ host: '::1', port: 0 });
  });
});

describe('getUdpDatagramData', () => {
  it('retains the packet data without copying it', () => {
    expect(getUdpDatagramData(packet)).toBe(packet.data);
  });
});

describe('getUdpDatagramHost', () => {
  it('reports the sender address', () => {
    expect(getUdpDatagramHost(packet)).toBe('::1');
  });
});

describe('getUdpDatagramPort', () => {
  it('reports the sender port', () => {
    expect(getUdpDatagramPort(packet)).toBe(21);
  });
});

describe('getUdpSocketLocalHost', () => {
  it('reports the bound IP', () => {
    expect(getUdpSocketLocalHost(fixtureSocket())).toBe('127.0.0.1');
  });
});

describe('getUdpSocketLocalPort', () => {
  it('reports the actual bound port', () => {
    expect(getUdpSocketLocalPort(fixtureSocket())).toBe(31234);
  });
});

describe('sendUdpDatagram', () => {
  it('passes one view through, refusing a destination with port zero', () => {
    const socket = fixtureSocket();
    expect(sendUdpDatagram(socket, '::1', 0, packet.data)).toBe(false);
    expect(sendUdpDatagram(socket, '::1', 21, packet.data)).toBe(true);
    expect(socket.send).toHaveBeenCalledTimes(1);
    expect(socket.send).toHaveBeenCalledWith('::1', 21, packet.data);
  });
});
