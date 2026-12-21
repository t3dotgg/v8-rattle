// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan --turbolev-escape-analysis

// Loop Phis that were Smis are Int32 values after Phi untagging. The checks that
// they would still fit into a Smi are only needed for uses that need a Smi.

// The largest Smi with 31 bits.
const kMaxSmi = 2 ** 30 - 1;

// The counter leaves the range of Smis with 31 bits, and is only computed with.
function sum(from, to, step) {
  let s = 0;
  for (let i = from; i <= to; i += step) s = (s + i) | 0;
  return s;
}
%PrepareFunctionForOptimization(sum);
sum(0, 10, 1);
sum(0, 10, 1);
%OptimizeFunctionOnNextCall(sum);
assertEquals(55, sum(0, 10, 1));
assertEquals((4 * kMaxSmi + 6) | 0, sum(kMaxSmi, kMaxSmi + 3, 1));
assertEquals((2 ** 31 - 1 + 2 ** 31 - 2) | 0, sum(2 ** 31 - 2, 2 ** 31 - 1, 1));

// Here it is stored into a field for Smis, which must not get a number that
// doesn't fit.
class Box {
  constructor(value) { this.value = value; }
}
new Box(1);
function store(box, from, n) {
  let i = from;
  while (n-- > 0) {
    box.value = i;
    i = i + 1;
  }
  return i;
}
%PrepareFunctionForOptimization(store);
store(new Box(1), 0, 10);
store(new Box(1), 0, 10);
%OptimizeFunctionOnNextCall(store);
let box = new Box(1);
assertEquals(10, store(box, 0, 10));
assertEquals(9, box.value);
box = new Box(1);
assertEquals(kMaxSmi + 5, store(box, kMaxSmi - 2, 7));
assertEquals(kMaxSmi + 4, box.value);
assertEquals('' + (kMaxSmi + 4), JSON.stringify(box.value));

// And here into an array for Smis.
function fill(array, from) {
  let x = from;
  for (let i = 0; i < array.length; i++) {
    array[i] = x;
    x = x + 1;
  }
}
%PrepareFunctionForOptimization(fill);
fill([1, 2, 3], 5);
fill([1, 2, 3], 5);
%OptimizeFunctionOnNextCall(fill);
let array = [1, 2, 3];
fill(array, 5);
assertEquals([5, 6, 7], array);
array = [1, 2, 3];
fill(array, kMaxSmi - 1);
assertEquals([kMaxSmi - 1, kMaxSmi, kMaxSmi + 1], array);

// An object that only exists in a deopt frame has a field for Smis.
let trigger = 1;
function materialize(from, n) {
  let x = from;
  let last = new Box(0);
  for (let i = 0; i < n; i++) {
    last = new Box(x);
    x = x + trigger;
  }
  return last;
}
%PrepareFunctionForOptimization(materialize);
materialize(0, 5);
materialize(0, 5);
%OptimizeFunctionOnNextCall(materialize);
assertEquals(4, materialize(0, 5).value);
let result = materialize(kMaxSmi - 1, 4);
assertEquals(kMaxSmi + 2, result.value);
trigger = 0.5;
result = materialize(kMaxSmi, 2);
assertEquals(kMaxSmi + 0.5, result.value);
result.value = 'text';
assertEquals('text', result.value);

// An index that isn't a Smi any more is out of bounds.
function load(array, from, n) {
  let x = 0;
  for (let i = from; n-- > 0; i += 2 ** 28) x += array[i & (2 ** 31 - 1)] === undefined ? 1 : 2;
  return x;
}
%PrepareFunctionForOptimization(load);
load([1, 2], 0, 2);
load([1, 2], 0, 2);
%OptimizeFunctionOnNextCall(load);
assertEquals(3, load([1, 2], 0, 2));
assertEquals(9, load([1, 2], 0, 8));

// Addresses in typed arrays that leave the range of Smis with 31 bits, with
// elements that are unsigned or doubles.
const buffer = new ArrayBuffer(64);
const bytes = new Uint8Array(buffer);
const words = new Uint32Array(buffer);
const doubles = new Float64Array(buffer);
for (let i = 0; i < 64; i++) bytes[i] = i * 37;
doubles[3] = 0.5;
function walk(from, n) {
  let p = from;
  let q = from + 24;
  let result = 0;
  while (n-- > 0) {
    const word = words[(p & 63) >> 2] | 0;
    if (bytes[(p + 1) & 63] > 100) result = (result + word) | 0;
    if (doubles[(q & 63) >> 3] == 0.5) result = (result ^ 1) | 0;
    p = (p + 4) | 0;
    q = (q + 8) | 0;
  }
  return result;
}
const starts = [0, kMaxSmi - 3, kMaxSmi - 23, -kMaxSmi - 9, 2 ** 31 - 40];
const expected = starts.map(from => walk(from, 9));
%PrepareFunctionForOptimization(walk);
walk(0, 20);
walk(0, 20);
%OptimizeFunctionOnNextCall(walk);
assertEquals(expected, starts.map(from => walk(from, 9)));
