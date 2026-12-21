// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// A loop Phi with a tagged or Float64 value from in front of the loop, and
// Int32 values from inside, becomes an Int32. When the guess about the first
// value fails, the function deopts once, and the next code for it doesn't guess.

function hash(state, n) {
  let a = state[0], b = state[1], c = state[2];
  for (let i = 0; i < n; i++) {
    const t = (a + (b ^ (c >>> 3)) + i) | 0;
    c = b;
    b = a;
    a = t;
  }
  return [a, b, c];
}

%PrepareFunctionForOptimization(hash);
const doubles = [1, 0x7fffffff, 0.5];  // PACKED_DOUBLE_ELEMENTS.
doubles[2] = -5;
const expected = hash(doubles, 20);
hash(doubles, 20);
%OptimizeFunctionOnNextCall(hash);
assertEquals(expected, hash(doubles, 20));

// Values that aren't an Int32.
for (const first of [0.5, -0, NaN, Infinity, 2 ** 31, -(2 ** 31) - 1, 2 ** 53]) {
  function reference(state, n) {
    let a = state[0], b = state[1], c = state[2];
    for (let i = 0; i < n; i++) {
      const t = (a + (b ^ (c >>> 3)) + i) | 0;
      c = b;
      b = a;
      a = t;
    }
    return [a, b, c];
  }
  %NeverOptimizeFunction(reference);
  for (const n of [0, 1, 2, 3, 10]) {
    for (let at = 0; at < 3; at++) {
      const state = [1.5, 2, 3];
      state[0] = 1;
      state[at] = first;
      assertEquals(reference(state, n), hash(state, n));
    }
  }
}
%PrepareFunctionForOptimization(hash);
hash(doubles, 20);
%OptimizeFunctionOnNextCall(hash);
assertEquals(expected, hash(doubles, 20));
assertEquals(hash([0.5, 2, 3], 2), hash([0.5, 2, 3], 2));

// The first value is a Smi or a heap number in a field.
function step(o, n) {
  let x = o.x;
  for (let i = 0; i < n; i++) x = (x * 5 + 1) & 0xffff;
  o.x = x;
  return x;
}
%PrepareFunctionForOptimization(step);
const o = {x: 1};
const p = {x: 1.5};
step(o, 5);
p.x = 7;
step(p, 5);
%OptimizeFunctionOnNextCall(step);
assertEquals(((1 * 5 + 1) * 5 + 1), step({x: 1}, 2));
assertEquals(((7 * 5 + 1) * 5 + 1), step(Object.assign({x: 1.5}, {x: 7}), 2));
assertEquals((1.5 * 5 + 1) & 0xffff, step({x: 1.5}, 1));
assertEquals(1.5, step({x: 1.5}, 0));
assertEquals(NaN, step({x: NaN}, 0));
assertEquals(-0, step({x: -0}, 0));
assertEquals('ab', step({x: 'ab'}, 0));

// A Phi inside of the loop between the loop Phi and its backedge.
function branchy(first, values) {
  let last = first;
  for (let i = 0; i < values.length; i++) {
    if (values[i] > 0) {
      last = values[i] | 0;
    } else if (values[i] < 0) {
      last = (last + 1) | 0;
    }
  }
  return last;
}
%PrepareFunctionForOptimization(branchy);
const values = [1.5, -1.5, 0, -2, 7.25, -1];
branchy([1.5, 2][1], values);
branchy([1.5, 2][1], values);
%OptimizeFunctionOnNextCall(branchy);
assertEquals(8, branchy([1.5, 2][1], values));
assertEquals(0.5, branchy(0.5, []));
assertEquals(0.5, branchy(0.5, [0, 0]));
assertEquals(1, branchy(0.5, [-1]));
assertEquals(-(2 ** 31), branchy(2 ** 31 - 1, [-1]));

// The Phi is used as a tagged value and as a Float64 behind the loop.
function uses(first, n) {
  let x = first;
  for (let i = 0; i < n; i++) x = (x ^ i) | 0;
  return {x, half: x / 2, text: '' + x};
}
%PrepareFunctionForOptimization(uses);
uses([1.5, 3][1], 3);
uses([1.5, 3][1], 3);
%OptimizeFunctionOnNextCall(uses);
assertEquals({x: 3 ^ 1 ^ 2, half: 0, text: '0'}, uses([1.5, 3][1], 3));
assertEquals({x: 3, half: 1.5, text: '3'}, uses([1.5, 3][1], 0));
assertEquals({x: 0x7fffffff, half: 0x7fffffff / 2, text: '2147483647'}, uses(0x7fffffff, 0));
assertEquals({x: 0.25, half: 0.125, text: '0.25'}, uses(0.25, 0));

// Nested loops: the inner Phi starts with the outer one.
function nested(first, n) {
  let x = first;
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < i; j++) x = (Math.imul(x, 31) + j) | 0;
    x = x ^ i;
  }
  return x;
}
function nestedReference(first, n) {
  let x = first;
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < i; j++) x = (Math.imul(x, 31) + j) | 0;
    x = x ^ i;
  }
  return x;
}
%NeverOptimizeFunction(nestedReference);
%PrepareFunctionForOptimization(nested);
nested([1.5, 3][1], 5);
nested([1.5, 3][1], 5);
%OptimizeFunctionOnNextCall(nested);
for (const first of [3, 0x7fffffff, 1e10, 0.75, -0, NaN, undefined, '7']) {
  for (const n of [0, 1, 2, 9]) {
    assertEquals(nestedReference(first, n), nested(first, n));
  }
}
