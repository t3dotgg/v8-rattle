// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan
// Flags: --max-turbolev-eager-inlined-bytecode-size=0

// After inlining, what a loop can change is computed again. What it really
// changes must still be loaded and checked in each iteration.

(function NoEffects() {
  function g(x) { return (x ^ 5) | 0; }
  function f(o, n) {
    let sum = 0;
    for (let i = 0; i < n; i++) sum = (sum + g(o.x) + o.y) | 0;
    return sum;
  }
  %PrepareFunctionForOptimization(g);
  %PrepareFunctionForOptimization(f);
  f({x: 1, y: 2}, 10);
  f({x: 1, y: 2}, 10);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(60, f({x: 1, y: 2}, 10));
  assertOptimized(f);
})();

(function InlinedCallStoresField() {
  function bump(o) { o.x = o.x + 1; }
  function f(o, p, n) {
    let sum = 0;
    for (let i = 0; i < n; i++) {
      sum += o.x;
      bump(p);  // The same object as `o`, or not.
    }
    return sum;
  }
  %PrepareFunctionForOptimization(bump);
  %PrepareFunctionForOptimization(f);
  f({x: 1}, {x: 1}, 4);
  f({x: 1}, {x: 1}, 4);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(4, f({x: 1}, {x: 1}, 4));
  const o = {x: 1};
  assertEquals(1 + 2 + 3 + 4, f(o, o, 4));
  assertEquals(5, o.x);
})();

(function InlinedCallChangesMap() {
  function grow(o, i) { if (i == 2) o.z = i; }
  function f(o, p, n) {
    let sum = 0;
    for (let i = 0; i < n; i++) {
      sum += o.x + (o.z === undefined ? 0 : 100);
      grow(p, i);
    }
    return sum;
  }
  %PrepareFunctionForOptimization(grow);
  %PrepareFunctionForOptimization(f);
  f({x: 1}, {x: 1}, 5);
  f({x: 1}, {x: 1}, 5);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(5, f({x: 1}, {x: 1}, 5));
  const o = {x: 1};
  assertEquals(205, f(o, o, 5));
})();

(function InlinedCallChangesArray() {
  function shrink(a, i) { if (i == 1) a.length = 2; }
  function f(a, b) {
    let sum = 0;
    for (let i = 0; i < a.length; i++) {
      sum += a[i];
      shrink(b, i);
    }
    return sum;
  }
  %PrepareFunctionForOptimization(shrink);
  %PrepareFunctionForOptimization(f);
  f([1, 2, 3, 4], [1, 2, 3, 4]);
  f([1, 2, 3, 4], [1, 2, 3, 4]);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(10, f([1, 2, 3, 4], [1, 2, 3, 4]));
  const a = [1, 2, 3, 4];
  assertEquals(3, f(a, a));
})();

(function UnknownCall() {
  function f(o, call, n) {
    let sum = 0;
    for (let i = 0; i < n; i++) {
      sum += o.x;
      call(o);
    }
    return sum;
  }
  const calls = [o => {}, o => { o.y = 1; }, o => { o.x++; }, o => {}, o => {}];
  %PrepareFunctionForOptimization(f);
  for (const call of calls) f({x: 1}, call, 3);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(3, f({x: 1}, calls[0], 3));
  assertEquals(1 + 2 + 3, f({x: 1}, calls[2], 3));
  assertEquals(1 + 1 + 1, f({x: 1}, o => { delete o.x; o.x = 1; }, 3));
})();
