import type {
  HostSocketListenerCapability,
  HostSocketTcpCapability,
  TcpSocketAccepted,
  TcpSocketConnection,
  TcpSocketListener,
  TcpSocketOptions,
} from './types.ts';

export function closeTcpSocketConnection(connection: TcpSocketConnection): void {
  connection.closeTcpSocketConnection();
}

export function closeTcpSocketListener(listener: TcpSocketListener): void {
  listener.close();
}

/** The host resolves the hostname and connects a byte stream. */
export async function connectTcpSocket(
  hostSocketTcp: Readonly<HostSocketTcpCapability> | null | undefined,
  options: Readonly<TcpSocketOptions>,
): Promise<TcpSocketConnection> {
  if (hostSocketTcp == null) {
    throw new DOMException('host.socket.tcp is absent', 'NotSupportedError');
  }
  if (options.host.length === 0 || !Number.isInteger(options.port) || options.port < 1 || options.port > 65535) {
    throw new DOMException('expected a host and a TCP port from 1 through 65535', 'SyntaxError');
  }
  return hostSocketTcp.connect(options);
}

/** Creates the one-take value the host emits to listener subscribers. */
export function createTcpSocketAccepted(
  host: string,
  port: number,
  connection: TcpSocketConnection,
): TcpSocketAccepted {
  return { connection, host, port };
}

export function createTcpSocketOptions(host: string, port: number): TcpSocketOptions {
  return { host, port };
}

export function getTcpSocketAcceptedHost(accepted: Readonly<TcpSocketAccepted>): string {
  return accepted.host;
}

export function getTcpSocketAcceptedPort(accepted: Readonly<TcpSocketAccepted>): number {
  return accepted.port;
}

export function getTcpSocketListenerLocalHost(listener: Readonly<TcpSocketListener>): string {
  return listener.localHost;
}

export function getTcpSocketListenerLocalPort(listener: Readonly<TcpSocketListener>): number {
  return listener.localPort;
}

/** Listens on a numeric local IP address. Port zero requests an ephemeral port. */
export function listenTcpSocket(
  hostSocketListener: Readonly<HostSocketListenerCapability> | null | undefined,
  options: Readonly<TcpSocketOptions>,
): TcpSocketListener | null {
  if (!Number.isInteger(options.port) || options.port < 0 || options.port > 65535) return null;
  return hostSocketListener?.listen(options) ?? null;
}

export function takeTcpSocketConnection(accepted: TcpSocketAccepted): TcpSocketConnection | null {
  const connection = accepted.connection;
  accepted.connection = null;
  return connection;
}
