import { test } from 'node:test';
import assert from 'node:assert/strict';
import { checkRelease, newerRelease } from '../src/services/updates.ts';

test('stable versions are compared numerically, not lexically', () => {
  assert.equal(newerRelease('1.9.0', 'v1.10.0'), true);
  assert.equal(newerRelease('0.1.0', 'v0.1.0'), false);
  assert.equal(newerRelease('2.0.0', 'v1.99.0'), false);
  assert.equal(newerRelease('0.1.0', 'v0.1.1'), true);
});

test('invalid and prerelease tags cannot prompt an update', () => {
  for (const tag of ['1.0.0', 'v2.0.0-beta', 'v02.1.0', 'v1.2.3/', null, 3]) {
    assert.throws(() => newerRelease('1.0.0', tag));
  }
});

test('manual update check uses no credentials and ignores asset URLs', async context => {
  context.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(url, 'https://api.github.com/repos/test/arena-desktop/releases/latest');
    assert.equal(options.credentials, 'omit');
    assert.equal(options.redirect, 'error');
    return Response.json({ tag_name: 'v0.2.0', html_url: 'not-used' });
  });
  assert.match(await checkRelease('test/arena-desktop', '0.1.0'), /^v0.2.0 available/);
});
