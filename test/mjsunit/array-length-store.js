// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// Stores to the length of arrays, in code of all tiers.

function strict(a, n) { 'use strict'; return a.length = n; }
function sloppy(a, n) { return a.length = n; }
function keyed(a, k, n) { 'use strict'; return a[k] = n; }
%PrepareFunctionForOptimization(strict);
%PrepareFunctionForOptimization(sloppy);

const makers = [
  n => Array.from({length: n}, (_, i) => i),
  n => Array.from({length: n}, (_, i) => i + 0.5),
  n => Array.from({length: n}, (_, i) => ({i})),
  n => Array.from({length: n}, (_, i) => i % 2 ? 'x' + i : i),
  n => { const a = []; for (let i = 0; i < n; i++) a.push(i); return a; },
  n => { const a = []; for (let i = 0; i < n; i++) a.push(i / 4); return a; },
  n => { const a = Array(n); for (let i = 0; i < n; i += 3) a[i] = i; return a; },
  n => { const a = Array(n); for (let i = 0; i < n; i += 3) a[i] = i + 0.5; return a; },
  n => { const a = Array(n); for (let i = 0; i < n; i += 3) a[i] = 's'; return a; },
];

function check(array, before, length) {
  assertEquals(length, array.length);
  let right = true;
  for (let i = 0; i < length + 20; i++) {
    const kept = i < length && i in before;
    right &&= kept == i in array &&
        Object.is(kept ? before[i] : undefined, array[i]);
  }
  assertTrue(right);
}

function all() {
  for (const make of makers) {
    for (const old of [0, 1, 3, 16, 17, 18, 40, 100]) {
      for (const length of [0, 1, 2, 8, 15, 16, 17, 30, 40, 41, 100, 120]) {
        for (const store of [strict, sloppy, (a, n) => keyed(a, 'length', n)]) {
          const array = make(old), before = {length: old};
          for (let i = 0; i < old; i++) if (i in array) before[i] = array[i];
          assertEquals(length, store(array, length));
          check(array, before, length);
          array.push('end');
          assertEquals(length + 1, array.length);
          assertEquals('end', array[length]);
        }
      }
    }
  }
}
all();
gc();
%OptimizeFunctionOnNextCall(strict);
%OptimizeFunctionOnNextCall(sloppy);
all();
gc();

(function TestLiterals() {
  // Arrays that share their elements with the literal.
  for (let i = 0; i < 5; i++) {
    const a = [1, 2, 3, 4], b = ['a', 'b', 'c'];
    strict(a, 3);
    strict(b, 1);
    assertEquals([1, 2, 3], a);
    assertEquals(['a'], b);
  }
  for (let i = 0; i < 5; i++) {
    const a = [1, 2, 3];
    strict(a, 0);
    a.push(i);
    assertEquals([i], a);
  }
})();

(function TestValues() {
  const a = [1, 2, 3, 4, 5];
  assertEquals('4', strict(a, '4'));
  assertEquals([1, 2, 3, 4], a);
  assertEquals(3.0, strict(a, 3.0));
  assertEquals([1, 2, 3], a);
  assertThrows(() => strict(a, -1), RangeError);
  assertThrows(() => strict(a, 1.5), RangeError);
  assertThrows(() => sloppy(a, 2 ** 32), RangeError);
  assertThrows(() => strict(a, 'x'), RangeError);
  assertThrows(() => strict(a, 1n), TypeError);
  assertEquals([1, 2, 3], a);
  let calls = 0;
  strict(a, {valueOf() { calls++; return 2; }});
  assertEquals(2, calls);
  assertEquals([1, 2], a);
  strict(a, 2 ** 31 + 5);
  assertEquals(2 ** 31 + 5, a.length);
  strict(a, 1);
  assertEquals([1], a);
})();

(function TestArraysThatCannotShrink() {
  const fixed = Object.defineProperty([1, 2, 3], 'length', {writable: false});
  assertThrows(() => strict(fixed, 2), TypeError);
  assertThrows(() => strict(fixed, 3), TypeError);
  assertEquals(2, sloppy(fixed, 2));
  assertEquals([1, 2, 3], fixed);
  const frozen = Object.freeze([1, 2, 3]);
  assertThrows(() => strict(frozen, 2), TypeError);
  assertEquals(2, sloppy(frozen, 2));
  assertEquals([1, 2, 3], frozen);
  const sealed = Object.seal([1, 2, 3]);
  assertThrows(() => strict(sealed, 2), TypeError);
  assertEquals(2, sloppy(sealed, 2));
  assertEquals([1, 2, 3], sealed);
  const closed = Object.preventExtensions([1, 2, 3]);
  strict(closed, 2);
  assertEquals([1, 2], closed);
  assertThrows(() => 'use strict' && Object.defineProperty(closed, 2, {value: 1}), TypeError);
  const sticky = [1, 2, 3];
  Object.defineProperty(sticky, 1, {configurable: false});
  assertThrows(() => strict(sticky, 0), TypeError);
  assertEquals(2, sticky.length);
  const slow = [1, 2, 3];
  slow[1e6] = 1;
  strict(slow, 2);
  assertEquals([1, 2], slow);
})();

(function TestOtherReceivers() {
  class Sub extends Array {}
  const sub = Sub.of(1, 2, 3);
  strict(sub, 1);
  assertEquals(1, sub.length);
  const child = Object.create([1, 2, 3]);
  strict(child, 1);
  assertEquals(1, child.length);
  assertTrue(child.hasOwnProperty('length'));
  assertEquals(3, Object.getPrototypeOf(child).length);
  strict(Array.prototype, 0);
  function f(a, b) {}
  assertThrows(() => strict(f, 1), TypeError);
  assertEquals(2, f.length);
  const named = [1, 2, 3];
  named.x = 1;
  delete named.x;
  for (let i = 0; i < 50; i++) named['p' + i] = i;
  strict(named, 1);
  assertEquals(1, named.length);
  assertEquals(undefined, named[1]);
})();

(function TestIteration() {
  // An iterator sees the new end.
  const a = [1, 2, 3, 4, 5, 6], seen = [];
  for (const x of a) {
    seen.push(x);
    if (x == 2) strict(a, 3);
  }
  assertEquals([1, 2, 3], seen);
  a.push(7);
  assertEquals([1, 2, 3, 7], a);
})();
