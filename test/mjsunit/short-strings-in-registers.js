// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// Short parts of strings, and parseInt of short strings, for all lengths and
// all characters of one byte.

function substring(string, start, end) { return string.substring(start, end); }
function parse(string) { return parseInt(string); }
function parse10(string) { return parseInt(string, 10); }
function parseOther(string, radix) { return parseInt(string, radix); }

function reference(string, start, end) {
  const codes = [];
  for (let i = start; i < end; i++) codes.push(string.charCodeAt(i));
  return String.fromCharCode(...codes);
}

function testSubstring() {
  const codes = [];
  for (let i = 0; i < 256; i++) codes.push(i);
  const all = String.fromCharCode(...codes);
  const strings = [
    all, 'x' + all.slice(1) + 'y', 'abcdefghijklmnopqrstuvwxyz',
    '\0'.repeat(40), '\xff'.repeat(40), 'a\u1234'.repeat(20)
  ];
  const keys = {__proto__: null};
  for (const string of strings) {
    for (let length = 0; length < 18; length++) {
      for (let start = 0; start + length <= string.length; start++) {
        const got = substring(string, start, start + length);
        const expected = reference(string, start, start + length);
        assertEquals(length, got.length);
        // Comparisons look at whole words, hashes at each character.
        assertTrue(got === expected);
        if (start % 7 == 0) {
          keys[got] = start;
          assertEquals(start, keys[expected]);
          assertFalse(got === expected + '\0');
          assertTrue(got + 'a' === expected + 'a');
        }
      }
    }
  }
}

// What the specification says, for decimal numbers.
function integer(string) {
  const spaces = ' \t\n\v\f\r\xa0';
  let i = 0;
  while (i < string.length && spaces.includes(string[i])) i++;
  let sign = 1;
  if (string[i] == '-' || string[i] == '+') {
    if (string[i++] == '-') sign = -1;
  }
  let value = 0, digits = 0;
  for (; i < string.length; i++, digits++) {
    const digit = '0123456789'.indexOf(string[i]);
    if (digit < 0) break;
    value = value * 10 + digit;
  }
  return digits ? sign * value : NaN;
}

function check(string) {
  const expected = integer(string);
  // The second one isn't internalized and has no hash.
  const fresh = ('x' + string + 'y'.repeat(20)).substring(1, 1 + string.length);
  for (const s of [string, fresh]) {
    assertSame(expected, parse10(s));
    if (/0x/i.test(s)) continue;
    assertSame(expected, parse(s));
    assertSame(expected, parseOther(s, 0));
  }
}

function testParse() {
  check('');
  let digits = '';
  for (let length = 1; length < 12; length++) {
    digits += '9073518264'[length % 10];
    check(digits);
    check('9'.repeat(length));
    check('0'.repeat(length));
    check('0'.repeat(length - 1) + '7');
    for (let i = 0; i < length; i++) {
      for (let c = 0; c < 256; c++) {
        // In long strings only the characters around the digits, and some.
        if (length > 3 && c % 16 != 0 && (c < 0x2a || c > 0x3c)) continue;
        check(digits.slice(0, i) + String.fromCharCode(c) +
              digits.slice(i + 1));
      }
      check(digits.slice(0, i) + '\u0661' + digits.slice(i + 1));
    }
  }
  assertEquals(16, parse('0x10'));
  assertEquals(0, parse10('0x10'));
  assertEquals(NaN, parse('Infinity'));
  assertEquals(0x12ab, parseOther('12ab', 16));
  assertEquals(0x1234, parseOther('1234', 16));
  assertEquals(5, parseOther('101', 2));
  assertEquals(NaN, parseOther('9', 8));
  assertEquals(NaN, parseOther('12', 1));
  assertEquals(10, parseOther('a', 11));
  assertEquals(12, parseOther('12', undefined));
  assertEquals(12, parseOther('12', '10'));
  assertEquals(12, parseOther('12', null));
  assertEquals(12, parse({toString() { return '12'; }}));
  assertEquals(-0, parse('-0'));
}

function test() {
  testSubstring();
  testParse();
}

// Only the small functions are of interest in optimized code.
for (const f of [testSubstring, testParse, check, integer, reference]) {
  %NeverOptimizeFunction(f);
}
test();
for (const f of [substring, parse, parse10, parseOther]) {
  %PrepareFunctionForOptimization(f);
}
test();
for (const f of [substring, parse, parse10, parseOther]) {
  %OptimizeFunctionOnNextCall(f);
}
test();
gc();
testSubstring();
