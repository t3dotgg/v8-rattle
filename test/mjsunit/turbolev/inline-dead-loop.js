// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev

// Two functions without feedback are inlined, so each of the calls becomes an
// unconditional deopt. The one in the loop is inlined first, as it is called
// more often. Then {x} doesn't change in the loop anymore. The other one is in
// front of the loop, which is dead after that. Now the only input of the phi of
// {x} in the loop's header is the phi behind the if, and the other way around.
// The compiler has to get along with the deopt frames that still refer to them.

function inLoop(o, k) {
  const y = o.y + k;
  return y > 3 ? o.x * y + k : o.x - y * k + o.y * 2 - k * o.x + y;
}

function beforeLoop(o, k) {
  const y = o.y - k;
  return y > 3 ? o.x * y + k : o.x - y * k + o.y * 2 - k * o.x + y;
}

function f(n, enter, mask, o) {
  let s = 0;
  let x = 0;
  if (enter) {
    s = beforeLoop(o, 1);
    for (let i = 0; i < n; i++) {
      if (i & mask) x = inLoop(o, i);
      s = s + i;
    }
  }
  return s + x;
}

const o = {x: 1, y: 2};
%PrepareFunctionForOptimization(inLoop);
%PrepareFunctionForOptimization(beforeLoop);
%PrepareFunctionForOptimization(f);
for (let i = 0; i < 20; i++) f(10, true, 1, o);
const expected = f(10, true, 1, o);

%ClearFunctionFeedback(inLoop);
%ClearFunctionFeedback(beforeLoop);
%OptimizeFunctionOnNextCall(f);
assertEquals(0, f(10, false, 1, o));
assertEquals(expected, f(10, true, 1, o));
