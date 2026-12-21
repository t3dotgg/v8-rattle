// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbolev-escape-analysis

// The box of a double field in an object literal gets its value and the map of
// a HeapNumber after its allocation, which has the map of an
// UninitializedHeapNumber. This isn't a contradiction when escape analysis
// removes the literal, but has to keep the box.

// The second field is a double in the first shape, and tagged in the second. So
// a load of {x} from a literal of the first shape finds the box, on the path
// for the second shape.
function first(y) { return {x: 1, y: y, z: 3}; }
function second(x) { return {y: 2, x: x, z: 3}; }
function third(x) { return {x: x}; }

// Maps with transitions aren't stable. So the compiler doesn't know any more
// what the map is after a call.
first(1.5).more = 1;
second('a').more = 1;
third('a').more = 1;

function opaque(x) { return x; }
%NeverOptimizeFunction(opaque);

function load(o) { return o.x; }
%PrepareFunctionForOptimization(load);
assertEquals(1, load(first(1.5)));
assertEquals('a', load(second('a')));
assertEquals('a', load(third('a')));

function test(f, args, expected) {
  %PrepareFunctionForOptimization(f);
  assertEquals(expected, f(...args));
  assertEquals(expected, f(...args));
  %OptimizeFunctionOnNextCall(f);
  assertEquals(expected, f(...args));
  assertOptimized(f);
}

// The box is an input of a phi.
function phi(y) {
  const o = {x: 1, y: y, z: 3};
  opaque();
  const x = load(o);
  %AssertEscapeAnalysisElided(o);
  return x + o.y;
}
test(phi, [2.5], 3.5);
test(phi, [2.5], 3.5);

// As before, and the literal is needed for the deopt.
function deopt(y, z) {
  const o = {x: 1, y: y, z: 3};
  opaque();
  const x = load(o);
  if (z) return [x, o, z + 1];
  return x + o.y;
}
test(deopt, [2.5, 0], 3.5);
assertEquals([1, {x: 1, y: 2.5, z: 3}, 2], deopt(2.5, 1));
assertUnoptimized(deopt);

// The box is allocated in one block and gets its value in another.
function twoBlocks(y, c) {
  const o = {x: 1, y: c ? opaque(y) : y + 1, z: 3};
  opaque();
  const x = load(o);
  %AssertEscapeAnalysisElided(o);
  return x + o.y;
}
%PrepareFunctionForOptimization(twoBlocks);
assertEquals(4.5, twoBlocks(2.5, false));
test(twoBlocks, [2.5, true], 3.5);
assertEquals(4.5, twoBlocks(2.5, false));

// A box for each round of a loop, and one that all rounds use.
function loop(n, y) {
  const o = {x: 1, y: y, z: 3};
  let sum = 0;
  for (let i = 0; i < n; i++) {
    const p = {x: 1, y: i + 0.5, z: 3};
    opaque();
    sum += load(o) + load(p) + o.y + p.y;
  }
  return sum;
}
test(loop, [4, 2.5], 26);
assertEquals(26, loop(4, 2.5));
