import type { HostSocketDatagramCapability, UdpDatagram, UdpSocket, UdpSocketOptions } from './types.ts';

export function bindUdpSocket(
  hostSocketDatagram: Readonly<HostSocketDatagramCapability> | null | undefined,
  options: Readonly<UdpSocketOptions>,
): UdpSocket | null {
  if (!isUdpPort(options.port)) return null;
  return hostSocketDatagram?.bind(options) ?? null;
}

export function closeUdpSocket(socket: UdpSocket): void {
  socket.close();
}

/** Uses a numeric local IP address. Port zero requests an ephemeral port. */
export function createUdpSocketOptions(host: string, port: number): UdpSocketOptions {
  return { host, port };
}

export function getUdpDatagramData(datagram: Readonly<UdpDatagram>): Uint8Array {
  return datagram.data;
}

export function getUdpDatagramHost(datagram: Readonly<UdpDatagram>): string {
  return datagram.host;
}

export function getUdpDatagramPort(datagram: Readonly<UdpDatagram>): number {
  return datagram.port;
}

export function getUdpSocketLocalHost(socket: Readonly<UdpSocket>): string {
  return socket.localHost;
}

export function getUdpSocketLocalPort(socket: Readonly<UdpSocket>): number {
  return socket.localPort;
}

/** Sends one complete datagram to a numeric IP address and nonzero port. */
export function sendUdpDatagram(socket: UdpSocket, host: string, port: number, data: Uint8Array): boolean {
  return port !== 0 && isUdpPort(port) && socket.send(host, port, data);
}

function isUdpPort(port: number): boolean {
  return Number.isInteger(port) && port >= 0 && port <= 65535;
}
