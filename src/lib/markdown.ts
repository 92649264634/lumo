export type InlineToken =
  | { kind: 'text'; text: string }
  | { kind: 'code'; text: string }
  | { kind: 'strong'; children: InlineToken[] }
  | { kind: 'em'; children: InlineToken[] }
  | { kind: 'link'; href: string; children: InlineToken[] }
  | { kind: 'break' };

export interface MarkdownListItem {
  depth: number;
  tokens: InlineToken[];
}

export type MarkdownBlock =
  | { type: 'heading'; level: number; tokens: InlineToken[] }
  | { type: 'paragraph'; tokens: InlineToken[] }
  | { type: 'list'; ordered: boolean; items: MarkdownListItem[] }
  | { type: 'quote'; tokens: InlineToken[] }
  | { type: 'code'; text: string }
  | { type: 'rule' };

const ESCAPABLE = /[\\`*_{}[\]()#+\-.!>~|]/;
const HEADING_RE = /^(#{1,6})\s+(.+?)\s*$/;
const RULE_RE = /^(?:(?:-\s*){3,}|(?:\*\s*){3,}|(?:_\s*){3,})$/;
const QUOTE_RE = /^\s*>\s?(.*)$/;
const UNORDERED_RE = /^(\s*)[-*+]\s+(.*)$/;
const ORDERED_RE = /^(\s*)\d+[.)]\s+(.*)$/;

export function isSafeHref(href: string): boolean {
  return /^https?:\/\//i.test(href.trim());
}

function isBlockStart(line: string): boolean {
  const trimmed = line.trim();
  if (!trimmed) return false;
  return (
    trimmed.startsWith('```') ||
    HEADING_RE.test(trimmed) ||
    RULE_RE.test(trimmed) ||
    QUOTE_RE.test(line) ||
    UNORDERED_RE.test(line) ||
    ORDERED_RE.test(line)
  );
}

function indentWidth(raw: string): number {
  let width = 0;
  for (const ch of raw) {
    if (ch === ' ') width += 1;
    else if (ch === '\t') width += 4;
    else break;
  }
  return width;
}

function parseInline(input: string): InlineToken[] {
  const tokens: InlineToken[] = [];
  let text = '';
  const flushText = () => {
    if (text) {
      tokens.push({ kind: 'text', text });
      text = '';
    }
  };
  let i = 0;
  while (i < input.length) {
    const ch = input[i];
    if (ch === '\\' && i + 1 < input.length && ESCAPABLE.test(input[i + 1])) {
      text += input[i + 1];
      i += 2;
      continue;
    }
    if (ch === '\n') {
      flushText();
      tokens.push({ kind: 'break' });
      i += 1;
      continue;
    }
    if (ch === '`') {
      const end = input.indexOf('`', i + 1);
      if (end > i + 1) {
        flushText();
        let code = input.slice(i + 1, end);
        if (code.startsWith(' ') && code.endsWith(' ') && code.trim().length > 0) {
          code = code.slice(1, -1);
        }
        tokens.push({ kind: 'code', text: code });
        i = end + 1;
        continue;
      }
    }
    if (input.startsWith('**', i)) {
      const end = input.indexOf('**', i + 2);
      if (end > i + 2) {
        flushText();
        tokens.push({ kind: 'strong', children: parseInline(input.slice(i + 2, end)) });
        i = end + 2;
        continue;
      }
    }
    if (ch === '*' && input[i + 1] !== '*') {
      const end = input.indexOf('*', i + 1);
      if (end > i + 1) {
        flushText();
        tokens.push({ kind: 'em', children: parseInline(input.slice(i + 1, end)) });
        i = end + 1;
        continue;
      }
    }
    if (ch === '[') {
      const close = input.indexOf(']', i + 1);
      if (close > i + 1 && input[close + 1] === '(') {
        const end = input.indexOf(')', close + 2);
        if (end > close + 2) {
          const href = input.slice(close + 2, end).trim();
          if (isSafeHref(href)) {
            flushText();
            tokens.push({
              kind: 'link',
              href,
              children: parseInline(input.slice(i + 1, close)),
            });
            i = end + 1;
            continue;
          }
        }
      }
    }
    text += ch;
    i += 1;
  }
  flushText();
  return tokens;
}

function parseList(
  lines: string[],
  start: number,
  ordered: boolean,
): { block: MarkdownBlock; next: number } {
  const itemRe = ordered ? ORDERED_RE : UNORDERED_RE;
  const first = itemRe.exec(lines[start]);
  const baseIndent = indentWidth(first?.[1] ?? '');
  const rawItems: { raw: string; depth: number; extra: string[] }[] = [];
  let i = start;
  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();
    if (!trimmed) {
      let j = i + 1;
      while (j < lines.length && !lines[j].trim()) j += 1;
      const candidate = lines[j];
      const match = candidate ? itemRe.exec(candidate) : null;
      if (match && indentWidth(match[1]) >= baseIndent) {
        i = j;
        continue;
      }
      break;
    }
    const match = itemRe.exec(line);
    if (match) {
      const indent = indentWidth(match[1]);
      if (indent < baseIndent) break;
      rawItems.push({
        raw: match[2].trim(),
        depth: Math.max(0, Math.floor((indent - baseIndent) / 2)),
        extra: [],
      });
      i += 1;
      continue;
    }
    if (rawItems.length > 0 && (/^\s/.test(line) || !isBlockStart(line))) {
      rawItems[rawItems.length - 1].extra.push(trimmed);
      i += 1;
      continue;
    }
    break;
  }
  const items = rawItems.map((item) => ({
    depth: item.depth,
    tokens: parseInline([item.raw, ...item.extra].join('\n')),
  }));
  return { block: { type: 'list', ordered, items }, next: i };
}

export function parseMarkdown(source: string): MarkdownBlock[] {
  const lines = source.replace(/\r\n?/g, '\n').split('\n');
  const blocks: MarkdownBlock[] = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();
    if (!trimmed) {
      i += 1;
      continue;
    }
    if (trimmed.startsWith('```')) {
      const code: string[] = [];
      i += 1;
      while (i < lines.length && !lines[i].trim().startsWith('```')) {
        code.push(lines[i]);
        i += 1;
      }
      if (i < lines.length) i += 1;
      blocks.push({ type: 'code', text: code.join('\n') });
      continue;
    }
    const heading = HEADING_RE.exec(trimmed);
    if (heading) {
      const content = heading[2].replace(/\s+#+\s*$/, '');
      blocks.push({
        type: 'heading',
        level: heading[1].length,
        tokens: parseInline(content),
      });
      i += 1;
      continue;
    }
    if (RULE_RE.test(trimmed)) {
      blocks.push({ type: 'rule' });
      i += 1;
      continue;
    }
    if (QUOTE_RE.test(line)) {
      const quoted: string[] = [];
      while (i < lines.length) {
        const match = QUOTE_RE.exec(lines[i]);
        if (!match) break;
        quoted.push(match[1]);
        i += 1;
      }
      blocks.push({ type: 'quote', tokens: parseInline(quoted.join('\n')) });
      continue;
    }
    if (UNORDERED_RE.test(line) || ORDERED_RE.test(line)) {
      const ordered = ORDERED_RE.test(line);
      const { block, next } = parseList(lines, i, ordered);
      blocks.push(block);
      i = next;
      continue;
    }
    const paragraph: string[] = [];
    while (i < lines.length) {
      const current = lines[i];
      const currentTrimmed = current.trim();
      if (!currentTrimmed) break;
      if (paragraph.length > 0 && isBlockStart(current)) break;
      paragraph.push(currentTrimmed);
      i += 1;
    }
    blocks.push({ type: 'paragraph', tokens: parseInline(paragraph.join('\n')) });
  }
  return blocks;
}

export function stripLeadingReleaseHeading(notes: string, version: string): string {
  const lines = notes.replace(/\r\n?/g, '\n').split('\n');
  let first = 0;
  while (first < lines.length && !lines[first].trim()) first += 1;
  if (first >= lines.length) return notes;
  const heading = HEADING_RE.exec(lines[first].trim());
  if (!heading) return notes;
  const title = parseInline(heading[2].replace(/\s+#+\s*$/, ''))
    .map((token) => {
      if (token.kind === 'text' || token.kind === 'code') return token.text;
      if (token.kind === 'strong' || token.kind === 'em') {
        return token.children
          .map((child) => (child.kind === 'text' || child.kind === 'code' ? child.text : ''))
          .join('');
      }
      return '';
    })
    .join('')
    .trim()
    .toLowerCase();
  const v = version.trim().toLowerCase();
  const candidates = new Set([`lumo ${v}`, `lumo v${v}`, v, `v${v}`]);
  if (!candidates.has(title)) return notes;
  return lines.slice(first + 1).join('\n').replace(/^\n+/, '');
}
