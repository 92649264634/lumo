import assert from 'node:assert/strict';
import test from 'node:test';
import {
  parseMarkdown,
  stripLeadingReleaseHeading,
  type InlineToken,
  type MarkdownBlock,
} from '../src/lib/markdown.ts';

function flattenInline(tokens: InlineToken[]): string {
  return tokens
    .map((token) => {
      if (token.kind === 'text' || token.kind === 'code') return token.text;
      if (token.kind === 'break') return '\n';
      return flattenInline(token.children);
    })
    .join('');
}

test('parses release notes headings, lists, inline formatting, and quotes', () => {
  const notes = `## Lumo v1.0.7

### 新增

- 支持 **浏览器收藏夹** 导入，详见 \`bookmarks.rs\`
- 链接 [发布页](https://github.com/92649264634/lumo/releases)

### 安装包

> macOS 需要重新授权
`;
  const stripped = stripLeadingReleaseHeading(notes, '1.0.7');
  assert.ok(!stripped.includes('Lumo v1.0.7'));
  const blocks = parseMarkdown(stripped);
  assert.deepEqual(
    blocks.map((block) => block.type),
    ['heading', 'list', 'heading', 'quote'],
  );
  const firstList = blocks[1] as Extract<MarkdownBlock, { type: 'list' }>;
  assert.equal(firstList.ordered, false);
  assert.equal(firstList.items.length, 2);
  assert.deepEqual(firstList.items[0].tokens, [
    { kind: 'text', text: '支持 ' },
    { kind: 'strong', children: [{ kind: 'text', text: '浏览器收藏夹' }] },
    { kind: 'text', text: ' 导入，详见 ' },
    { kind: 'code', text: 'bookmarks.rs' },
  ]);
  assert.equal(flattenInline(firstList.items[1].tokens), '链接 发布页');
  assert.ok(firstList.items[1].tokens.some((token) => token.kind === 'link'));
});

test('keeps snake_case literal and rejects unsafe link targets', () => {
  const blocks = parseMarkdown('使用 quicklink_import_bookmarks，不执行 [危险](javascript:alert(1))');
  assert.equal(blocks.length, 1);
  const paragraph = blocks[0] as Extract<MarkdownBlock, { type: 'paragraph' }>;
  assert.equal(
    flattenInline(paragraph.tokens),
    '使用 quicklink_import_bookmarks，不执行 [危险](javascript:alert(1))',
  );
  assert.ok(!paragraph.tokens.some((token) => token.kind === 'link'));
});

test('parses nested lists, fenced code, rules, and line breaks', () => {
  const blocks = parseMarkdown(`- 一级
  - 二级
- 另一项

---

\`\`\`json
{"ok": true}
\`\`\`

多行
段落`);
  assert.deepEqual(
    blocks.map((block) => block.type),
    ['list', 'rule', 'code', 'paragraph'],
  );
  const list = blocks[0] as Extract<MarkdownBlock, { type: 'list' }>;
  assert.deepEqual(
    list.items.map((item) => item.depth),
    [0, 1, 0],
  );
  const code = blocks[2] as Extract<MarkdownBlock, { type: 'code' }>;
  assert.equal(code.text, '{"ok": true}');
  const paragraph = blocks[3] as Extract<MarkdownBlock, { type: 'paragraph' }>;
  assert.deepEqual(paragraph.tokens, [
    { kind: 'text', text: '多行' },
    { kind: 'break' },
    { kind: 'text', text: '段落' },
  ]);
});

test('strips only a leading release heading matching the version', () => {
  assert.equal(stripLeadingReleaseHeading('## Lumo v1.0.7\n\n正文', '1.0.7'), '正文');
  assert.equal(
    stripLeadingReleaseHeading('## v1.0.7\n\n正文', '1.0.7'),
    '正文',
  );
  assert.equal(
    stripLeadingReleaseHeading('## 更新说明\n\n正文', '1.0.7'),
    '## 更新说明\n\n正文',
  );
});
