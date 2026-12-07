import type { HostSocketTlsCapability, TcpSocketConnection, TlsSocketOptions } from './types.ts';

/** Connects and authenticates the named server before returning its byte streams. */
export async function connectTlsSocket(
  hostSocketTls: Readonly<HostSocketTlsCapability> | null | undefined,
  options: Readonly<TlsSocketOptions>,
): Promise<TcpSocketConnection> {
  if (hostSocketTls == null) {
    throw new DOMException('host.socket.tls is absent', 'NotSupportedError');
  }
  if (
    options.host.length === 0 ||
    options.serverName.length === 0 ||
    !Number.isInteger(options.port) ||
    options.port < 1 ||
    options.port > 65535
  ) {
    throw new DOMException('expected a host, TLS server name and port from 1 through 65535', 'SyntaxError');
  }
  return hostSocketTls.connect(options);
}

/** Supplies the verified server name and an optional additional DER trust anchor. */
export function createTlsSocketOptions(
  host: string,
  port: number,
  serverName: string,
  rootCertificate?: Uint8Array,
): TlsSocketOptions {
  return { host, port, rootCertificate, serverName };
}
