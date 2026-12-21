// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --max-inlined-bytecode-size=1

// Calls of closures that are known by their feedback cell only, or that the
// caller creates. A sloppy function converts its receiver with the native
// context that it belongs to.

function test(make, global) {
  const closure = eval('(function (f, a) { return f(a); })');
  const explicit = eval('(function (f, r, a) { return f.call(r, a); })');
  const check = (k) => {
    const f = make(k);
    let [receiver, free, argument] = closure(f, 5);
    assertSame(global, receiver);
    assertEquals([k, 5], [free, argument]);
    [receiver, free, argument] = explicit(f, undefined, 6);
    assertSame(global, receiver);
    assertEquals([k, 6], [free, argument]);
    assertSame(global, explicit(f, null, 6)[0]);
    assertSame(check, explicit(f, check, 6)[0]);
    assertEquals('object', typeof explicit(f, 7, 6)[0]);
    assertEquals(7, +explicit(f, 7, 6)[0]);
  };
  %PrepareFunctionForOptimization(closure);
  %PrepareFunctionForOptimization(explicit);
  for (let k = 0; k < 4; k++) check(k);
  %OptimizeFunctionOnNextCall(closure);
  %OptimizeFunctionOnNextCall(explicit);
  for (let k = 0; k < 4; k++) check(k);
}

const source = `(function (k) {
  return function (a) { return [this, k, a]; };
})`;
test(eval(source), globalThis);
const realm = Realm.createAllowCrossRealmAccess();
test(Realm.eval(realm, source), Realm.eval(realm, 'globalThis'));

function creates(a) {
  const f = function() { return [this, a]; };
  return f();
}
%PrepareFunctionForOptimization(creates);
creates(1);
creates(2);
%OptimizeFunctionOnNextCall(creates);
assertSame(globalThis, creates(3)[0]);
assertEquals(4, creates(4)[1]);
