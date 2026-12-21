// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Loads and stores of elements in the traps of proxies.

const reflect = {
  get(t, k, r) { return Reflect.get(t, k, r); },
  set(t, k, v, r) { return Reflect.set(t, k, v, r); },
};
const direct = {
  get(t, k) { return t[k]; },
  set(t, k, v) { t[k] = v; return true; },
};
const constant = {get() { return 'constant'; }, set() { return true; }};

function slowElements(o) {
  Object.defineProperty(o, 5000000, {value: 'far', configurable: true, writable: true, enumerable: true});
  return o;
}

const targets = [
  () => [], () => [1, 2, 3], () => [1, , 3], () => [0.5, 1.5], () => [0.5, , 2.5, NaN, -0],
  () => ['a', 'b', {}], () => ['a', , undefined, null], () => ({0: 1, 2: 'x'}), () => ({}),
  () => slowElements({1: 'one'}), () => slowElements([1, 2, 3]),
  () => new Uint8Array([1, 2, 3]), () => new Float64Array([0.5, NaN, -0]), () => new BigInt64Array(3),
  () => new String('abc'), () => new Proxy([1, 2, 3], {}), () => new Proxy([1, 2], direct),
  () => (function() { return arguments; })(1, 'x', 0.5),
  () => (function(a, b) { return arguments; })(1, 'x', 0.5),
  () => (function(a) { 'use strict'; return arguments; })(1, 'x', 0.5),
  () => Object.preventExtensions([1, 2, 3]), () => Object.preventExtensions({0: 'a', 1: 0.5}),
  () => Object.create([1, 2, 3]), () => Object.create({1: 'inherited', get 2() { return this; }}),
  () => Object.setPrototypeOf([, 'own'], ['p', 'q', 'r']),
  () => Object.setPrototypeOf([, 'own'], new Proxy(['p', 'q', 'r'], {})),
  () => { const a = [1, 2, 3, 4]; a.pop(); a.pop(); return a; },
  () => Object.create(new Int8Array([7, 8, 9])), () => function() {}, () => new Map([[1, 2]]),
];
const keys = [0, 1, 2, 3, 4, 16, 17, '0', '2', '03', -1, '-1', 1.5, 1000000, 5000000, 4294967294, 4294967295,
              '4294967296', 2 ** 53, 1e21, -0, NaN, Symbol.iterator, 'length'];

function outcome(f) {
  try { return [f()]; } catch (e) { return e.constructor; }
}

for (const make of targets) {
  for (const handler of [reflect, direct, {}]) {
    const target = make(), proxy = new Proxy(target, handler);
    for (let round = 0; round < 3; round++) {
      for (const k of keys) {
        // The getter of the length wants a typed array, not a proxy.
        if (k === 'length' && !Object.hasOwn(target, k)) continue;
        // A getter of the prototype sees the receiver.
        const expected = target[k];
        const seen = proxy[k];
        if (expected === target) {
          assertSame(handler === direct ? target : proxy, seen);
        } else if (typeof expected != 'function') {
          assertSame(expected, seen);
        }
        assertEquals(k in target, k in proxy);
      }
    }
  }
}

// What a store through a proxy does is what the store to the target does. The
// trap doesn't claim success if a character of a string stays what it was.
const honest = {set(t, k, v) { t[k] = v; return t[k] === v; }};
for (const make of targets) {
  for (const k of keys) {
    if (typeof k == 'symbol') continue;
    const a = make(), b = make(), proxy = new Proxy(b, honest);
    for (const v of [7, 0.25, 'text']) {
      assertEquals(outcome(() => { a[k] = v; return a[k]; }), outcome(() => { proxy[k] = v; return b[k]; }));
    }
    assertEquals(Reflect.ownKeys(a).length, Reflect.ownKeys(b).length);
  }
}

(function TestInvariants() {
  function read(p, k) { return p[k]; }
  function write(p, k, v) { 'use strict'; p[k] = v; }
  for (let round = 0; round < 3; round++) {
    for (const make of [() => ['a', 'b'], () => ({0: 'a', 1: 'b'}), () => ['a', , 'b'], () => [0.5, 1.5]]) {
      // Elements that can be changed: the trap may say anything.
      for (const target of [make(), Object.preventExtensions(make()), slowElements(make())]) {
        const p = new Proxy(target, constant);
        for (const k of [0, 1, 2, 50]) {
          assertSame('constant', read(p, k));
          write(p, k, 'other');
        }
      }
      // They can be written, but aren't configurable: any value is right.
      const sealed = new Proxy(Object.seal(make()), constant);
      assertSame('constant', read(sealed, 0));
      write(sealed, 0, 'other');
      // Constants have to stay what they are.
      const frozen = Object.freeze(make());
      const p = new Proxy(frozen, constant);
      assertThrows(() => read(p, 0), TypeError);
      assertThrows(() => write(p, 0, 'other'), TypeError);
      write(p, 0, frozen[0]);
      assertSame('constant', read(p, 5));
      write(p, 5, 'other');
      assertSame(frozen[0], read(new Proxy(frozen, {get: () => frozen[0]}), 0));
    }
    // One constant element between others.
    const target = Object.defineProperty(['a', 'b', 'c'], 1, {value: 'fixed', writable: false, configurable: false});
    const p = new Proxy(target, constant);
    assertSame('constant', read(p, 0));
    assertThrows(() => read(p, 1), TypeError);
    assertThrows(() => write(p, 1, 'other'), TypeError);
    write(p, 1, 'fixed');
    // Accessors without a getter have to be undefined, and those without a setter can't be written.
    const half = Object.defineProperty({}, 3, {set() {}, configurable: false});
    assertThrows(() => read(new Proxy(half, constant), 3), TypeError);
    const other = Object.defineProperty({}, 3, {get() {}, configurable: false});
    assertThrows(() => write(new Proxy(other, constant), 3, 1), TypeError);
    // A proxy as the target of a proxy.
    const inner = new Proxy(Object.freeze(['a']), {});
    assertThrows(() => read(new Proxy(inner, constant), 0), TypeError);
    // Characters of strings and elements of typed arrays.
    assertThrows(() => read(new Proxy(new String('abc'), constant), 1), TypeError);
    assertSame('constant', read(new Proxy(new String('abc'), constant), 3));
    assertSame('constant', read(new Proxy(new Uint8Array(2), constant), 1));
  }
})();

(function TestOptimized() {
  const list = ['a', 'b', 'c'], p = new Proxy(list, reflect);
  function sum(p, n) { let s = ''; for (let i = 0; i < n; i++) s += p[i]; return s; }
  %PrepareFunctionForOptimization(sum);
  assertSame('abc', sum(p, 3));
  assertSame('abcundefined', sum(p, 4));
  %OptimizeFunctionOnNextCall(sum);
  assertSame('abc', sum(p, 3));
  Array.prototype[3] = 'far';
  assertSame('abcfar', sum(p, 4));
  delete Array.prototype[3];
  Object.freeze(list);
  assertSame('abcundefined', sum(p, 4));
})();
