// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// An addition whose result is truncated can add Int32 values if its inputs are
// integers. Doubles have to be checked for that.

function add(array, i, x) {
  return (array[i] + (x ^ 1)) | 0;
}
function addReference(array, i, x) {
  return (array[i] + (x ^ 1)) | 0;
}
%NeverOptimizeFunction(addReference);

const values = [
  0.5, 0, 1, -1, 2 ** 31 - 1, 2 ** 31, 2 ** 32 - 1, 2 ** 32, 2 ** 32 + 5, -(2 ** 31), -(2 ** 31) - 1, 2 ** 40 + 3,
  -(2 ** 40) - 3, 2 ** 51, 2 ** 52 - 1, 2 ** 52, 2 ** 53 - 1, 2 ** 53, 2 ** 53 + 2, -(2 ** 53), 2 ** 62, 2 ** 63, -(2 ** 63),
  2 ** 64, 1e300, -0, -0.5, 1.5, NaN, Infinity, -Infinity, 4294967295.5, 2147483647.5,
];
for (const seen of [[3.5, 1, 2], [2 ** 40, 2 ** 33 + 1, 2 ** 33 + 1]]) {
  seen[0] = 7;
  for (let i = 0; i < values.length; i++) {
    %PrepareFunctionForOptimization(add);
    add(seen, 1, 5);
    add(seen, 2, 5);
    %OptimizeFunctionOnNextCall(add);
    for (const x of [0, -5, 2 ** 31 - 1, -(2 ** 31)]) {
      assertEquals(addReference(seen, 1, x), add(seen, 1, x));
      assertEquals(addReference(values, i, x), add(values, i, x));
    }
    %DeoptimizeFunction(add);
  }
}

// The value comes from one of two kinds of arrays, so it is a Phi of doubles.
function mixed(array, i, j) {
  return (array[i] + array[j] + (i << 3)) | 0;
}
function mixedReference(array, i, j) {
  return (array[i] + array[j] + (i << 3)) | 0;
}
%NeverOptimizeFunction(mixedReference);
%PrepareFunctionForOptimization(mixed);
const words = new Uint32Array(values.length);
for (let i = 0; i < words.length; i++) words[i] = values[i];
mixed(words, 1, 2);
mixed(values, 1, 2);
mixed(words, 5, 6);
mixed(values, 5, 6);
%OptimizeFunctionOnNextCall(mixed);
for (let i = 0; i < values.length; i++) {
  for (let j = 0; j < values.length; j++) {
    assertEquals(mixedReference(words, i, j), mixed(words, i, j));
    assertEquals(mixedReference(values, i, j), mixed(values, i, j));
  }
}
