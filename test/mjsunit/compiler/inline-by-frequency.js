// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --no-always-sparkplug
// Flags: --no-stress-maglev
// With a single worker thread only a third of this is inlined.
// Flags: --max-inlined-bytecode-size-cumulative=8280

// Large functions are inlined if they are called often enough for their size.
// If one is inlined, then a deoptimization in it is one of {f}.

let count = 0;
function make(statements) {
  const f = new Function('a', 'o', `
      ${'a = (a * 3 + 1) | 0;'.repeat(statements)}
      return a + o.y;  // ${count++}: each function has its own feedback.`);
  %PrepareFunctionForOptimization(f);
  return f;
}

const often0 = make(20), often1 = make(20), often2 = make(20);
const often3 = make(20), often4 = make(20), often5 = make(20);
const seldom = make(20), seldomSmall = make(1);

function f(i, o) {
  let sum = often0(i, o[0]) + often1(i, o[1]) + often2(i, o[2]) +
            often3(i, o[3]) + often4(i, o[4]) + often5(i, o[5]);
  if (i % 10 == 0) sum += seldom(i, o[6]) + seldomSmall(i, o[7]);
  return sum;
}

const objects = Array.from({length: 8}, () => ({y: 1}));

for (let odd = 0; odd < 8; odd++) {
  %PrepareFunctionForOptimization(f);
  for (let i = 0; i < 100; i++) f(i, objects);
  const expected = f(0, objects);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(expected, f(0, objects));
  assertOptimized(f);
  const others = objects.with(odd, {x: odd, y: 2});
  assertEquals(expected + 1, f(0, others));
  if (odd == 6) {
    assertOptimized(f);
  } else {
    assertUnoptimized(f);
  }
}
