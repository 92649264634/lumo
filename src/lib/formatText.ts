/** 结构化语法高亮与折叠树模型：避免把用户输入拼进 innerHTML。 */

/** 转义 / 去转义的作用对象：优先当前输出（如压缩结果），无输出时回退输入区；空输入不复用旧结果。 */
export function escapeSource(input: string, lastOutput: string): string {
  if (!input.trim()) return '';
  return lastOutput ? lastOutput.replace(/\r?\n$/, '') : input;
}

export interface TextToken {
  text: string;
  cls?: 'key' | 'str' | 'num' | 'bool' | 'punc' | 'cmt';
}

export interface TreeNode {
  id: string;
  key: string | null;
  depth: number;
  container: boolean;
  isArray: boolean;
  isLast: boolean;
  valueTokens: TextToken[];
  children: TreeNode[];
}

function primitiveTokens(value: unknown): TextToken[] {
  if (value === null) return [{ text: 'null', cls: 'bool' }];
  if (typeof value === 'string') return [{ text: JSON.stringify(value), cls: 'str' }];
  if (typeof value === 'number') return [{ text: String(value), cls: 'num' }];
  if (typeof value === 'boolean') return [{ text: String(value), cls: 'bool' }];
  return [{ text: String(value) }];
}

function pathId(path: (string | number)[]): string {
  return JSON.stringify(path);
}

/** 构建可折叠树；路径用数组序列化，避免键名含 `.` 时发生路径碰撞。 */
export function buildTree(parsed: unknown): TreeNode[] {
  const visit = (
    key: string | null,
    value: unknown,
    depth: number,
    path: (string | number)[],
    isLast: boolean,
  ): TreeNode => {
    const id = pathId(path);
    // key 由树组件统一渲染；valueTokens 只承载值，避免键名重复输出。
    if (value === null || typeof value !== 'object') {
      return {
        id,
        key,
        depth,
        container: false,
        isArray: false,
        isLast,
        valueTokens: primitiveTokens(value),
        children: [],
      };
    }
    const isArray = Array.isArray(value);
    const entries: [string | null, unknown, string | number][] = isArray
      ? (value as unknown[]).map((item, i) => [null, item, i])
      : Object.entries(value as Record<string, unknown>).map(([k, v]) => [k, v, k]);
    const children = entries.map(([childKey, childValue, segment], index) =>
      visit(childKey, childValue, depth + 1, [...path, segment], index === entries.length - 1),
    );
    return {
      id,
      key,
      depth,
      container: true,
      isArray,
      isLast,
      valueTokens: [],
      children,
    };
  };
  return [visit(null, parsed, 0, ['$'], true)];
}

export function collectContainerIds(nodes: TreeNode[]): string[] {
  const ids: string[] = [];
  const walk = (list: TreeNode[]) => {
    for (const node of list) {
      if (node.container) {
        ids.push(node.id);
        walk(node.children);
      }
    }
  };
  walk(nodes);
  return ids;
}

/** 逐行高亮 JSON 纯文本。 */
export function highlightJson(text: string): TextToken[][] {
  const tokenRe = /("(?:\\.|[^"\\])*")(\s*:)?|(-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|\b(true|false|null)\b/g;
  return text.split('\n').map((line) => {
    const tokens: TextToken[] = [];
    let cursor = 0;
    for (const match of line.matchAll(tokenRe)) {
      const index = match.index ?? 0;
      if (index > cursor) tokens.push({ text: line.slice(cursor, index) });
      if (match[1]) {
        tokens.push({ text: match[1], cls: match[2] ? 'key' : 'str' });
        if (match[2]) tokens.push({ text: match[2], cls: 'punc' });
      } else if (match[3]) {
        tokens.push({ text: match[3], cls: 'num' });
      } else if (match[4]) {
        tokens.push({ text: match[4], cls: 'bool' });
      }
      cursor = index + match[0].length;
    }
    if (cursor < line.length) tokens.push({ text: line.slice(cursor) });
    return tokens;
  });
}

/** 逐行高亮 YAML：仅识别引号外的 `#` 注释，保护引号内的 `#`。 */
export function highlightYaml(text: string): TextToken[][] {
  return text.split('\n').map((line) => {
    let commentAt = -1;
    let inSingle = false;
    let inDouble = false;
    let prev = '';
    for (let i = 0; i < line.length; i++) {
      const ch = line[i];
      if (ch === "'" && !inDouble) inSingle = !inSingle;
      else if (ch === '"' && !inSingle) inDouble = !inDouble;
      else if (ch === '#' && !inSingle && !inDouble && (i === 0 || /\s/.test(prev))) {
        commentAt = i;
        break;
      }
      prev = ch;
    }
    const code = commentAt >= 0 ? line.slice(0, commentAt) : line;
    const comment = commentAt >= 0 ? line.slice(commentAt) : '';
    const tokens: TextToken[] = [];
    const keyMatch = code.match(/^(\s*-?\s*)([\w\-\u4e00-\u9fa5]+)(:)/);
    let rest = code;
    if (keyMatch) {
      tokens.push({ text: keyMatch[1] });
      tokens.push({ text: keyMatch[2], cls: 'key' });
      tokens.push({ text: keyMatch[3], cls: 'punc' });
      rest = code.slice(keyMatch[0].length);
    }
    const strRe = /("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')/g;
    let cursor = 0;
    for (const match of rest.matchAll(strRe)) {
      const index = match.index ?? 0;
      if (index > cursor) tokens.push({ text: rest.slice(cursor, index) });
      tokens.push({ text: match[0], cls: 'str' });
      cursor = index + match[0].length;
    }
    if (cursor < rest.length) tokens.push({ text: rest.slice(cursor) });
    if (comment) tokens.push({ text: comment, cls: 'cmt' });
    return tokens;
  });
}
