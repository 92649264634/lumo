import assert from 'node:assert/strict';
import test from 'node:test';
import {
  accentTextColor,
  contrastRatio,
  parseColor,
  relativeLuminance,
} from '../src/lib/color.ts';

const DARK_TEXT = '#08201d';

test('parseColor supports hex and rgb/rgba forms', () => {
  assert.deepEqual(parseColor('#fff'), { r: 255, g: 255, b: 255, a: 1 });
  assert.deepEqual(parseColor('#2ec4b6'), { r: 46, g: 196, b: 182, a: 1 });
  assert.deepEqual(parseColor('#2ec4b680')?.a, 128 / 255);
  assert.deepEqual(parseColor('rgb(46, 196, 182)'), { r: 46, g: 196, b: 182, a: 1 });
  assert.deepEqual(parseColor('rgba(24, 24, 28, 0.55)'), { r: 24, g: 24, b: 28, a: 0.55 });
  assert.equal(parseColor('not-a-color'), null);
  assert.equal(parseColor('rgba(300, 0, 0, 1)'), null);
  assert.equal(parseColor('rgba(0, 0, 0, 2)'), null);
});

test('relative luminance and contrast ratio match WCAG values', () => {
  const white = parseColor('#ffffff')!;
  const black = parseColor('#000000')!;
  assert.equal(relativeLuminance(white), 1);
  assert.equal(relativeLuminance(black), 0);
  assert.equal(contrastRatio(white, black), 21);
});

test('built-in accent swatches pick readable text color (AA >= 4.5)', () => {
  const swatches = ['#2ec4b6', '#4c8dff', '#a78bfa', '#e8a64d', '#ff5f56', '#9ca3af'];
  for (const accent of swatches) {
    const text = accentTextColor(accent);
    assert.equal(text, DARK_TEXT, `expected dark text for ${accent}`);
    const ratio = contrastRatio(parseColor(accent)!, parseColor(text)!);
    assert.ok(ratio >= 4.5, `contrast for ${accent} is ${ratio.toFixed(2)}`);
  }
});

test('dark accent colors fall back to white text', () => {
  assert.equal(accentTextColor('#000000'), '#ffffff');
  assert.equal(accentTextColor('#12315a'), '#ffffff');
});

test('rgba accents are parsed instead of defaulting to white', () => {
  assert.equal(accentTextColor('rgba(46, 196, 182, 0.8)'), DARK_TEXT);
  assert.equal(accentTextColor('rgb(20, 158, 145)'), DARK_TEXT);
});

test('invalid accent falls back to white text', () => {
  assert.equal(accentTextColor('bogus'), '#ffffff');
});
