// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Deletes elements, and names that aren't there.

function strict(o, k) { 'use strict'; return delete o[k]; }
function sloppy(o, k) { return delete o[k]; }

const objects = [
  n => { const o = {}; for (let i = 0; i < n; i++) o[i] = {i}; return o; },
  n => { const o = {}; for (let i = 0; i < n; i++) o[i] = i; return o; },
  n => { const o = {}; for (let i = 0; i < n; i++) o[i] = i + 0.5; return o; },
  n => { const o = {}; for (let i = 0; i < n; i += 2) o[i] = 's' + i; return o; },
  n => Array.from({length: n}, (_, i) => i),
  n => Array.from({length: n}, (_, i) => 'x' + i),
  n => Array.from({length: n}, (_, i) => i / 8),
  n => { const a = Array(n); for (let i = 0; i < n; i += 3) a[i] = i; return a; },
  n => { const a = Array(n); for (let i = 0; i < n; i += 3) a[i] = [i]; return a; },
  n => { const o = {0: 1}; for (let i = 0; i < n; i++) o[i * 1000] = i; return o; },
  n => (function() { return arguments; })(...Array(n).keys()),
  n => (function(a, b) { 'use strict'; return arguments; })(...Array(n).keys()),
  n => (function(a, b) { return arguments; })(...Array(n).keys()),
];

for (const make of objects) {
  for (const n of [0, 1, 2, 5, 16, 17, 18, 63, 64, 65, 200]) {
    for (const remove of [strict, sloppy]) {
      for (const step of [1, 3, -1]) {
        const o = make(n), model = new Map(Object.entries(o));
        const isArray = Array.isArray(o);
        for (let i = 0; i < n + 3; i++) {
          const k = step > 0 ? (i * step) % (n + 3) : n + 2 - i;
          assertTrue(remove(o, i % 2 ? k : String(k)));
          model.delete(String(k));
          assertFalse(k in o);
          assertSame(undefined, o[k]);
          if (isArray) assertEquals(n, o.length);
          if (i % 7 == 0) assertEquals([...model.keys()].sort(), Object.keys(o).sort());
        }
        for (const [k, v] of model) assertSame(v, o[k]);
        // It can be filled again.
        o[1] = 'again';
        assertSame('again', o[1]);
      }
    }
  }
}

(function TestLiterals() {
  for (let i = 0; i < 5; i++) {
    const a = [1, , 3], o = {0: 'a', 1: 'b', 2: 'c', x: 1};
    assertTrue(strict(a, 0));
    assertTrue(strict(o, 1));
    assertEquals([, , 3], a);
    assertEquals({0: 'a', 2: 'c', x: 1}, o);
  }
})();

(function TestNamesLikeIndices() {
  const o = {'-1': 1, '1.5': 1, '4294967295': 1, '4294967294': 1, '01': 1, 7: 1};
  for (const k of [-1, 1.5, 4294967295, 4294967294, '01', -0, 7]) {
    assertTrue(strict(o, k));
    assertFalse(k in o);
  }
  assertEquals([], Object.keys(o));
})();

(function TestWhatCannotBeDeleted() {
  for (const o of [Object.freeze([1, 2]), Object.seal([1, 2]), Object.freeze({0: 1, 1: 2, a: 1}), Object.seal({0: 1, 1: 2, a: 1})]) {
    assertThrows(() => strict(o, 0), TypeError);
    assertFalse(sloppy(o, 1));
    assertEquals(1, o[0]);
    assertTrue(strict(o, 5));
    assertTrue(strict(o, 'nothing'));
    if ('a' in o) assertThrows(() => strict(o, 'a'), TypeError);
  }
  const fixed = Object.defineProperty({}, 3, {value: 1, configurable: false});
  assertThrows(() => strict(fixed, 3), TypeError);
  assertFalse(sloppy(fixed, 3));
  assertTrue(strict(fixed, 2));
  const closed = Object.preventExtensions([1, 2, 3]);
  assertTrue(strict(closed, 1));
  assertEquals([1, , 3], closed);
  assertThrows(() => { 'use strict'; closed[1] = 1; }, TypeError);
  for (const s of ['abc', new String('abc')]) {
    assertThrows(() => strict(s, 1), TypeError);
    assertTrue(strict(s, 3));
    assertThrows(() => strict(s, 'length'), TypeError);
    assertTrue(strict(s, 'none'));
  }
  const typed = new Uint8Array(4);
  assertThrows(() => strict(typed, 1), TypeError);
  assertTrue(strict(typed, 4));
  assertTrue(strict(typed, '-0'));
  assertTrue(strict(typed, 'none'));
  assertThrows(() => strict([], 'length'), TypeError);
  assertThrows(() => strict(function() {}, 'prototype'), TypeError);
  assertTrue(strict(function() {}, 'name'));
  assertTrue(strict(() => 1, 'prototype'));
  assertThrows(() => strict(null, 1), TypeError);
  assertThrows(() => strict(undefined, 'a'), TypeError);
  for (const p of [1, true, 1n, Symbol()]) {
    assertTrue(strict(p, 1));
    assertTrue(strict(p, 'none'));
  }
})();

(function TestAbsentNames() {
  const symbol = Symbol();
  for (const o of [{a: 1, b: 2}, [], function() {}, new Map, /x/, Object.create({c: 1}), new Proxy({a: 1}, {})]) {
    const before = Reflect.ownKeys(o);
    for (const k of ['c', symbol, 'co' + 'nst' + before.length, 'toString', Symbol.iterator, 'then']) {
      assertTrue(strict(o, k));
      assertTrue(sloppy(o, k));
    }
    assertEquals(before, Reflect.ownKeys(o));
  }
  // The property of the prototype stays.
  const child = Object.create({c: 1});
  assertTrue(strict(child, 'c'));
  assertEquals(1, child.c);
  const o = {a: 1, b: 2};
  assertTrue(strict(o, 'b'));
  assertFalse('b' in o);
  assertTrue(strict(o, 'b'));
  assertEquals({a: 1}, o);
  o.b = 3;
  assertEquals(3, o.b);
})();
