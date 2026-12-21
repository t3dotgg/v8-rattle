// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --no-always-sparkplug
// Flags: --no-stress-maglev --no-turbolev --single-threaded

// Without worker threads less is inlined, since the program has to wait until
// it is compiled.

let count = 0;
function make(statements) {
  const f = new Function('a', 'o', `
      ${'a = (a * 3 + 1) | 0;'.repeat(statements)}
      return a + o.y;  // ${count++}: each function has its own feedback.`);
  %PrepareFunctionForOptimization(f);
  return f;
}

const callees = Array.from({length: 6}, () => make(20));
const [f0, f1, f2, f3, f4, f5] = callees;

function f(i, o) {
  return f0(i, o[0]) + f1(i, o[1]) + f2(i, o[2]) + f3(i, o[3]) + f4(i, o[4]) +
         f5(i, o[5]);
}

const objects = Array.from({length: 6}, () => ({y: 1}));

// If a function is inlined, then a deoptimization in it is one of {f}.
let inlined = 0;
for (let odd = 0; odd < 6; odd++) {
  %PrepareFunctionForOptimization(f);
  for (let i = 0; i < 100; i++) f(i, objects);
  const expected = f(0, objects);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(expected, f(0, objects));
  assertOptimized(f);
  assertEquals(expected + 1, f(0, objects.with(odd, {x: odd, y: 2})));
  if (!isOptimized(f)) inlined++;
}
// All six are about 1,400 bytes of bytecode.
assertTrue(inlined >= 2);
assertTrue(inlined <= 4);
