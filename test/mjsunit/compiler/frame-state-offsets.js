// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --no-always-turbofan
// Flags: --no-concurrent-sparkplug

// Frame states can describe the old value of a variable with the new one and a
// constant.

// Clears the feedback of the functions, so no other thread may still compile
// them with Sparkplug.
function prepare(functions, f, args) {
  for (const g of functions) {
    %DeoptimizeFunction(g);
    %ClearFunctionFeedback(g);
    %PrepareFunctionForOptimization(g);
  }
  f(...args());
  f(...args());
  %OptimizeFunctionOnNextCall(f);
  f(...args());
  assertOptimized(f);
}

const kMax = 2 ** 31 - 1;
const kMin = -(2 ** 31);
// Values from here are 32-bit integers without any check.
const input = new Int32Array(1);

let deoptimize = undefined;
function callee() {
  if (deoptimize) %DeoptimizeFunction(deoptimize);
}
%NeverOptimizeFunction(callee);

// Loops with several variables, which a failed check leaves in the middle of an
// iteration.
(function testCopy() {
  function copy(to, from) {
    let i = -1;
    let j = 10;
    let k = from.length;
    let sum = 0;
    while (--k >= 0) {
      sum += from[++i] | 0;
      to[--j] = from[i];
      sum = (sum + i - j) | 0;
    }
    return [i, j, k, sum, to];
  }
  const args = () =>
      [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]];
  for (let at = 0; at < 10; at++) {
    for (const value of [1.5, 'x', {}, undefined]) {
      const inputs = () => {
        const from = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        from[at] = value;
        return [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], from];
      };
      %DeoptimizeFunction(copy);
      const expected = copy(...inputs());
      prepare([copy], copy, args);
      assertEquals(expected, copy(...inputs()));
      assertUnoptimized(copy);
    }
  }
})();

// Loops that are unrolled.
(function testUnrolled() {
  function find(array) {
    let last = -1;
    let i = 0;
    let j = 100;
    for (; i < 4; i++) {
      j -= 3;
      if (array[i] > 10) last = i;
    }
    return [i, j, last];
  }
  for (let at = 0; at < 4; at++) {
    const inputs = () => {
      const array = [1, 2, 3, 4];
      array[at] = 20.5;
      return [array];
    };
    prepare([find], find, () => [[1, 2, 3, 4]]);
    assertEquals([4, 88, at], find(...inputs()));
    assertUnoptimized(find);
  }
})();

// The old value belongs to the frame of the caller of an inlined function.
(function testInlined() {
  function inner(array, i) {
    return array[i];
  }
  function outer(array) {
    let i = 0;
    let sum = '';
    while (i < 5) {
      const old = i;
      i += 2;
      const value = inner(array, old);
      if (value > 100) sum += [old, i, value] + ';';
    }
    return [i, sum];
  }
  for (let at = 0; at < 5; at += 2) {
    const array = [1, 2, 3, 4, 5];
    array[at] = 101.5;
    prepare([outer, inner], outer, () => [[1, 2, 3, 4, 5]]);
    assertEquals([6, [at, at + 2, 101.5] + ';'], outer(array));
    assertUnoptimized(outer);
  }
})();

// After a call.
(function testLazy() {
  function lazy() {
    const x = input[0];
    const plus = (x + 1) | 0;
    const minus = (x - 1000000000) | 0;
    callee();
    if (deoptimize) return [x, plus, minus];
    return plus ^ minus;
  }
  function twice() {
    const x = input[0];
    const plus = (x + 5) | 0;
    callee();
    const more = (plus + 70000) | 0;
    callee();
    if (deoptimize) return [x, plus, more];
    return more;
  }
  for (const x of [0, 1, -1, 12345, kMax, kMin, kMin + 7]) {
    input[0] = x;
    deoptimize = undefined;
    prepare([lazy], lazy, () => []);
    deoptimize = lazy;
    assertEquals([x, (x + 1) | 0, (x - 1000000000) | 0], lazy());
    assertUnoptimized(lazy);

    deoptimize = undefined;
    prepare([twice], twice, () => []);
    deoptimize = twice;
    assertEquals([x, (x + 5) | 0, (x + 70005) | 0], twice());
    assertUnoptimized(twice);
  }
  deoptimize = undefined;
})();

// The translation can't encode the offset -2^31.
(function testSmallestOffset() {
  function half() {
    const x = input[0];
    const y = (x + kMin) | 0;
    callee();
    if (deoptimize) return [x, y];
    return y;
  }
  function more() {
    const x = input[0];
    const y = (x + kMin) | 0;
    callee();
    const z = (y - 1) | 0;
    callee();
    if (deoptimize) return [x, y, z];
    return z;
  }
  for (const x of [0, 5, -1, kMax, kMin]) {
    input[0] = x;
    const y = (x + kMin) | 0;
    for (const [f, expected] of [[half, [x, y]], [more, [x, y, (y - 1) | 0]]]) {
      deoptimize = undefined;
      prepare([f], f, () => []);
      deoptimize = f;
      assertEquals(expected, f());
      assertUnoptimized(f);
    }
  }
  deoptimize = undefined;

  // An unrolled loop that adds 2^29 four times.
  function quarters(array) {
    const old = input[0];
    let x = old;
    let sum = 0;
    for (let i = 0; i < 4; i++) {
      x = (x + 2 ** 29) | 0;
      sum += array[i + (x & 8)];
    }
    if (sum > 100) return [old, x, sum];
    return sum;
  }
  input[0] = 7;
  prepare([quarters], quarters, () => [[1, 2, 3, 4, {}]]);
  assertEquals([7, 7 + kMin, 1006.5], quarters([1, 2, 3, 1000.5, {}]));
  assertUnoptimized(quarters);
})();

// The old value is a field of an object that isn't allocated in optimized code.
(function testField() {
  function field() {
    const o = {x: input[0], y: 0};
    o.y = (o.x + 3) | 0;
    callee();
    if (deoptimize) return o;
    return o.y;
  }
  for (const x of [7, kMax, kMin]) {
    input[0] = x;
    deoptimize = undefined;
    prepare([field], field, () => []);
    deoptimize = field;
    assertEquals({x, y: (x + 3) | 0}, field());
    assertUnoptimized(field);
  }
  deoptimize = undefined;
})();

// The old value is an argument of an inlined function. This reads the frame
// state of a function that stays optimized.
(function testArguments() {
  function reader() {
    return inner.arguments[0];
  }
  %NeverOptimizeFunction(reader);
  function inner(x) {
    const next = (x + 1) | 0;
    const seen = reader();
    return [next, seen];
  }
  function outer() {
    return inner(input[0]);
  }
  prepare([outer, inner], outer, () => []);
  for (const x of [0, 5, -1, kMax, kMin]) {
    input[0] = x;
    assertEquals([(x + 1) | 0, x], outer());
  }
  assertOptimized(outer);
})();

// An exception in a call leaves the try block, whose handler needs the old
// value.
(function testCatch() {
  let shouldThrow = false;
  function thrower() {
    if (shouldThrow) throw 1;
  }
  %NeverOptimizeFunction(thrower);
  function catcher() {
    const x = input[0];
    let i = x;
    try {
      i = (i + 1) | 0;
      thrower();
      i = (i + 1) | 0;
      thrower();
    } catch (e) {
      return [x, i];
    }
    return i;
  }
  shouldThrow = false;
  prepare([catcher], catcher, () => []);
  shouldThrow = true;
  for (const x of [3, kMax, kMin]) {
    input[0] = x;
    assertEquals([x, (x + 1) | 0], catcher());
  }
})();

// The new value isn't computed on each path, or it is that of another
// iteration.
(function testPaths() {
  function paths(array, n) {
    let i = 0;
    let old = -1;
    let sum = 0;
    while (i < n) {
      old = i;
      if (array[i] > 2) {
        i += 1;
      } else {
        i += 2;
      }
      sum += array[i - 1];
    }
    if (sum > 1000) return [old, i, sum];
    return sum;
  }
  function phi(array, n) {
    let previous = 0;
    let i = 1;
    let sum = 0;
    for (; i < n; previous = i, i += 1) {
      sum += array[previous] + array[i];
    }
    if (sum > 1000) return [previous, i, sum];
    return sum;
  }
  for (const f of [paths, phi]) {
    for (let at = 0; at < 6; at++) {
      const inputs = () => {
        const array = [1, 5, 2, 4, 3, 1, 1, 1];
        array[at] = 2000.5;
        return [array, 6];
      };
      %DeoptimizeFunction(f);
      const expected = f(...inputs());
      prepare([f], f, () => [[1, 5, 2, 4, 3, 1, 1, 1], 6]);
      assertEquals(expected, f(...inputs()));
    }
  }
})();
