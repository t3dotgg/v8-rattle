// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// Functions that only read elements and the length of their arguments don't
// need an object for them.

function optimize(f, ...args) {
  %PrepareFunctionForOptimization(f);
  f(...args);
  f(...args);
  %OptimizeFunctionOnNextCall(f);
}

(function Arguments() {
  function sum() {
    let result = 0;
    for (let i = 0; i < arguments.length; i++) result += arguments[i];
    return result;
  }
  optimize(sum, 1, 2, 3);
  assertEquals(6, sum(1, 2, 3));
  assertEquals(0, sum());
  assertEquals(45, sum(0, 1, 2, 3, 4, 5, 6, 7, 8, 9));
  assertOptimized(sum);
  assertEquals('0ab', sum('a', 'b'));
})();

(function Strict() {
  'use strict';
  function pick(i, a, b) {
    a = 'changed';
    return arguments[i];
  }
  optimize(pick, 1, 2, 3);
  assertEquals(2, pick(1, 2, 3));
  assertEquals(3, pick(2, 2, 3));
  assertEquals(1, pick(1, 1));
  // Out of bounds.
  assertEquals(undefined, pick(3, 1, 2));
  assertEquals(undefined, pick(-1, 1, 2));
  assertEquals(undefined, pick(2 ** 30, 1, 2));
  assertEquals(undefined, pick('x', 1, 2));
})();

(function Sloppy() {
  // These arguments are the parameters.
  function pick(i, a, b) {
    a = 'changed';
    return arguments[i];
  }
  optimize(pick, 1, 2, 3);
  assertEquals('changed', pick(1, 2, 3));
  assertEquals(3, pick(2, 2, 3));
  assertEquals(undefined, pick(1));
  assertEquals(undefined, pick(4, 1, 2));
})();

(function Rest() {
  function pick(i, ...rest) { return rest.length * 100 + rest[i]; }
  optimize(pick, 1, 2, 3);
  assertEquals(203, pick(1, 2, 3));
  assertEquals(102, pick(0, 2));
  assertEquals(NaN, pick(0));
  assertEquals(NaN, pick(5, 1, 2));
})();

(function Inlined() {
  function count() { return arguments.length * 1000 + arguments[0]; }
  function last(...rest) { return rest[rest.length - 1]; }
  function f(a, b) { return count(a, b) + last(a, b); }
  %PrepareFunctionForOptimization(count);
  %PrepareFunctionForOptimization(last);
  optimize(f, 1, 2);
  assertEquals(2003, f(1, 2));
  assertEquals(2003.5, f(0.5, 3));
})();

(function LazyDeoptimization() {
  // The arguments are needed after all, as an object.
  let trigger = false;
  function called() { if (trigger) %DeoptimizeFunction(f); }
  %NeverOptimizeFunction(called);
  function f(a, b) {
    const first = arguments[0];
    called();
    if (trigger) return [first, Array.from(arguments), arguments.length];
    return arguments[1];
  }
  optimize(f, 1, 2, 3);
  assertEquals(2, f(1, 2, 3));
  trigger = true;
  assertEquals([1, [1, 2, 3], 3], f(1, 2, 3));
})();
