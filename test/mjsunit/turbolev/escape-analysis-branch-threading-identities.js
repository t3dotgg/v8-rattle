// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbolev-escape-analysis
// Flags: --maglev-verify-dominance

// Escape analysis replaces the load of {o.x} by an Identity of {x}. That stands
// in the block of the merge, around which both paths go, since they know what
// {found} is.

function opaque() {}
%NeverOptimizeFunction(opaque);

// The field {x} isn't constant. So the graph builder doesn't know what is in it
// after a call.
const other = {x: 1};
other.x = 2;

function foo(x, c) {
  const o = {x: x};
  let found = false;
  if (c) {
    opaque();
    found = true;
  }
  const y = o.x;
  %AssertEscapeAnalysisElided(o);
  if (found) return y + 1;
  return y + 2;
}

function phi(x, c) {
  const o = {x: x};
  let found = false;
  if (c) {
    opaque();
    found = true;
  }
  let y = o.x;
  if (found) y = 7;
  return [y, y];
}

for (const f of [foo, phi]) {
  %PrepareFunctionForOptimization(f);
  const expected = [f(1, true), f(1, false), f(2, true)];
  assertEquals(expected, [f(1, true), f(1, false), f(2, true)]);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(expected, [f(1, true), f(1, false), f(2, true)]);
  assertOptimized(f);
}
