// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// Closures of a site that makes many of them are allocated inline.

function* numbers(n) { for (let i = 0; i < n; i++) yield i; }

(function Closures() {
  function make(n, add) {
    const list = [];
    for (let i = 0; i < n; i++) {
      list.push(x => x + i + add);
      if (add > 100) add++;
    }
    return list;
  }
  %PrepareFunctionForOptimization(make);
  make(3, 1);
  make(3, 1);
  %OptimizeFunctionOnNextCall(make);
  const list = make(5, 10);
  assertOptimized(make);
  assertEquals([10, 11, 12, 13, 14], list.map(f => f(0)));
  assertEquals(5, new Set(list).size);
  for (const f of list) {
    assertEquals('function', typeof f);
    assertEquals(1, f.length);
    assertEquals('', f.name);
    assertSame(Function.prototype, Object.getPrototypeOf(f));
    assertFalse(f.hasOwnProperty('prototype'));
    f.extra = 1;
    assertEquals(1, f.extra);
  }
  // They can be optimized, together and each for itself.
  const f = list[2];
  %PrepareFunctionForOptimization(f);
  f(1);
  f(1);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(17, f(5));
  assertEquals(18, list[3](5));
  // `add` is one variable for all of them.
  assertEquals(1 + 1 + 104, make(3, 101)[1](1));
})();

(function OtherKinds() {
  function make(n) {
    const list = [];
    for (let i = 0; i < n; i++) {
      function plain() { this.i = i; }
      list.push([plain, function* () { yield i; }, async () => i,
                 {method() { return i; }}.method]);
    }
    return list;
  }
  %PrepareFunctionForOptimization(make);
  make(3);
  make(3);
  %OptimizeFunctionOnNextCall(make);
  const list = make(4);
  let done = 0;
  for (let i = 0; i < 4; i++) {
    const [plain, generator, asynchronous, method] = list[i];
    assertEquals(i, new plain().i);
    assertTrue(new plain() instanceof plain);
    assertFalse(new plain() instanceof list[(i + 1) % 4][0]);
    assertEquals([i], [...generator()]);
    assertEquals(i, method());
    asynchronous().then(x => { assertEquals(i, x); done++; });
  }
  %PerformMicrotaskCheckpoint();
  assertEquals(4, done);
})();

(function NeverEscapes() {
  function f(a, k) {
    return a.map(x => x * k).filter(x => x > k).reduce((x, y) => x + y, 0);
  }
  %PrepareFunctionForOptimization(f);
  f([1, 2, 3], 2);
  f([1, 2, 3], 2);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(10, f([1, 2, 3], 2));
  assertEquals(12.5, f([1, 2, 3], 2.5));
})();
