// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// == between objects, null and undefined is compiled without a call.

function equal(a, b) { return a == b; }
function different(a, b) { return a != b; }
const o = {};
const undetectable = %GetUndetectable();

const values = [o, {}, [], () => 1, null, undefined];
for (const f of [equal, different]) {
  %PrepareFunctionForOptimization(f);
  for (const a of values) f(a, o);
  for (const b of values) f(o, b);
  f(null, undefined);
  %OptimizeFunctionOnNextCall(f);
  const yes = f == equal;
  for (const a of values) {
    for (const b of values) {
      const expected = a === b || (a === null || a === undefined) &&
                                      (b === null || b === undefined);
      assertEquals(expected ? yes : !yes, f(a, b));
    }
  }
  assertOptimized(f);
}

// Undetectable objects are equal to null and undefined, and to themselves.
assertTrue(equal(undetectable, null));
assertTrue(equal(undefined, undetectable));
assertTrue(equal(undetectable, undetectable));
assertFalse(equal(undetectable, o));
assertFalse(equal(o, undetectable));
assertFalse(different(undetectable, null));

// Numbers and strings aren't objects, and convert those that they are compared
// with.
assertTrue(equal(1, {valueOf() { return 1; }}));
assertTrue(equal([5], '5'));
assertFalse(equal(0, null));
assertTrue(different(0, undefined));
assertTrue(equal(1, 1));

// null on one side, and whatever comes.
function isNull(a) { return a == null; }
%PrepareFunctionForOptimization(isNull);
isNull(o);
isNull(null);
isNull(undefined);
%OptimizeFunctionOnNextCall(isNull);
assertTrue(isNull(null));
assertTrue(isNull(undefined));
assertFalse(isNull(o));
assertFalse(isNull(0));
assertFalse(isNull(''));
assertTrue(isNull(undetectable));
