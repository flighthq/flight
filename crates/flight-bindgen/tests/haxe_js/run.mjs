// Runs a Haxe JavaScript build of a program written against the generated externs. usage:
//   node run.mjs <haxe output .js> <repository root>
// The build `require`s the SDK packages by name; esbuild resolves them to their TypeScript sources through
// the repository's path mappings and bundles one script, which runs inside a jsdom window. The program's
// own output is printed unchanged for the caller to check.
import { createRequire } from 'node:module';
import { join } from 'node:path';
import vm from 'node:vm';

const [input, root] = process.argv.slice(2);
if (input === undefined || root === undefined) {
  process.stderr.write('usage: node run.mjs <haxe output .js> <repository root>\n');
  process.exit(2);
}
const require = createRequire(join(root, 'package.json'));
const esbuild = require('esbuild');
const { JSDOM } = require('jsdom');

const bundle = await esbuild.build({
  absWorkingDir: root,
  bundle: true,
  entryPoints: [input],
  format: 'iife',
  logLevel: 'error',
  platform: 'browser',
  tsconfig: join(root, 'tsconfig.base.json'),
  write: false,
});

const dom = new JSDOM('<!doctype html><html><body></body></html>', {
  pretendToBeVisual: true,
  runScripts: 'outside-only',
  url: 'http://localhost/',
});
const context = dom.getInternalVMContext();
context.console = console;
vm.runInContext(bundle.outputFiles[0].text, context, { filename: input });
dom.window.close();
