import targets from '../platforms.json';

export function isSupportedHost(platform = process.platform, architecture = process.arch): boolean {
  return Object.hasOwn(targets, `${platform}-${architecture}`);
}
