import { spawnSync } from 'node:child_process';
import { vsixTarget, vsixName } from './platform.mjs';

const result = spawnSync('vsce', ['package', '--target', vsixTarget, '--out', vsixName, '--allow-missing-repository'], { stdio: 'inherit' });
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;
