// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Reflect.getPrototypeOf and Object.isExtensible for objects of all kinds.

function prototype(o) { return Reflect.getPrototypeOf(o); }
function prototype2(o) { return Object.getPrototypeOf(o); }
function extensible(o) { return Object.isExtensible(o); }
function extensible2(o) { return Reflect.isExtensible(o); }
const check = (o, p, e) => {
  for (let i = 0; i < 3; i++) {
    assertSame(p, prototype(o));
    assertSame(p, prototype2(o));
    assertSame(p, o.__proto__ === undefined && p === null ? null : Object.getOwnPropertyDescriptor(
        Object.prototype, '__proto__').get.call(o));
    assertSame(e, extensible(o));
    assertSame(e, extensible2(o));
  }
};
class A {}
class B extends A {}

function all() {
  check({}, Object.prototype, true);
  check([], Array.prototype, true);
  check(Object.create(null), null, true);
  check(new B, B.prototype, true);
  check(B, A, true);
  check(B.prototype, A.prototype, true);
  check(Object.prototype, null, true);
  check(() => 1, Function.prototype, true);
  check(new Uint8Array(3), Uint8Array.prototype, true);
  check(new String('x'), String.prototype, true);
  check(new Map, Map.prototype, true);
  for (const f of [Object.preventExtensions, Object.seal, Object.freeze]) {
    check(f({a: 1}), Object.prototype, false);
    check(f([1, 2]), Array.prototype, false);
    check(f([]), Array.prototype, false);
    check(f(new B), B.prototype, false);
    check(f(Object.create(null)), null, false);
    check(f(function() {}), Function.prototype, false);
  }
  const slow = {};
  for (let i = 0; i < 1100; i++) slow['x' + i] = i;
  delete slow.x3;
  check(slow, Object.prototype, true);
  Object.preventExtensions(slow);
  check(slow, Object.prototype, false);
  const o = {};
  check(o, Object.prototype, true);
  Object.setPrototypeOf(o, A.prototype);
  check(o, A.prototype, true);

  assertSame(Object.prototype, prototype(globalThis.constructor.prototype));
  assertTrue(extensible(globalThis));
  assertSame(prototype(globalThis), prototype2(globalThis));

  let calls = 0;
  const p = new Proxy({}, {
    getPrototypeOf() { calls++; return B.prototype; },
    isExtensible() { calls++; return true; },
  });
  assertSame(B.prototype, prototype(p));
  assertTrue(p instanceof A);
  assertTrue(extensible(p));
  assertEquals(3, calls);
  assertThrows(() => prototype(new Proxy(Object.freeze({}), {getPrototypeOf() { return null; }})), TypeError);
  assertThrows(() => extensible(new Proxy({}, {isExtensible() { return false; }})), TypeError);

  for (const x of [1, 'a', true, 1n, Symbol()]) {
    assertFalse(extensible(x));
    assertThrows(() => extensible2(x), TypeError);
    assertThrows(() => prototype(x), TypeError);
    assertSame(x.constructor.prototype, prototype2(x));
  }
  for (const x of [null, undefined]) {
    assertFalse(extensible(x));
    assertThrows(() => prototype(x), TypeError);
    assertThrows(() => prototype2(x), TypeError);
  }
}
for (const f of [prototype, prototype2, extensible, extensible2]) %PrepareFunctionForOptimization(f);
all();
for (const f of [prototype, prototype2, extensible, extensible2]) %OptimizeFunctionOnNextCall(f);
all();

(function TestOtherRealms() {
  const other = Realm.create();
  const o = Realm.eval(other, 'globalThis.o = {}');
  check(o, Realm.eval(other, 'Object.prototype'), true);
  const g = Realm.global(other);
  prototype(g);
  extensible(g);
  const detached = Realm.createAllowCrossRealmAccess();
  const h = Realm.global(detached);
  assertTrue(extensible(h));
  Realm.detachGlobal(detached);
  assertSame(null, prototype(h));
})();
