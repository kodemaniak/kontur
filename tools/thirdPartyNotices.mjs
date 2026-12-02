import { execFileSync } from 'node:child_process';
import { basename, dirname, join, resolve } from 'node:path';
import { readdirSync, readFileSync, statSync } from 'node:fs';

function packageNotice(pkg, directory, source) {
  const identity = `${pkg.name}@${pkg.version}`;
  try {
    const files = readdirSync(directory)
      .filter((name) => /^(unlicense|license|licence|copying|notice)([._-].*)?$/i.test(name))
      .filter((name) => !/\.(?:[cm]?js|ts)$/i.test(name))
      .map((name) => join(directory, name))
      .filter((path) => statSync(path).isFile());
    if (pkg.license_file) {
      const path = resolve(directory, pkg.license_file);
      if (!files.includes(path)) files.push(path);
    }
    const texts = files.map((path) => ({ name: basename(path), text: readFileSync(path, 'utf8').trim() }));
    // Some npm packages ship the full license only in their README.
    if (!texts.length) {
      const readme = readdirSync(directory).find((name) => /^readme\.md$/i.test(name));
      const text = readme && readFileSync(join(directory, readme), 'utf8')
        .split(/^## Licen[cs]e[ \t]*\r?$/im)[1]?.split(/^## /m)[0].trim();
      if (text) texts.push({ name: `${readme} — License`, text });
    }
    if (!texts.length || texts.some(({ text }) => !text)) throw new Error('Missing or empty license/notice text.');
    const body = texts.map(({ name, text }) => `#### ${name}\n\n\`\`\`text\n${text.replace(/[ \t]+$/gm, '')}\n\`\`\``).join('\n\n');
    return { name: pkg.name, version: pkg.version,
      text: `### ${identity} — ${pkg.license ?? 'license identifier not declared'}\nSource: ${source}\n\n${body}` };
  } catch (error) {
    throw new Error(`Cannot collect notices for ${identity}: ${error.message}`, { cause: error });
  }
}

export function collectNpmNotices(appRoot) {
  const directories = execFileSync('npm', ['ls', '--omit=dev', '--all', '--parseable', '--silent'], {
    cwd: appRoot, encoding: 'utf8',
  }).trim().split('\n').slice(1).filter((path) => path.includes('node_modules')).sort();
  return directories.map((directory) => {
    const pkg = JSON.parse(readFileSync(join(directory, 'package.json'), 'utf8'));
    const repository = typeof pkg.repository === 'string' ? pkg.repository : pkg.repository?.url;
    return packageNotice(pkg, directory, repository ?? `https://www.npmjs.com/package/${pkg.name}/v/${pkg.version}`);
  });
}

export function collectRustNotices(repoRoot) {
  const metadata = JSON.parse(execFileSync('cargo', [
    'metadata', '--locked', '--format-version', '1', '--manifest-path', resolve(repoRoot, 'Cargo.toml'),
  ], { cwd: repoRoot, encoding: 'utf8' }));
  const cli = metadata.packages.find((pkg) => pkg.name === 'kontur-cli');
  if (!cli) throw new Error('Could not find kontur-cli in Cargo metadata.');
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const included = new Set();
  function visit(id) {
    if (included.has(id)) return;
    included.add(id);
    for (const dependency of nodes.get(id).deps) visit(dependency.pkg);
  }
  visit(cli.id);
  return metadata.packages.filter((pkg) => included.has(pkg.id) && pkg.source !== null)
    .sort((left, right) => left.name.localeCompare(right.name) || left.version.localeCompare(right.version))
    .map((pkg) => packageNotice(pkg, dirname(pkg.manifest_path), pkg.repository ?? `https://crates.io/crates/${pkg.name}/${pkg.version}`));
}
