// Generated from crates/flight-textlayout/src/type_strings.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import type { TextAutoSize, TextJustification, TextVerticalAlign } from './types.ts';
import { TextWrappedTrailingWhitespace } from './types.ts';

export function getTextAutoSizeString(value: TextAutoSize): string {
  switch (value) {
    case 'center':
      return 'center';
    case 'left':
      return 'left';
    case 'none':
      return 'none';
    case 'right':
      return 'right';
  }
}

export function getTextJustificationString(value: TextJustification): string {
  switch (value) {
    case 'interCharacter':
      return 'interCharacter';
    case 'interWord':
      return 'interWord';
    case 'none':
      return 'none';
  }
}

export function getTextVerticalAlignString(value: TextVerticalAlign): string {
  switch (value) {
    case 'bottom':
      return 'bottom';
    case 'middle':
      return 'middle';
    case 'top':
      return 'top';
  }
}

export function getTextWrappedTrailingWhitespaceString(value: TextWrappedTrailingWhitespace): string {
  switch (value) {
    case TextWrappedTrailingWhitespace.Hang:
      return 'hang';
    case TextWrappedTrailingWhitespace.Preserve:
      return 'preserve';
  }
}

export function parseTextAutoSize(value: string): TextAutoSize | undefined {
  switch (value) {
    case 'center':
      return 'center';
    case 'left':
      return 'left';
    case 'none':
      return 'none';
    case 'right':
      return 'right';
    default:
      return undefined;
  }
}

export function parseTextJustification(value: string): TextJustification | undefined {
  switch (value) {
    case 'interCharacter':
      return 'interCharacter';
    case 'interWord':
      return 'interWord';
    case 'none':
      return 'none';
    default:
      return undefined;
  }
}

export function parseTextVerticalAlign(value: string): TextVerticalAlign | undefined {
  switch (value) {
    case 'bottom':
      return 'bottom';
    case 'middle':
      return 'middle';
    case 'top':
      return 'top';
    default:
      return undefined;
  }
}

export function parseTextWrappedTrailingWhitespace(value: string): TextWrappedTrailingWhitespace | undefined {
  switch (value) {
    case 'hang':
      return TextWrappedTrailingWhitespace.Hang;
    case 'preserve':
      return TextWrappedTrailingWhitespace.Preserve;
    default:
      return undefined;
  }
}
