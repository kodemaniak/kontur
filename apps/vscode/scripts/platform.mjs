import { readFileSync } from 'node:fs';

const targets = JSON.parse(readFileSync(new URL('../platforms.json', import.meta.url), 'utf8'));
export const vsixTarget = `${process.platform}-${process.arch}`;
export const rustTarget = targets[vsixTarget];
if (!rustTarget) throw new Error(`Unsupported build host: ${vsixTarget}`);
const { name, version } = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
export const vsixName = `${name}-${vsixTarget}-${version}.vsix`;
