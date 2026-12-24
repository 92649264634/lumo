import assert from 'node:assert/strict';
import test from 'node:test';
import {
  buildTree,
  collectContainerIds,
  escapeSource,
  highlightJson,
  highlightYaml,
} from '../src/lib/formatText.ts';

test('tree paths use serialized arrays so dotted keys never collide', () => {
  const tree = buildTree({ 'a.b': { c: 1 }, a: { 'b.c': { d: 2 } } });
  const ids = collectContainerIds(tree);
  assert.ok(ids.includes('["$","a.b"]'));
  assert.ok(ids.includes('["$","a","b.c"]'));
  assert.equal(new Set(ids).size, ids.length);
});

test('tree leaf valueTokens contain only the value so keys are never duplicated', () => {
  const tree = buildTree({ user_name: '张三', items: ['a', 'b'], nested: { key: 'value' } });
  const root = tree[0];
  assert.equal(root.key, null);
  assert.equal(root.isLast, true);
  assert.deepEqual(root.valueTokens, []);

  const user = root.children[0];
  assert.equal(user.key, 'user_name');
  assert.equal(user.isLast, false);
  assert.deepEqual(user.valueTokens, [{ text: '"张三"', cls: 'str' }]);

  const items = root.children[1];
  assert.equal(items.key, 'items');
  assert.equal(items.isLast, false);
  assert.deepEqual(items.valueTokens, []);
  assert.equal(items.children[0].key, null);
  assert.equal(items.children[0].isLast, false);
  assert.deepEqual(items.children[0].valueTokens, [{ text: '"a"', cls: 'str' }]);
  assert.equal(items.children[1].isLast, true);
});

test('highlightYaml protects quoted hash and marks trailing comment', () => {
  const lines = highlightYaml('name: "a # b" # 注释\n# 整行注释');
  assert.ok(lines[0].some((t) => t.cls === 'str' && t.text === '"a # b"'));
  assert.ok(lines[0].some((t) => t.cls === 'cmt' && t.text === '# 注释'));
  assert.ok(lines[1].every((t) => t.cls === 'cmt'));
});

test('highlightJson marks keys strings numbers and booleans', () => {
  const tokens = highlightJson('{"a": "x", "n": 12, "ok": true}')[0];
  assert.ok(tokens.some((t) => t.cls === 'key' && t.text === '"a"'));
  assert.ok(tokens.some((t) => t.cls === 'str' && t.text === '"x"'));
  assert.ok(tokens.some((t) => t.cls === 'num' && t.text === '12'));
  assert.ok(tokens.some((t) => t.cls === 'bool' && t.text === 'true'));
});

test('escapeSource prefers current output so minified JSON escapes without newlines', () => {
  const input = '{\n  "a": 1\n}\n';
  const minified = '{"a":1}';
  assert.equal(escapeSource(input, minified), minified);
  assert.equal(escapeSource(input, '{\n  "a": 1\n}\n'), '{\n  "a": 1\n}');
  assert.equal(escapeSource(input, ''), input);
  assert.equal(escapeSource('   ', minified), '');
});
