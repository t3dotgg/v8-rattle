// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// The range analysis knows that some indexes are inside of a typed array.

const table = new Uint8Array(256);
for (let i = 0; i < 256; i++) table[i] = i * 7;
const small = new Uint8Array(255);
const words = new Int32Array([0, 1, 255, 256, -1, 0x7fffffff, -0x80000000, 0x12345678]);

// Always inside.
function substitute(word) {
  return table[word & 255] ^ table[(word >> 8) & 255] ^ table[(word >>> 16) & 255] ^ table[word >>> 24];
}
// The table is one too short.
function tooShort(word) {
  return small[word & 255];
}
// The index can be negative.
function signed(word) {
  return table[word >> 24];
}
// An index from a load, with its range.
function indirect(bytes, i) {
  return table[bytes[i]];
}
function indirectSigned(bytes, i) {
  return table[bytes[i]];
}

function test(f, ...lists) {
  const args = lists[0];
  %PrepareFunctionForOptimization(f);
  const expected = lists.map((it) => f(...it));
  f(...args);
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < lists.length; i++) assertEquals(expected[i], f(...lists[i]));
}
test(substitute, ...Array.from(words, (it) => [it]));
for (const word of words) {
  assertEquals(table[word & 255] ^ table[(word >> 8) & 255] ^ table[(word >>> 16) & 255] ^ table[word >>> 24], substitute(word));
}
test(tooShort, [0], [1], [254]);
assertEquals(undefined, tooShort(255));
assertEquals(undefined, tooShort(-1));
test(signed, [0], [0x01000000], [0x7f000000]);
assertEquals(undefined, signed(-1));
test(indirect, [new Uint8Array([3, 255]), 0], [new Uint8Array([3, 255]), 1]);
test(indirectSigned, [new Int8Array([3, -1]), 0]);
assertEquals(undefined, indirectSigned(new Int8Array([3, -1]), 1));

// Loops over the length of the array itself.
function copy(from, to) {
  for (let i = 0; i < from.length; i++) to[i] = from[i];
  return to;
}
test(copy, [new Float64Array([1, 2.5, NaN]), new Float64Array(3)]);
assertEquals(new Float64Array([1, 2.5]), copy(new Float64Array([1, 2.5, -0]), new Float64Array(2)));
const detached = new Float64Array(3);
%ArrayBufferDetach(detached.buffer);
assertEquals(new Float64Array(2), copy(detached, new Float64Array(2)));
