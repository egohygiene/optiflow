// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
// Independent Optiflow integration; no intake script code is copied.
import { readFile } from 'node:fs/promises';
import { VERSION, optimize } from './svgo.mjs';
const policy = JSON.parse(await readFile(new URL('./policy.json', import.meta.url), 'utf8'));
if (VERSION !== '4.0.0' || policy.svgo_version !== VERSION) throw new Error('expected SVGO 4.0.0');
if (process.argv.length === 3 && process.argv[2] === '--identity') {
  process.stdout.write(VERSION + '\n');
} else {
  if (process.argv.length !== 2) throw new Error('unexpected driver arguments');
  const chunks = [];
  let length = 0;
  for await (const chunk of process.stdin) {
    length += chunk.length;
    if (length > 4194304) throw new Error('SVG stdin exceeds ceiling');
    chunks.push(chunk);
  }
  const bytes = Buffer.concat(chunks);
  const source = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  const result = optimize(source, policy.configuration);
  if (typeof result.data !== 'string' || result.data.length === 0) throw new Error('empty SVGO result');
  process.stdout.write(result.data);
}
