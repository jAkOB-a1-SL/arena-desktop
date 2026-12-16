function parts(version: string): number[] {
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version)) {
    throw new Error('Invalid stable version');
  }
  const numbers = version.split('.').map(Number);
  if (!numbers.every(Number.isSafeInteger)) throw new Error('Version out of range');
  return numbers;
}

export function newerRelease(installed: string, tag: unknown): boolean {
  if (typeof tag !== 'string' || !tag.startsWith('v')) throw new Error('Invalid tag');
  const current = parts(installed);
  const available = parts(tag.slice(1));
  const index = available.findIndex((value, index) => value !== current[index]);
  return index >= 0 && available[index] > current[index];
}

export async function checkRelease(repository: string, installed: string): Promise<string> {
  const response = await fetch(`https://api.github.com/repos/${repository}/releases/latest`, {
    credentials: 'omit', redirect: 'error', referrerPolicy: 'no-referrer',
    signal: AbortSignal.timeout(10000), cache: 'no-store',
  });
  if (response.status === 404) return 'No public release found.';
  if (!response.ok) throw new Error('Update check failed');
  const release = await response.json();
  return newerRelease(installed, release.tag_name)
    ? `${release.tag_name} available. Verify the checksum before installing.`
    : 'You’re up to date.';
}
