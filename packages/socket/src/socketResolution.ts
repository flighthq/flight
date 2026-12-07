import type { HostSocketResolutionCapability } from './types.ts';

/** Resolves an ASCII hostname or numeric IP address through the explicitly supplied resolver. */
export async function resolveSocketHostname(
  hostSocketResolution: Readonly<HostSocketResolutionCapability> | null | undefined,
  hostname: string,
): Promise<string[]> {
  if (hostSocketResolution == null) {
    throw new DOMException('host.socket.resolution is absent', 'NotSupportedError');
  }
  if (hostname.length === 0 || /[^!-~]/u.test(hostname)) {
    throw new DOMException('expected an ASCII hostname or numeric IP address', 'SyntaxError');
  }
  return hostSocketResolution.resolveHostname(hostname);
}
