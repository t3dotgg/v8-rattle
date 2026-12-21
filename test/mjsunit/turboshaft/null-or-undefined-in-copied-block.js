// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// Only the lower half of {x} is needed to see if it is null or undefined, so it
// is loaded as a word. The branch on {c} is known on some of the ways to it, so
// its block, with the load, is copied for each of them.

function first(o, a, b) {
  let c = false;
  if (a > 1) { c = true; o.y = 1; }
  else if (a > 0) { c = b > 1; o.y = 2; }
  else { o.y = 3; }
  const x = o.x;
  if (c) o.y = 7;
  return x == null;
}

// The word is live across a call that can start a GC, and so in a stack slot.
const call = () => gc();
%NeverOptimizeFunction(call);
function second(o, a, b) {
  let c = false;
  if (a > 1) { c = true; o.y = 1; }
  else if (a > 0) { c = b > 1; o.y = 2; }
  else { o.y = 3; }
  const x = o.x;
  if (c) o.y = 7;
  call();
  return x == null ? 1 : 3;
}

// Once in a loop, where the copies meet at the loop's end.
function third(list, a, b) {
  let count = 0;
  for (const o of list) {
    let c = false;
    if (a > 1) { c = true; o.y = 1; }
    else if (a > 0) { c = b > 1; o.y = 2; }
    else { o.y = 3; }
    const x = o.x;
    if (c) o.y = 7;
    if (x != null) count++;
  }
  return count;
}

const values = [{}, null, undefined, 1, "text", 1.5, false, Symbol(), 0];
const make = (x) => ({ x, y: 1 });
function run() {
  for (let a = 0; a < 3; a++) {
    for (const x of values) {
      const nothing = x === null || x === undefined;
      assertEquals(nothing, first(make(x), a, 2));
      assertEquals(nothing ? 1 : 3, second(make(x), a, 2));
    }
    assertEquals(values.length - 2, third(values.map(make), a, 2));
  }
}
for (const f of [first, second, third]) %PrepareFunctionForOptimization(f);
run();
run();
for (const f of [first, second, third]) %OptimizeFunctionOnNextCall(f);
run();
