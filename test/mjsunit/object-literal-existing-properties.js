// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Computed values in object literals, and public class fields: definitions of
// properties that are there already, in objects of all kinds.

function attributes(o, k) {
  const d = Object.getOwnPropertyDescriptor(o, k);
  assertTrue(d.writable && d.enumerable && d.configurable);
  return d.value;
}

(function TestLiterals() {
  // More than 128 properties make a dictionary.
  for (const count of [1, 3, 20, 127, 128, 129, 300]) {
    const names = Array.from({length: count}, (_, i) => 'p' + i);
    const make = new Function(
        'x', `return {${names.map((n, i) => i % 3 ? n + ': x' : n + ': ' + i)}};`);
    const twice = new Function(
        'x', 'y', `return {${names.map(n => n + ': x')}, p0: y, ${names[count - 1]}: [x, y]};`);
    for (let round = 0; round < 20; round++) {
      const value = [round, round + 0.5, 'v' + round, {}, undefined, null, 1n][round % 7];
      const o = make(value);
      assertEquals(names, Object.keys(o));
      names.forEach((n, i) => assertSame(i % 3 ? value : i, attributes(o, n)));
      const t = twice(value, round);
      if (count > 1) assertSame(round, attributes(t, 'p0'));
      assertEquals([value, round], attributes(t, names[count - 1]));
      if (round == 10) { %OptimizeFunctionOnNextCall(make); %OptimizeFunctionOnNextCall(twice); }
      else { %PrepareFunctionForOptimization(make); %PrepareFunctionForOptimization(twice); }
    }
  }
})();

(function TestAccessorsInLiterals() {
  function f(x) {
    return {
      a: x, get b() { return 'getter'; }, b: x, c: x, set c(v) { this.d = v; },
      __proto__: {a: 1, get z() { return 5; }}, z: x
    };
  }
  for (let i = 0; i < 10; i++) {
    const o = f(i);
    assertSame(i, attributes(o, 'a'));
    assertSame(i, attributes(o, 'b'));
    assertSame(undefined, o.c);
    assertSame(i, attributes(o, 'z'));
    o.c = 7;
    assertSame(7, o.d);
  }
  function none(x) { return {__proto__: null, a: x, b: 1, a: x + 1}; }
  for (let i = 0; i < 10; i++) {
    assertSame(i + 1, attributes(none(i), 'a'));
    assertSame(null, Object.getPrototypeOf(none(i)));
  }
})();

(function TestClassFields() {
  // A constructor can return any object, and the fields are defined on that.
  class Base { constructor(o) { return o; } }
  class Fields extends Base { a = 'field'; b = 'other'; }
  function apply(make, test) {
    for (let i = 0; i < 12; i++) {
      const o = make(i);
      new Fields(o);
      test(o);
    }
  }
  const slow = o => { for (let i = 0; i < 1100; i++) o['x' + i] = i; delete o.x5; return o; };
  const plain = o => {
    assertSame('field', attributes(o, 'a'));
    assertSame('other', attributes(o, 'b'));
  };
  apply(i => ({}), plain);
  apply(i => ({a: i}), plain);
  apply(i => ({a: i + 0.5, b: {}}), plain);
  apply(i => slow({a: i}), plain);
  apply(i => slow({b: i, a: i}), plain);
  apply(i => slow({}), plain);
  const hidden = {value: 1, writable: true, enumerable: false, configurable: true};
  const readonly = {value: 1, writable: false, enumerable: true, configurable: true};
  const getter = {get() { return 'getter'; }, configurable: true, enumerable: true};
  let calls = 0;
  const setter = {set(v) { calls++; }, configurable: true, enumerable: true};
  for (const d of [hidden, readonly, getter, setter]) {
    apply(i => Object.defineProperty({}, 'a', d), plain);
    apply(i => Object.defineProperty(slow({}), 'a', d), plain);
    apply(i => Object.create({}, {a: d}), plain);
    apply(i => slow(Object.create({}, {b: d})), plain);
  }
  assertEquals(0, calls);
  // Properties that can't be configured.
  const fixed = {value: 1, writable: true, enumerable: true, configurable: false};
  const constant = {value: 1, writable: false, enumerable: true, configurable: false};
  for (const kind of [o => o, slow]) {
    for (let i = 0; i < 12; i++) {
      const o = Object.defineProperty(kind({}), 'a', fixed);
      assertThrows(() => new Fields(o), TypeError);
      assertSame(1, o.a);
      assertFalse(Object.getOwnPropertyDescriptor(o, 'a').configurable);
      const c = Object.defineProperty(kind({}), 'a', constant);
      assertThrows(() => new Fields(c), TypeError);
      assertSame(1, c.a);
      const frozen = Object.freeze(kind({a: 1}));
      assertThrows(() => new Fields(frozen), TypeError);
      const closed = Object.preventExtensions(kind({a: 1}));
      assertThrows(() => new Fields(closed), TypeError);
      assertSame('field', closed.a);
      assertFalse('b' in closed);
    }
  }
  // Nothing else has them, whatever the prototypes say.
  apply(i => Object.create({get a() { return 1; }, set a(v) { throw 1; }}), plain);
  apply(i => Object.create(Object.freeze({a: 1})), plain);
  const proxied = [];
  new Fields(new Proxy({}, {defineProperty(t, k, d) { proxied.push(k); return Reflect.defineProperty(t, k, d); }}));
  assertEquals(['a', 'b'], proxied);
})();

(function TestPrivateFields() {
  class Base { constructor(o) { return o; } }
  class Private extends Base { #p = 1; static has(o) { return #p in o; } }
  for (const make of [() => ({}), () => { const o = {}; for (let i = 0; i < 1100; i++) o['x' + i] = i; delete o.x5; return o; }]) {
    for (let i = 0; i < 12; i++) {
      const o = make();
      new Private(o);
      assertTrue(Private.has(o));
      assertThrows(() => new Private(o), TypeError);
    }
  }
})();

(function TestProtectors() {
  // `then` and others that V8 looks at in secret.
  class Base { constructor(o) { return o; } }
  class Then extends Base { then = undefined; }
  class Species extends Base { constructor(o) { super(o); } [Symbol.species] = 1; }
  new Then(Promise.prototype);
  assertSame(undefined, Promise.prototype.then);
  assertSame(undefined, Promise.resolve(1).then);
})();
