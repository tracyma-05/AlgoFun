import assert from 'node:assert/strict';
import { test } from 'node:test';
import { returnPath } from '../src/auth/returnPath.ts';

test('a sign-in returns to a path of the page and nowhere else', () => {
  assert.equal(returnPath({ path: '/sort/quick?n=5' }), '/sort/quick?n=5');
  for (const path of ['//example.com', '/\\example.com', 'https://example.com', 'sort/quick', '', 5, undefined]) assert.equal(returnPath({ path }), '/');
  assert.equal(returnPath(undefined), '/');
  assert.equal(returnPath(null), '/');
});
