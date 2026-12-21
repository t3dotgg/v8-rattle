// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Strings that aren't numbers, by their first character.

function plus(s) { return +s; }
function or(s) { return s | 0; }
function isNot(s) { return isNaN(s); }
function minus(s) { return s - 1; }
function equal(s, n) { return s == n; }

const spaces = ' \t\n\v\f\r\u00a0\u1680\u2000\u200a\u2028\u2029\u202f\u205f\u3000\ufeff';
const digits = {};
for (let i = 0; i < 10; i++) digits[i] = i;

function expected(c) {
  // The value of the string with only this character.
  if (spaces.includes(c)) return 0;
  return c in digits ? digits[c] : NaN;
}

function check(s, value) {
  assertSame(value, plus(s));
  assertSame(value, Number(s));
  assertSame(value | 0, or(s));
  assertSame(value !== value, isNot(s));
  assertSame(value - 1, minus(s));
  assertSame(value === 1, equal(s, 1));
}

function all() {
  for (let i = 0; i < 0x180; i++) {
    const c = String.fromCharCode(i);
    check(c, expected(c));
    // Never seen before, and in other kinds of strings.
    const v = c in digits ? digits[c] * 10 + 1 : spaces.includes(c) ? 1 : c == '+' ? 1 : c == '-' ? -1 : c == '.' ? 0.1 : NaN;
    check(c + '1', v);
    check((c + '1' + '\u3000').slice(0, 2), v);
    check('  ' + c + '1', v);
    check((c + '1' + ' '.repeat(20)), v);
    check((' '.repeat(20) + c + '1').slice(20), v);
  }
  check('', 0);
  check('Infinity', Infinity);
  check('-Infinity', -Infinity);
  check('+Infinity', Infinity);
  check('infinity', NaN);
  check('INFINITY', NaN);
  check('Infinit', NaN);
  check('Infinity ', Infinity);
  check('Infinityx', NaN);
  check('NaN', NaN);
  check('undefined', NaN);
  check('null', NaN);
  check('true', NaN);
  check('e5', NaN);
  check('x10', NaN);
  check('0x10', 16);
  check('0b11', 3);
  check('0o17', 15);
  check('1e3', 1000);
  check('length', NaN);
  check('filter', NaN);
  check('_', NaN);
  check('~1', NaN);
  check('\x7f1', NaN);
  check(':', NaN);
}
for (const f of [plus, or, isNot, minus, equal]) %PrepareFunctionForOptimization(f);
all();
for (const f of [plus, or, isNot, minus, equal]) %OptimizeFunctionOnNextCall(f);
all();

(function TestKeys() {
  // The same strings as keys and as operands of relations.
  for (const s of ['a', 'Infinity', 'z9', '10', 'I']) {
    assertSame(false, s < NaN);
    assertSame(s === '10' || s === 'Infinity', s > 5);
    assertEquals(Number(s), Math.max(s));
    assertEquals(Number(s), new Float64Array([s])[0]);
  }
})();
