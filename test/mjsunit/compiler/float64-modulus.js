// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --maglev --turbofan

function expected(x, y) { return x % y; }
%NeverOptimizeFunction(expected);

function optimized(source, optimize) {
  const f = (0, eval)('(' + source + ')');
  %PrepareFunctionForOptimization(f);
  f(1.5, 0.7, 2.5);
  f(-3.5, 2.25, 0.5);
  optimize(f);
  f(1.5, 0.7, 2.5);
  return f;
}

const tiers = [
  f => %OptimizeMaglevOnNextCall(f),
  f => %OptimizeFunctionOnNextCall(f),
];

const values = [
  0, 0.1, 0.5, 0.7, 1, 1.5, 2, 3, 7, 10, 1 / 3, Math.PI, 16807, 1e15, 1e21,
  1e100, 1e-300, 2 ** -1074, 2 ** -1022, 3 * 2 ** -1074, 2 ** 31 - 1, 2 ** 31,
  2 ** 32, 2 ** 52, 2 ** 53 - 1, 2 ** 53, 2 ** 53 + 2, 2 ** 63, 2 ** 64,
  Number.MAX_VALUE, Infinity, NaN
];
values.push(...values.map(x => -x));

// All combinations of these.
for (const tier of tiers) {
  const f = optimized('function(x, y) { return x % y; }', tier);
  for (const x of values) {
    for (const y of values) assertEquals(expected(x, y), f(x, y));
  }
}

// Quotients that are integers or next to one, so that the division rounds.
for (const tier of tiers) {
  const f = optimized('function(x, y) { return x % y; }', tier);
  const bits = new BigInt64Array(1);
  const double = new Float64Array(bits.buffer);
  let y = 0.1;
  for (let i = 0; i < 2000; i++) {
    y = (y * 1.37) % 1e10 + 2 ** -20;
    for (const q of [1, 3, 10, 12345, 2 ** 26 + 1, 2 ** 52 + 1, 2 ** 54 + 4]) {
      double[0] = y * q;
      for (let n = -1n; n <= 1n; n++) {
        bits[0] += n;
        assertEquals(expected(double[0], y), f(double[0], y));
        assertEquals(expected(-double[0], y), f(-double[0], y));
        assertEquals(expected(double[0], -y), f(double[0], -y));
      }
    }
  }
}

// The inputs are still needed afterwards, or are the same.
for (const tier of tiers) {
  const f = optimized(
      `function(x, y, z) {
         const a = x * 0.5, b = y * 0.5, c = z * 0.5;
         return [a % b, b % a, a % c, (a % b) % c, a % (b % c), a % a, a, b, c];
       }`,
      tier);
  for (const x of values) {
    for (const y of values) {
      for (const z of [-0.3, 7, 2 ** 60]) {
        const a = x * 0.5, b = y * 0.5, c = z * 0.5;
        const all = [
          expected(a, b), expected(b, a), expected(a, c),
          expected(expected(a, b), c), expected(a, expected(b, c)),
          expected(a, a), a, b, c
        ];
        assertEquals(all, f(x, y, z));
      }
    }
  }
}
