// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// Once String.prototype.charAt was called with an index out of bounds, it
// compares the index with the length as if both were unsigned. A negative index
// is a large number then, whatever is known about the index as an int32.

const text = 'abcdefghij';

function smallRange(s, i) {
  i = (i & 15) - 10;
  return text.charAt(i);
}

function knownLength(s, i) {
  i = (i & 15) - 10;
  if (s.length != 10) return 'other length';
  return s.charAt(i);
}

function usedAfterwards(s, i) {
  i = i | 0;
  if (s.charAt(i) == '') return i >= 0 ? 'high' : 'low';
  return i >= 0 ? s.charAt(i) : 'negative';
}

function comparedAsInt32(s, i) {
  i = i | 0;
  if (i < s.length) return s.charAt(i);
  return s.charAt(i) + 'behind';
}

function comparedTheOtherWay(s, i) {
  i = i | 0;
  if (s.length <= i) return s.charAt(i) + 'behind';
  return s.charAt(i);
}

function twice(s, i) {
  i = i | 0;
  const first = s.charAt(i);
  if (i < 0) return first + s.charAt(i) + 'negative';
  return first + s.charAt(i);
}

function inLoop(s, i) {
  let result = '';
  for (let k = 5; k > -5; k--) result += s.charAt(k + i) + '.';
  return result;
}

const indexes = [];
for (let i = -20; i < 20; i++) indexes.push(i);
indexes.push(2 ** 31 - 1, -(2 ** 31), 2 ** 30, -(2 ** 30) - 1);

for (const f of [smallRange, knownLength, usedAfterwards, comparedAsInt32,
                 comparedTheOtherWay, twice, inLoop]) {
  const expected = indexes.map(i => f(text, i));
  // The first code may deoptimize at the index, the next must not.
  for (let round = 0; round < 3; round++) {
    %PrepareFunctionForOptimization(f);
    assertEquals(expected, indexes.map(i => f(text, i)));
    %OptimizeFunctionOnNextCall(f);
    f(text, 2);
    assertEquals(expected, indexes.map(i => f(text, i)));
  }
}
