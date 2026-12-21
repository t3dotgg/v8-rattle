// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// ++, -- and unary minus of BigInts around the borders of digits.

function increment(x) { return ++x; }
function decrement(x) { return --x; }
function negate(x) { return -x; }
function postfix(x) { const old = x++; return [old, x]; }
function count(from, to) { let n = 0; for (let i = from; i < to; i++) n++; return n; }

const values = [];
for (const base of [0n, 1n << 31n, 1n << 32n, 1n << 62n, 1n << 63n, 1n << 64n, 1n << 65n, 1n << 127n, 1n << 128n, 1n << 200n]) {
  for (let d = -3n; d <= 3n; d++) values.push(base + d, -base + d);
}

function all() {
  for (const v of values) {
    const text = String(v);
    assertSame(v + 1n, increment(v));
    assertSame(v - 1n, decrement(v));
    assertSame(v * -1n, negate(v));
    assertEquals([v, v + 1n], postfix(v));
    assertSame(String(v + 1n), String(increment(v)));
    assertSame((v - 1n).toString(16), decrement(v).toString(16));
    assertSame(0n - v, negate(v));
    // The operand isn't changed.
    assertSame(text, String(v));
    // Sign, length and digits as other operations make them.
    assertTrue(increment(v) > v && decrement(v) < v);
    assertSame(v, decrement(increment(v)));
    assertSame(v, negate(negate(v)));
    assertSame(BigInt.asIntN(64, v + 1n), BigInt.asIntN(64, increment(v)));
    assertSame(v == -1n, !increment(v));
    assertSame(v == 1n, !decrement(v));
  }
  assertSame(20, count(-10n, 10n));
  assertSame(5, count((1n << 64n) - 3n, (1n << 64n) + 2n));
  assertSame(5, count(-(1n << 64n) - 3n, -(1n << 64n) + 2n));
  // Other types come between.
  assertSame(2, increment(1));
  assertSame(-1, negate(1));
  assertSame(0.5, decrement(1.5));
  assertSame(NaN, increment('x'));
  assertSame(6n, increment(Object(5n)));
  assertSame(-5n, negate({valueOf() { return 5n; }}));
  assertThrows(() => increment(Symbol()), TypeError);
}
all();
for (const f of [increment, decrement, negate, postfix, count]) %PrepareFunctionForOptimization(f);
all();
for (const f of [increment, decrement, negate, postfix, count]) %OptimizeFunctionOnNextCall(f);
all();
