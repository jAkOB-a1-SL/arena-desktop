import { test } from 'node:test';
import assert from 'node:assert/strict';
import { initialBrowser, returnAction, transition } from '../src/services/browser.ts';

const site = { type: 'surface', payload: 'site' };
const settings = { type: 'surface', payload: 'settings' };
const started = { type: 'started' };
const loaded = { type: 'status', payload: ['arena.ai', false, true, false] };
const failed = { type: 'failure', payload: 'Offline' };

test('initialization failure keeps settings visible and Home available', function () {
  const state = transition(initialBrowser, { type: 'notice', payload: 'Profile unavailable' });
  assert.equal(state.browsing, false);
  assert.equal(state.notice, 'Profile unavailable');
  assert.equal(returnAction(state), 'home');
});

test('a hidden view can finish loading without closing preferences', function () {
  const state = [site, started, settings, loaded].reduce(transition, initialBrowser);
  assert.equal(state.browsing, false);
  assert.equal(state.loading, false);
  assert.equal(returnAction(state), 'resume');
  const resumed = transition(state, site);
  assert.equal(resumed.browsing, true);
  assert.equal(resumed.back, true);
  assert.equal(resumed.forward, false);
  assert.equal(resumed.host, 'arena.ai');
});

test('failure persists through final status and preferences until a new load', function () {
  const state = [site, started, failed, loaded, settings].reduce(transition, initialBrowser);
  assert.equal(state.failure, 'Offline');
  assert.equal(returnAction(state), 'home');
  const retry = [site, started].reduce(transition, state);
  assert.equal(retry.failure, '');
  assert.equal(retry.loading, true);
  assert.equal(returnAction(retry), 'resume');
});

test('a late loading notification cannot restart a failed navigation', function () {
  const late = { type: 'status', payload: ['arena.ai', true, true, false] };
  const state = [site, started, failed, late].reduce(transition, initialBrowser);
  assert.equal(state.failure, 'Offline');
  assert.equal(state.loading, false);
  assert.equal(state.back, true);
  assert.equal(returnAction(state), 'home');
  const retry = transition(state, started);
  assert.equal(retry.loading, true);
  assert.equal(retry.failure, '');
});

test('returning from preferences preserves both directions of an existing history', function () {
  const middle = { type: 'status', payload: ['arena.ai', false, true, true] };
  const hidden = [site, started, loaded, middle, settings].reduce(transition, initialBrowser);
  assert.equal(returnAction(hidden), 'resume');
  const resumed = transition(hidden, site);
  assert.equal(resumed.back, true);
  assert.equal(resumed.forward, true);
  assert.equal(resumed.loading, false);
});

test('stopping an empty view allows a fresh request', function () {
  const state = [site, started, { type: 'stopped' }].reduce(transition, initialBrowser);
  assert.equal(state.loading, false);
  assert.equal(returnAction(state), 'home');
});

test('history updates replace both flags and transient notices clear', function () {
  const state = [site, loaded, { type: 'notice', payload: 'Canceled' },
    { type: 'status', payload: ['arena.ai', false, false, true] },
    { type: 'dismiss' }].reduce(transition, initialBrowser);
  assert.equal(state.back, false);
  assert.equal(state.forward, true);
  assert.equal(state.notice, '');
  assert.equal(initialBrowser.hasSite, false);
});
