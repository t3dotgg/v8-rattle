// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbolev-escape-analysis

// Comparing an object that escape analysis removes with another value folds a
// branch. The phases behind it have to get a graph without the side that is
// never taken.

var same;
let yes = true;

function fresh(a) {
  let list = [same], other = 1;
  if (yes) return [];
}

function compare() {
  let value;
  [same, value] = [];
  same = (() => value)() == fresh();
}

function main() {
  let object = {}, unused = {};
  object.x = compare();
  return same;
}

%PrepareFunctionForOptimization(fresh);
%PrepareFunctionForOptimization(compare);
%PrepareFunctionForOptimization(main);
for (let round = 0; round < 2; round++) {
  assertFalse(main());
  assertFalse(main());
  assertFalse(main());
  %OptimizeFunctionOnNextCall(main);
  assertFalse(main());
  %PrepareFunctionForOptimization(main);
}

// Both sides: the object is itself, and it isn't another one.
function sides(x) {
  let a = {x: x}, b = {x: x};
  let [first, second] = [a, x];
  let sum = a === b ? 1000 : a.x + b.x;
  if (first === a) sum += second;
  if (first === b) sum += 1000;
  return sum;
}
%PrepareFunctionForOptimization(sides);
assertEquals(3, sides(1));
assertEquals(6, sides(2));
%OptimizeFunctionOnNextCall(sides);
assertEquals(3, sides(1));
assertEquals(6, sides(2));
