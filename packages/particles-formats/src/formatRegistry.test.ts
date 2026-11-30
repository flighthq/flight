import { ImportDiagnosticSeverity } from '@flighthq/importdiagnostics/contract';
import { createParticleEmitterConfig } from '@flighthq/particles/contract';

import {
  detectRegisteredParticleFormat,
  getParticleFormatCodec,
  getRegisteredParticleFormatAt,
  getRegisteredParticleFormatCount,
  getRegisteredParticleFormats,
  hasRegisteredParticleFormat,
  parseRegisteredParticleFormat,
  registerParticleFormat,
  unregisterParticleFormat,
} from './formatRegistry.ts';
import { parseParticleConfig, parseParticleConfigDocument } from './parseParticleConfig.ts';
import type { ParticleFormatCodec } from './types.ts';

// A minimal test codec for use across all tests
const TEST_KIND = 'test.MyFormat';
const testCodec: ParticleFormatCodec = {
  detect: (text) => text.startsWith('MY_FORMAT:'),
  parseToConfig: (text) => createParticleEmitterConfig({ maxParticles: parseInt(text.slice(10), 10) || 50 }),
  parseToDocument: (text) => ({
    config: createParticleEmitterConfig({ maxParticles: parseInt(text.slice(10), 10) || 50 }),
    diagnostics: [],
  }),
  serialize: () => ({ text: 'MY_FORMAT:50', warnings: [] }),
};

describe('detectRegisteredParticleFormat', () => {
  it('returns the kind when a codec detects the input', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    expect(detectRegisteredParticleFormat('MY_FORMAT:100')).toBe(TEST_KIND);
    unregisterParticleFormat(TEST_KIND);
  });
  it('returns null when no codec matches', () => {
    expect(detectRegisteredParticleFormat('totally unknown')).toBeNull();
  });
  it('ignores codecs that throw in detect()', () => {
    const throwingCodec: ParticleFormatCodec = {
      ...testCodec,
      detect: () => {
        throw new Error('boom');
      },
    };
    registerParticleFormat(TEST_KIND, throwingCodec);
    expect(() => detectRegisteredParticleFormat('anything')).not.toThrow();
    unregisterParticleFormat(TEST_KIND);
  });
});

describe('getParticleFormatCodec', () => {
  it('returns null when no codec is registered for the kind', () => {
    expect(getParticleFormatCodec('nope.Missing')).toBeNull();
  });
  it('returns the registered codec', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    expect(getParticleFormatCodec(TEST_KIND)).toBe(testCodec);
    unregisterParticleFormat(TEST_KIND);
  });
});

describe('getRegisteredParticleFormatAt', () => {
  it('returns a newly registered kind at its insertion index', () => {
    const index = getRegisteredParticleFormats().length;
    registerParticleFormat(TEST_KIND, testCodec);
    try {
      expect(getRegisteredParticleFormatAt(index)).toBe(TEST_KIND);
    } finally {
      unregisterParticleFormat(TEST_KIND);
    }
  });

  it('returns null for out-of-range indexes', () => {
    expect(getRegisteredParticleFormatAt(-1)).toBeNull();
    expect(getRegisteredParticleFormatAt(getRegisteredParticleFormats().length)).toBeNull();
  });
});

describe('getRegisteredParticleFormatCount', () => {
  it('counts distinct kinds across registration, replacement, and removal', () => {
    const count = getRegisteredParticleFormats().length;
    expect(getRegisteredParticleFormatCount()).toBe(count);
    registerParticleFormat(TEST_KIND, testCodec);
    try {
      expect(getRegisteredParticleFormatCount()).toBe(count + 1);
      registerParticleFormat(TEST_KIND, { ...testCodec });
      expect(getRegisteredParticleFormatCount()).toBe(count + 1);
    } finally {
      unregisterParticleFormat(TEST_KIND);
    }
    expect(getRegisteredParticleFormatCount()).toBe(count);
  });
});

describe('getRegisteredParticleFormats', () => {
  it('returns an array including newly registered kinds', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    expect(getRegisteredParticleFormats()).toContain(TEST_KIND);
    unregisterParticleFormat(TEST_KIND);
  });
  it('does not include unregistered kinds', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    unregisterParticleFormat(TEST_KIND);
    expect(getRegisteredParticleFormats()).not.toContain(TEST_KIND);
  });
});

describe('hasRegisteredParticleFormat', () => {
  it('reports membership before registration, after registration, and after removal', () => {
    expect(hasRegisteredParticleFormat(TEST_KIND)).toBe(false);
    registerParticleFormat(TEST_KIND, testCodec);
    try {
      expect(hasRegisteredParticleFormat(TEST_KIND)).toBe(true);
    } finally {
      unregisterParticleFormat(TEST_KIND);
    }
    expect(hasRegisteredParticleFormat(TEST_KIND)).toBe(false);
  });
});

describe('parseRegisteredParticleFormat', () => {
  it('parses using the registered codec and returns config and format', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    const result = parseRegisteredParticleFormat('MY_FORMAT:75', TEST_KIND);
    expect(result.format).toBe(TEST_KIND);
    expect(result.config.maxParticles).toBe(75);
    expect(result.diagnostics).toEqual([]);
    unregisterParticleFormat(TEST_KIND);
  });
  it('reports particles.unknown-format (Reject) when no codec is registered', () => {
    const result = parseRegisteredParticleFormat('whatever', 'nope.Missing');
    expect(result.config).toBeDefined();
    const crumb = result.diagnostics.find((d) => d.kind === 'particles.unknown-format');
    expect(crumb).toBeDefined();
    expect(crumb!.severity).toBe(ImportDiagnosticSeverity.Reject);
    expect(crumb!.origin).toBe('parseRegisteredParticleFormat');
  });
  it('catches codec parse errors and reports particles.parse-error (Reject) with the message', () => {
    const errCodec: ParticleFormatCodec = {
      ...testCodec,
      parseToDocument: () => {
        throw new Error('bad input');
      },
    };
    registerParticleFormat(TEST_KIND, errCodec);
    const result = parseRegisteredParticleFormat('MY_FORMAT:bad', TEST_KIND);
    const crumb = result.diagnostics.find((d) => d.kind === 'particles.parse-error');
    expect(crumb).toBeDefined();
    expect(crumb!.severity).toBe(ImportDiagnosticSeverity.Reject);
    expect(crumb!.origin).toBe('parseRegisteredParticleFormat');
    expect(crumb!.detail?.message).toBe('bad input');
    unregisterParticleFormat(TEST_KIND);
  });
  it('passes shared parse options to the registered codec', () => {
    let textureSize: number | undefined;
    registerParticleFormat(TEST_KIND, {
      ...testCodec,
      parseToDocument: (text, options) => {
        textureSize = options?.textureSize;
        return testCodec.parseToDocument(text, options);
      },
    });
    parseRegisteredParticleFormat('MY_FORMAT:75', TEST_KIND, { textureSize: 32 });
    expect(textureSize).toBe(32);
    unregisterParticleFormat(TEST_KIND);
  });
});

describe('registerParticleFormat', () => {
  it('is last-write-wins: second registration replaces the first', () => {
    const codec1: ParticleFormatCodec = { ...testCodec, detect: () => true };
    const codec2: ParticleFormatCodec = { ...testCodec, detect: () => false };
    registerParticleFormat(TEST_KIND, codec1);
    registerParticleFormat(TEST_KIND, codec2);
    expect(getParticleFormatCodec(TEST_KIND)).toBe(codec2);
    unregisterParticleFormat(TEST_KIND);
  });
  it('extends both unified parsers without editing their dispatch code', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    expect(parseParticleConfig('MY_FORMAT:125').maxParticles).toBe(125);
    expect(parseParticleConfigDocument('MY_FORMAT:125')).toMatchObject({
      diagnostics: [],
      format: TEST_KIND,
    });
    unregisterParticleFormat(TEST_KIND);
  });
});

describe('unregisterParticleFormat', () => {
  it('returns true when a codec is found and removed', () => {
    registerParticleFormat(TEST_KIND, testCodec);
    expect(unregisterParticleFormat(TEST_KIND)).toBe(true);
  });
  it('returns false when no codec was registered for the kind', () => {
    expect(unregisterParticleFormat('nope.NotRegistered')).toBe(false);
  });
});
