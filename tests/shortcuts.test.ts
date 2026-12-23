import assert from 'node:assert/strict';
import test from 'node:test';
import { rowIndexFromKey, rowIndexShortcut } from '../src/lib/rowShortcuts.ts';

test('row shortcuts render ⌘N on macOS and Ctrl+N on Windows', () => {
  assert.equal(rowIndexShortcut(0, true), '⌘1');
  assert.equal(rowIndexShortcut(8, true), '⌘9');
  assert.equal(rowIndexShortcut(0, false), 'Ctrl+1');
  assert.equal(rowIndexShortcut(8, false), 'Ctrl+9');
  assert.equal(rowIndexShortcut(9, false), undefined);
  assert.equal(rowIndexShortcut(-1, false), undefined);
  assert.equal(rowIndexShortcut(1.5, false), undefined);
});

test('row index keys accept only 1-9', () => {
  assert.equal(rowIndexFromKey('1'), 0);
  assert.equal(rowIndexFromKey('9'), 8);
  assert.equal(rowIndexFromKey('0'), null);
  assert.equal(rowIndexFromKey('10'), null);
  assert.equal(rowIndexFromKey('a'), null);
  assert.equal(rowIndexFromKey(''), null);
});
