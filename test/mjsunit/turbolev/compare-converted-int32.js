// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// Comparisons that have seen doubles, of numbers that are known to be int32.

const kMin = -(2 ** 31), kMax = 2 ** 31 - 1;
const ints = [kMin, kMin + 1, -7, -1, 0, 1, 7, kMax - 1, kMax];

// Pairs of a function, which has a number of its own for comparisons with
// doubles, and what the comparison gives.
const constants = [0, -0, 7, -7, 0.5, -0.5, kMin, kMax, kMin - 1, kMax + 1,
                   1e300, -1e300, NaN, Infinity, -Infinity];
const operators = ['<', '<=', '>', '>=', '==', '===', '!=', '!=='];

for (const operator of operators) {
  for (const constant of constants) {
    const text = Object.is(constant, -0) ? '-0' : `(${constant})`;
    for (const [left, right] of [['x', text], [text, 'x']]) {
      const compare = new Function('x', `return ${left} ${operator} ${right}`);
      const f = new Function('compare', `
        return (x) => {
          x = x | 0;
          let result = 0;
          if (compare(x)) result += 1;
          if (!compare(x)) result += 2;
          return result + (compare(x) ? 4 : 8);
        }`)(compare);
      const expected = ints.map(x => compare(x) ? 5 : 10);
      %PrepareFunctionForOptimization(compare);
      %PrepareFunctionForOptimization(f);
      compare(0.5);
      ints.forEach(x => f(x));
      %OptimizeFunctionOnNextCall(f);
      assertEquals(expected, ints.map(x => f(x)));
    }
  }
}

// Two variables.
function less(x, y) { return x < y; }
function greater(x, y) { return x > y; }
function sortTwo(a, b) {
  a = a | 0;
  b = b | 0;
  if (less(a, b)) return [a, b];
  return greater(a, b) ? [b, a] : 'same';
}
%PrepareFunctionForOptimization(less);
%PrepareFunctionForOptimization(greater);
%PrepareFunctionForOptimization(sortTwo);
less(0.5, 1.5);
greater(0.5, 1.5);
sortTwo(1, 2);
sortTwo(2, 1);
sortTwo(2, 2);
%OptimizeFunctionOnNextCall(sortTwo);
for (const a of ints) {
  for (const b of ints) {
    assertEquals(a == b ? 'same' : [Math.min(a, b), Math.max(a, b)],
                 sortTwo(a, b));
  }
}

// The comparator of a sort.
function sorted(numbers) {
  return numbers.slice().sort((a, b) => a - b);
}
%PrepareFunctionForOptimization(sorted);
sorted([3, 1, 2]);
sorted([3, 1.5, 2]);
%OptimizeFunctionOnNextCall(sorted);
assertEquals([1, 2, 3], sorted([3, 1, 2]));
assertEquals([kMin, -1, 0, kMax], sorted([0, kMax, kMin, -1]));
assertEquals([-0.5, 0, 0.5], sorted([0.5, -0.5, 0]));
