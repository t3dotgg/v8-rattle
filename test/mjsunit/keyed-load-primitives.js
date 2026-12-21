// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Loads with names that aren't constant from strings, numbers and others.

const symbol = Symbol('s'), missing = Symbol('missing');
String.prototype[symbol] = 'of String';
Number.prototype[symbol] = 'of Number';
Object.prototype.shared = 'of Object';
Object.defineProperty(Boolean.prototype, 'self', {get() { 'use strict'; return this; }});
Object.defineProperty(String.prototype, 'self', {get() { 'use strict'; return this; }});
Object.defineProperty(BigInt.prototype, 'boxed', {get() { return this; }});

function load(o, k) { return o[k]; }
function optional(o, k) { return o?.[k]; }

const long = 'abcdefghijklmnopqrstuvwxyz'.repeat(3);
const cons = long + String(Math.random());
const strings = ['', 'a', 'text', long, cons, cons.slice(3, 40), '\u1234\u5678', 'interned'];
const values = [...strings, 0, 5, 1.5, NaN, true, false, 1n, 12345678901234567890n, Symbol('x'), {}, [1], new String('ab'), new Number(3)];
const names = ['length', symbol, missing, 'shared', 'self', 'boxed', 'toString', 'constructor', 'charAt', 'toFixed', 'none',
               'description', '__proto__', 'valueOf', Symbol.iterator];

function reference(o, k) {
  // The same without a load from a primitive value.
  if (typeof o == 'string' && k === 'length') return Object(o).length;
  return Reflect.get(Object(o), k, o);
}

function all() {
  for (const k of names) {
    for (const v of values) {
      for (const f of [load, optional]) {
        const seen = f(v, k);
        const expected = reference(v, k);
        if (k == 'boxed' && typeof v == 'bigint') {
          assertEquals('object', typeof seen);
          assertEquals(v, seen.valueOf());
        } else {
          assertSame(expected, seen);
        }
      }
    }
    for (const v of [undefined, null]) {
      assertThrows(() => load(v, k), TypeError);
      assertSame(undefined, optional(v, k));
    }
  }
  for (const s of strings) {
    for (const i of [0, 1, 5, 100, -1, '0', '1', '100', 1.5]) {
      const n = Number(i);
      assertSame(Number.isInteger(n) && n >= 0 && n < s.length ? s.charAt(n) : undefined, load(s, i));
    }
  }
}
%PrepareFunctionForOptimization(load);
%PrepareFunctionForOptimization(optional);
all();
all();
%OptimizeFunctionOnNextCall(load);
%OptimizeFunctionOnNextCall(optional);
all();

(function TestChanges() {
  // Properties that come and go, in all places of the chain.
  assertSame(undefined, load('text', 'later'));
  String.prototype.later = 1;
  assertSame(1, load('text', 'later'));
  assertSame(undefined, load(5, 'later'));
  Object.prototype.later = 2;
  assertSame(1, load('text', 'later'));
  assertSame(2, load(5, 'later'));
  delete String.prototype.later;
  assertSame(2, load('text', 'later'));
  delete Object.prototype.later;
  assertSame(undefined, load('text', 'later'));
  assertThrows(() => load('text', {toString() { throw new RangeError; }}), RangeError);
})();

(function TestPrivateNames() {
  class P {
    #x = 1;
    static get(o) { return o.#x; }
    static has(o) { return #x in o; }
    static set(o) { o.#x = 1; }
  }
  for (let i = 0; i < 5; i++) {
    for (const v of ['text', 5, true, 1n, Symbol()]) {
      assertThrows(() => P.get(v), TypeError);
      assertThrows(() => P.set(v), TypeError);
      assertThrows(() => P.has(v), TypeError);
    }
    assertSame(1, P.get(new P));
  }
})();

(function TestRealms() {
  // The prototype is that of the realm of the function that loads.
  const other = Realm.createAllowCrossRealmAccess();
  Realm.eval(other, 'String.prototype.where = "there"; function load(o, k) { return o[k]; }');
  String.prototype.where = 'here';
  const there = Realm.eval(other, 'load');
  for (let i = 0; i < 10; i++) {
    for (const v of ['text', {where: 'x'}, [], {a: 1, where: 'x'}, {b: 1, where: 'x'}, {c: 1, where: 'x'}, {d: 1, where: 'x'}]) {
      if (typeof v == 'string') {
        assertSame('here', load(v, 'where'));
        assertSame('there', there(v, 'where'));
      } else {
        load(v, 'where');
        there(v, 'where');
      }
    }
  }
})();

(function TestPrototypeIsProxy() {
  const log = [];
  Object.setPrototypeOf(Boolean.prototype, new Proxy({}, {get(t, k, r) { log.push(typeof r); return k; }}));
  assertSame('any', load(true, 'any'));
  assertEquals(['boolean'], log);
  Object.setPrototypeOf(Boolean.prototype, Object.prototype);
})();
