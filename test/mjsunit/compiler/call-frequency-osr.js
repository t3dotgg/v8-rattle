// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --no-always-sparkplug
// Flags: --no-stress-maglev --use-osr --max-inlined-bytecode-size-small=0

// The function {behind} is called once in each run of {f}. But runs that go on
// in optimized code after the loop don't count the call, so it must not look
// rare. If it is inlined, then a deoptimization in it is one of {f}.

function behind(a, o) { return a + o.y; }
function inLoop(a) { return a; }
%NeverOptimizeFunction(inLoop);

function f(n, o) {
  let sum = 0;
  for (let i = 0; i < n; i++) {
    sum += inLoop(i);
    if (n > 1) %OptimizeOsr();
  }
  return behind(sum, o);
}

%PrepareFunctionForOptimization(behind);
%PrepareFunctionForOptimization(f);
assertEquals(1, f(1, {y: 1}));
for (let i = 0; i < 40; i++) {
  %PrepareFunctionForOptimization(f);
  assertEquals(46, f(10, {y: 1}));
}
%PrepareFunctionForOptimization(f);
%OptimizeFunctionOnNextCall(f);
assertEquals(1, f(1, {y: 1}));
assertOptimized(f);
assertEquals(2, f(1, {x: 1, y: 2}));
assertUnoptimized(f);
