// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// What a branch says about two numbers holds in all blocks that it dominates,
// and makes later comparisons and bounds checks superfluous. It doesn't hold
// any longer for other values of the same variable.

function test(f, args, expected, others) {
  %PrepareFunctionForOptimization(f);
  f(...args());
  f(...args());
  %OptimizeFunctionOnNextCall(f);
  assertEquals(expected, f(...args()));
  assertOptimized(f);
  for (const [other, result] of others) assertEquals(result, f(...other()));
}

(function ElementsInCountedLoops() {
  test(function(a) {
    let sum = 0;
    for (let i = 0; i < a.length; i++) sum += a[i];
    return sum;
  }, () => [[1, 2, 3]], 6, [[() => [[]], 0], [() => [[1.5, 2]], 3.5]]);

  // The same with the sides of the comparison exchanged, and backwards.
  test(function(a) {
    let sum = 0;
    for (let i = 0; a.length > i; i++) sum = sum * 10 + a[i];
    return sum;
  }, () => [[1, 2, 3]], 123, [[() => [[]], 0]]);
  test(function(a) {
    let sum = 0;
    for (let i = a.length - 1; i >= 0; i--) sum = sum * 10 + a[i];
    return sum;
  }, () => [[1, 2, 3]], 321, [[() => [[]], 0]]);
})();

(function NegatedCondition() {
  test(function(a, i) {
    if (i < 0) return -1;
    if (i >= a.length) return -2;
    return a[i];
  }, () => [[1, 2, 3], 2], 3,
  [[() => [[1, 2, 3], 3], -2], [() => [[1, 2, 3], -1], -1],
   [() => [[], 0], -2]]);
})();

(function IndexChangesInTheLoop() {
  test(function(a, step) {
    const seen = [];
    for (let i = 0; i < a.length; i++) {
      i += step;
      seen.push(a[i]);
    }
    return seen;
  }, () => [[1, 2, 3, 4], 0], [1, 2, 3, 4],
  [[() => [[1, 2, 3, 4], 1], [2, 4]],
   [() => [[1, 2, 3], 1], [2, undefined]],
   [() => [[1, 2, 3], 7], [undefined]]]);
})();

(function LengthChangesInTheLoop() {
  test(function(a, at) {
    const seen = [];
    for (let i = 0; i < a.length; i++) {
      if (i == at) a.length = 1;
      seen.push(a[i]);
    }
    return seen;
  }, () => [[1, 2, 3], 9], [1, 2, 3],
  [[() => [[1, 2, 3], 1], [1, undefined]],
   [() => [[1, 2, 3], 0], [1]]]);
})();

(function OneTooMany() {
  test(function(a) {
    let seen = '';
    for (let i = 0; i <= a.length; i++) seen += a[i] + ' ';
    return seen;
  }, () => [[1, 2]], '1 2 undefined ', [[() => [[]], 'undefined ']]);
})();

(function RepeatedComparisons() {
  test(function(i, n) {
    let result = 0;
    if (i < n) {
      result += 1;
      if (i < n) result += 2; else result += 100;
      if (n > i) result += 4; else result += 100;
      if (i >= n) result += 100; else result += 8;
      if (n <= i) result += 100; else result += 16;
      if (i == n) result += 100; else result += 32;
      if (n < i) result += 100; else result += 64;
    } else {
      result += 1000;
      if (i < n) result += 100; else result += 2000;
      if (i > n) result += 4000; else result += 8000;
    }
    return result;
  }, () => [3, 4], 127,
  [[() => [4, 4], 11000], [() => [5, 4], 7000], [() => [-1, 0], 127],
   [() => [2 ** 31 - 1, -(2 ** 31)], 7000], [() => [0.5, 0.75], 127],
   [() => [NaN, 1], 11000]]);
})();

(function UnsignedAndSigned() {
  // -1 >>> 0 is large, so what holds for one of them doesn't hold for the
  // other.
  test(function(bytes, i) {
    if (i < bytes.length) {
      const j = i >>> 0;
      if (j < bytes.length) return bytes[j];
      return 'wraps';
    }
    return 'behind';
  }, () => [new Uint8Array([7, 8, 9]), 1], 8,
  [[() => [new Uint8Array([7, 8, 9]), -1], 'wraps'],
   [() => [new Uint8Array([7, 8, 9]), 3], 'behind'],
   [() => [new Uint8Array(0), 0], 'behind']]);
  test(function(a, b) {
    const x = a >>> 0;
    const y = b >>> 0;
    if (x < y) return x < y ? 1 : 2;
    return x < y ? 3 : 4;
  }, () => [1, 2], 1, [[() => [2, -1], 1], [() => [-1, 2], 4], [() => [5, 5], 4]]);
})();

(function MergeWithoutDominator() {
  // Handlers of exceptions are entered from outside of the graph. So nothing
  // dominates the merges below, and what their last predecessor knows about
  // {i} doesn't hold behind them.
  function mayThrow(c) {
    if (c == 2) throw 1;
  }
  %NeverOptimizeFunction(mayThrow);

  function handlerFirst(s, i, c) {
    i = i & 0xffff;
    const n = s.length;
    if (n <= 0) return 'empty';
    merge: {
      try {
        mayThrow(c);
      } catch (e) {
        break merge;
      }
      if (c == 1) break merge;
      if (!(i < n)) return 'behind';
    }
    return s.charCodeAt(i);
  }

  function handlerSecond(s, i, c) {
    i = i & 0xffff;
    const n = s.length;
    if (n <= 0) return 'empty';
    merge: {
      if (c == 1) break merge;
      try {
        mayThrow(c);
      } catch (e) {
        break merge;
      }
      if (!(i < n)) return 'behind';
    }
    return s.charCodeAt(i);
  }

  for (const f of [handlerFirst, handlerSecond]) {
    %PrepareFunctionForOptimization(f);
    for (const c of [0, 1, 2]) assertEquals(98, f('abcdefgh', 1, c));
    %OptimizeFunctionOnNextCall(f);
    for (const c of [0, 1, 2]) assertEquals(98, f('abcdefgh', 1, c));
    assertOptimized(f);
    assertEquals('behind', f('abcdefgh', 5000, 0));
    assertEquals(NaN, f('abcdefgh', 5000, 1));
    assertEquals(NaN, f('abcdefgh', 5000, 2));
  }
})();
