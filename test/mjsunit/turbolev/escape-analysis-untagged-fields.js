// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan --turbolev-escape-analysis

// Fields of objects that aren't allocated become Phis with a representation of
// their own. A deopt has to put the right number back into the object.

function optimize(f, ...args) {
  %PrepareFunctionForOptimization(f);
  f(...args);
  f(...args);
  %OptimizeFunctionOnNextCall(f);
}

class Counter {
  constructor(start) { this.value = start; this.steps = 0; }
  add(x) { this.value += x; this.steps++; }
}

(function Numbers() {
  function f(a, start) {
    const c = new Counter(start);
    for (let i = 0; i < a.length; i++) c.add(a[i]);
    return c.value * 10 + c.steps;
  }
  optimize(f, [1, 2, 3], 0);
  assertEquals(63, f([1, 2, 3], 0));
  assertOptimized(f);
  // Leaves the range of Smis, then of int32, then it's a double.
  assertEquals((2 ** 30) * 10 + 1, f([1], 2 ** 30 - 1));
  assertEquals((2 ** 31) * 10 + 1, f([1], 2 ** 31 - 1));
  assertEquals(37, f([1.5, 1.5], 0.5));
  assertEquals(NaN, f(['a', 'b'], '0'));
})();

(function ObjectInDeopt() {
  // The object is only needed when the loop meets something unexpected.
  function f(a) {
    const state = {sum: 0, last: -1};
    for (let i = 0; i < a.length; i++) {
      const x = a[i];
      state.sum = (state.sum + x.v) | 0;
      state.last = i;
      if (x.stop) return state;
    }
    return state.sum;
  }
  const v = v => ({v, stop: false});
  optimize(f, [v(1), v(2), v(3)]);
  assertEquals(6, f([v(1), v(2), v(3)]));
  assertEquals({sum: 3, last: 1}, f([v(1), {v: 2, stop: true}, v(3)]));
  assertEquals({sum: 2 ** 31 - 1, last: 0}, f([{v: 2 ** 31 - 1, stop: true}]));
  assertEquals({sum: -(2 ** 31), last: 1},
               f([v(2 ** 31 - 1), {v: 1, stop: true}]));
  assertEquals({sum: 1, last: 2}, f([v(0.5), v(0.5), {v: 1.9, stop: 1}]));
})();

(function UndefinedAtFirst() {
  function f(a) {
    const state = {best: undefined};
    for (let i = 0; i < a.length; i++) {
      if (state.best === undefined || a[i] > state.best) state.best = a[i];
    }
    return state.best;
  }
  optimize(f, [1, 7, 3]);
  assertEquals(7, f([1, 7, 3]));
  assertEquals(undefined, f([]));
  assertEquals(7.5, f([1, 7.5, 3]));
  assertEquals('c', f(['a', 'c', 'b']));
})();

(function MinusZero() {
  function f(a) {
    const state = {product: 1};
    for (let i = 0; i < a.length; i++) state.product = state.product * a[i];
    return Object.is(state.product, -0);
  }
  optimize(f, [1, 2]);
  assertFalse(f([1, 0]));
  assertTrue(f([-1, 0]));
})();
