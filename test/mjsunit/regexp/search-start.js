// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// The search for the first position where a match can start: with vectors for
// one or two rare characters (BoyerMooreLookahead::EmitPairScan), and from the
// end if each match has to end there (LoopChoiceNode::MaybeEmitSkipToTail).
// None of this can be observed, so these cases only check where matches are.
function check(expected, re, subject) {
  for (let i = 0; i < 2; i++) {
    const m = re.exec(subject);
    assertEquals(expected, m === null ? null : [m.index, ...m], `${re}`);
  }
}

// The compiler takes the first subject as a sample to find rare characters.
const sample = 'lorem ipsum dolor sit amet, '.repeat(9);
function compile(re) {
  assertFalse(re.test(sample));
  assertFalse(re.test(sample + '\u4e2d'));
  return re;
}
const pair = compile(/(^|[^\\])Qz/);
const ignoreCase = compile(/qzq/i);
const range = compile(/Q[xyz]/);
const wordInFront = compile(/\wQz/);
const five = compile(/[^\\]Q..q/i);
const single = compile(/[Q]/);
const singleInside = compile(/[^\\][Q]./);

// All distances from the start and from the end.
for (const fill of ['a', '\u4e2d']) {
  for (let front = 0; front < 70; front += front < 40 ? 1 : 7) {
    for (let behind = 0; behind < 40; behind += behind < 4 ? 1 : 5) {
      const subject = fill.repeat(front) + '.QzQ' + fill.repeat(behind);
      check([front, '.Qz', '.'], pair, subject);
      check([front + 1, 'QzQ'], ignoreCase, subject);
      check([front + 1, 'Qz'], range, subject);
      check(null, wordInFront, subject);
      check(null, five, subject.slice(0, front + 4));
      check([front + 1, 'Q'], single, subject);
      check([front, '.Qz'], singleInside, subject);
      check(null, single, subject.replaceAll('Q', 'q'));
    }
  }
}

// What is behind the end of a slice doesn't count.
const parent = 'a'.repeat(64) + '-Qz' + 'a'.repeat(64);
for (let start = 0; start < 40; start++) {
  check([64 - start, '-Qz', '-'], pair, parent.slice(start, 67));
  check(null, pair, parent.slice(start, 66));
  check(null, pair, parent.slice(start, 65));
  check([65 - start, 'Q'], single, parent.slice(start, 66));
  check(null, single, parent.slice(start, 65));
  check([64 - start, '-Qz'], singleInside, parent.slice(start, 67));
  check(null, singleInside, parent.slice(start, 66));
}

// Large strings have their own pages. With all lengths modulo the size of a
// page, some of them end where nothing can be read behind them.
for (const width of [1, 2]) {
  const size = 16 * 9000;
  const large = '0123456789abcdef'.repeat(9000) + (width == 2 ? '\u4e2d' : '');
  const re = /[^\\]Qz/g;
  for (let i = 0; i < 4096 / width; i += 32 / width - 1) {
    const length = 135000 + i;
    const subject = large.slice(size - length, size) + '=Qz=';
    re.lastIndex = length - 100;
    assertEquals(length, re.exec(subject).index);
    assertEquals(null, re.exec(subject));
    re.lastIndex = length - 100;
    assertEquals(null, re.exec(subject.replace('Q', 'q')));
  }
}

// Alternatives that begin with ^ can't match behind the start.
check([0, ''], /aa|^/, 'a');
assertEquals(['', 'aa'], 'baa'.match(/aa|^/g));
assertEquals([''], 'ba'.match(/aa|^/g));
assertEquals(['ab', 'xyz'], 'abab xyz'.match(/^ab|xyz/g));
assertEquals([''], ''.match(/^|abc/g));

// Matches that have to end at the end.
for (const s of ['', ' ', 'a', ' a ', 'a \n\t b  ', 'a\u00a0\ufeff',
                 '\u4e2d \u2003 ']) {
  assertEquals(s.trimEnd(), s.replace(/\s+$/, ''));
  assertEquals(s.trimEnd(), s.replace(/\s*$/, ''));
  assertEquals(s.trim(), s.replace(/^\s+|\s+$/g, ''));
  assertEquals(s.trim(), s.replace(/^\s*|\s*$/g, ''));
  assertEquals(s.trimEnd().length, s.search(/\s*$/));
  assertEquals(s.trimEnd().length, s.search(/(?:\s|$)*$/));
}
check([4, '  ', ' '], /(\s)+$/, 'a  b  ');
check([4, ';;', ';'], /(;)\1$/, 'a;;b;;');
check([2, 'a;;b;;'], /a.*;+$/, 'b;a;;b;;');
check([1, ' '], /\s+$/m, 'a \nb ');
check([0, 'x'], /\d+$|^x/, 'x-12');
check([2, '12'], /\d+$|^x/, '-x12');
check([4, '\n'], /(?:[^\S\n]*\n)+$/, 'a \nb\n');
check([2, '  '], /(?=\s)\s+$/, 'ab  ');
check([2, '  '], /(?<=b)\s+$/, 'ab  ');
check([3, ' '], /(?<!b)\s+$/, 'ab  ');
check([2, 'Aa'], /a+$/i, 'abAa');
check([1, '\udc00'], /\udc00+$/, '\ud800\udc00');
check(null, /\udc00+$/u, '\ud800\udc00');
check([2, '\ud800\udc00'], /[\u{10000}]+$/u, '\ud801\udc00\ud800\udc00');

// Long patterns don't take a quadratic amount of memory.
assertFalse(new RegExp('[0][1]'.repeat(10000) + '$').test('01'));
