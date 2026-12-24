// Copies wasm-pack's JavaScript glue into dist. tsc emits nothing for it, because each glue module is
// typed by a committed .d.ts, yet the compiled bridge imports it at run time.
//
//   node copy-wasm-glue.mjs <src> <dest>   one file, from a wasm package's own build script
//   node copy-wasm-glue.mjs                every wasm package, from the root build that release publishes
//
// The second form skips a package whose crate has not been built (`npm run build:wasm`), so a
// TypeScript-only checkout still builds. Publishing refuses such a package instead.
import { copyFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const [src, dest] = process.argv.slice(2);
if (src && dest) {
  copyGlue(src, dest);
} else if (src) {
  console.error('Usage: node copy-wasm-glue.mjs [<src> <dest>]');
  process.exit(1);
} else {
  const packagesDir = join(dirname(fileURLToPath(import.meta.url)), '..', 'packages');
  for (const name of readdirSync(packagesDir).filter((entry) => entry.endsWith('-wasm'))) {
    const glue = join('wasm', `${name.replaceAll('-', '_')}.js`);
    const source = join(packagesDir, name, 'src', glue);
    if (existsSync(source)) copyGlue(source, join(packagesDir, name, 'dist', glue));
  }
}

function copyGlue(from, to) {
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}
