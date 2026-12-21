// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// If all inputs of a Phi have known maps, the Phi has known maps, too, as long
// as nothing can have changed them.

class Point {
  constructor(x, y) { this.x = x; this.y = y; }
}
class Pair {
  constructor(y, x) { this.y = y; this.x = x; }
}

(function OneMap() {
  function f(c, a, b) {
    const sum = a.x + b.x;
    const p = c ? a : b;
    return sum * 100 + p.y;
  }
  %PrepareFunctionForOptimization(f);
  f(true, new Point(1, 2), new Point(3, 4));
  f(false, new Point(1, 2), new Point(3, 4));
  %OptimizeFunctionOnNextCall(f);
  assertEquals(402, f(true, new Point(1, 2), new Point(3, 4)));
  assertEquals(404, f(false, new Point(1, 2), new Point(3, 4)));
  assertOptimized(f);
  // Another map comes in on one side.
  assertEquals(404, f(false, new Point(1, 2), new Pair(4, 3)));
  assertEquals(402, f(true, new Pair(2, 1), new Pair(4, 3)));
})();

(function TwoMaps() {
  function f(c, a, b) {
    const sum = a.x + b.x;
    const p = c ? a : b;
    return sum * 100 + p.y;
  }
  %PrepareFunctionForOptimization(f);
  f(true, new Point(1, 2), new Pair(4, 3));
  f(false, new Point(1, 2), new Pair(4, 3));
  %OptimizeFunctionOnNextCall(f);
  assertEquals(402, f(true, new Point(1, 2), new Pair(4, 3)));
  assertEquals(404, f(false, new Point(1, 2), new Pair(4, 3)));
  assertEquals(404, f(false, new Pair(2, 1), new Point(3, 4)));
  assertEquals(404, f(false, {x: 1, z: 7, y: 2}, {z: 7, x: 3, y: 4}));
})();

(function MapChangesBehindTheMerge() {
  function f(c, a, b, change) {
    const sum = a.x + b.x;
    const p = c ? a : b;
    change(a);  // Can be the object that `p` is.
    return sum * 100 + p.y;
  }
  function nothing(o) {}
  function slow(o) { delete o.x; o.x = 1; o.y = 9; }
  %NeverOptimizeFunction(nothing);
  %NeverOptimizeFunction(slow);
  %PrepareFunctionForOptimization(f);
  f(true, new Point(1, 2), new Point(3, 4), nothing);
  f(false, new Point(1, 2), new Point(3, 4), nothing);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(402, f(true, new Point(1, 2), new Point(3, 4), nothing));
  assertEquals(409, f(true, new Point(1, 2), new Point(3, 4), slow));
  assertEquals(404, f(false, new Point(1, 2), new Point(3, 4), slow));
})();

(function TransitionBehindTheMerge() {
  function f(c, a, b) {
    const sum = a.x + b.x;
    const p = c ? a : b;
    a.z = 5;  // A new map for `a`, which can be `p`.
    return [sum + p.y, p.z];
  }
  %PrepareFunctionForOptimization(f);
  f(true, new Point(1, 2), new Point(3, 4));
  f(false, new Point(1, 2), new Point(3, 4));
  %OptimizeFunctionOnNextCall(f);
  assertEquals([6, 5], f(true, new Point(1, 2), new Point(3, 4)));
  assertEquals([8, undefined], f(false, new Point(1, 2), new Point(3, 4)));
})();

(function InLoop() {
  function f(list, start) {
    let best = start;
    let sum = start.y;
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      if (p.x > best.x) best = p;
      sum += best.y;
    }
    return sum;
  }
  const points = [new Point(1, 1), new Point(5, 10), new Point(2, 100)];
  %PrepareFunctionForOptimization(f);
  f(points, new Point(0, 0));
  f(points, new Point(0, 0));
  %OptimizeFunctionOnNextCall(f);
  assertEquals(21, f(points, new Point(0, 0)));
  assertEquals(1040, f([...points, new Pair(1000, 6)], new Point(3, 10)));
})();
