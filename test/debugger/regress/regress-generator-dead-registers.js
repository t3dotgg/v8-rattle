// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --turbofan

// Optimized code doesn't store registers in the generator that are dead when it
// suspends. If the interpreter resumes the generator, then the debugger must not
// find any of V8's internal values in them.

Debug = debug.Debug;

let breaks = 0;
let exception = null;

function check(frame, name, isValue) {
  let value;
  try {
    value = frame.evaluate(name).value();
  } catch (e) {
    // It is optimized out.
    return;
  }
  if (value !== undefined) assertTrue(isValue(value), name);
}

function listener(event, exec_state, event_data, data) {
  if (event != Debug.DebugEvent.Break) return;
  try {
    const frame = exec_state.frame(0);
    assertEquals(3, frame.localCount());
    for (let i = 0; i < frame.localCount(); i++) {
      const local = frame.localValue(i);
      if (local.isUnavailable()) continue;
      const value = local.value();
      switch (frame.localName(i)) {
        case 'a': assertEquals(7, value); break;
        case 'x': break;
        case 'y': assertEquals(15, value); break;
        default: assertUnreachable();
      }
    }
    check(frame, 'a', v => v === 7);
    check(frame, 'x', v => typeof v === 'object');
    check(frame, 'y', v => v === 15);
    breaks++;
  } catch (e) {
    exception = e;
  }
}

function* gen(a) {
  let x = {big: a}, y = a + 1;
  yield x.big;
  y += x.big;
  yield y;
  // Both x and y are dead.
  debugger;
  yield 2;
  debugger;
}

function test(optimize) {
  %PrepareFunctionForOptimization(gen);
  for (let i = 0; i < 3; i++) for (const v of gen(i));
  optimize();
  const g = gen(7);
  g.next();
  g.next();
  %DeoptimizeFunction(gen);
  breaks = 0;
  Debug.setListener(listener);
  g.next();
  g.next();
  Debug.setListener(null);
  assertNull(exception);
  assertEquals(2, breaks);
}

test(() => {});
if (%IsMaglevEnabled()) test(() => %OptimizeMaglevOnNextCall(gen));
if (%IsTurbofanEnabled()) test(() => %OptimizeFunctionOnNextCall(gen));
