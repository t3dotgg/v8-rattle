// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// Typed arrays made from arrays of numbers.

const types = [Int8Array, Uint8Array, Uint8ClampedArray, Int16Array, Uint16Array, Int32Array, Uint32Array,
               Float32Array, Float64Array];
const values = [0, 1, -1, 127, 128, 255, 256, 65535, 65536, 2 ** 30, 2 ** 31 - 1, 2 ** 31, 2 ** 32 - 1, 2 ** 32, 2 ** 53,
                -(2 ** 31), -(2 ** 31) - 1, 0.5, -0.5, 1.5, 2.5, 254.5, 255.5, NaN, Infinity, -Infinity, -0, 1e300, 5e-324];
const smis = values.filter(v => Number.isInteger(v) && !Object.is(v, -0) && Math.abs(v) < 2 ** 30);

function make(T, source) { return new T(source); }

function check(source) {
  for (const T of types) {
    const made = make(T, source);
    assertEquals(source.length, made.length);
    const one = new T(1);
    for (let i = 0; i < source.length; i++) {
      one[0] = source[i];
      assertSame(one[0], made[i]);
    }
    assertEquals(source.length * T.BYTES_PER_ELEMENT, made.buffer.byteLength);
    assertEquals([...made], [...T.from(source)]);
  }
}

function all() {
  check([]);
  check(values);
  check(smis);
  check([1, , 3]);
  check([0.5, , 1.5]);
  check(Array(5));
  check(values.concat([, ]));
  check(Array.from({length: 1000}, (_, i) => i * 1e6 + 0.25));
  check(Array.from({length: 1000}, (_, i) => i));
  check([1, 2, 'three', '4', null, undefined, true]);
  check([[], [5], {valueOf() { return 6; }}]);
  check([undefined, 1]);
  for (const T of [BigInt64Array, BigUint64Array]) {
    assertThrows(() => make(T, [1, 2]), TypeError);
    assertThrows(() => make(T, [0.5]), TypeError);
    assertThrows(() => make(T, [, ]), TypeError);
    assertEquals([1n, 2n], [...make(T, [1n, 2n])]);
    assertEquals(0, make(T, []).length);
  }
}
%PrepareFunctionForOptimization(make);
all();
all();
%OptimizeFunctionOnNextCall(make);
all();

(function TestLengthChanges() {
  // Capacity isn't length.
  const a = [];
  for (let i = 0; i < 40; i++) a.push(i);
  a.length = 30;
  assertEquals(a, [...make(Int32Array, a)]);
  a.pop();
  assertEquals(a, [...make(Float64Array, a)]);
})();

(function TestSubclass() {
  class Sub extends Uint8Array {}
  assertTrue(make(Sub, [1, 2]) instanceof Sub);
  assertEquals([1, 2], [...make(Sub, [1, 2])]);
})();

(function TestPrototypeGetterChangesTheArray() {
  // The constructor asks new.target for its prototype when it has already seen
  // the length of the array.
  const changes = [
    a => { a.length = 1; },
    a => { a.length = 0; },
    a => { a.length = 0; gc(); },
    a => { a.length = 0; a.push(1.5, 2.5); },
    a => { a.push(5, 6); },
    a => { a.shift(); },
    a => { a[0] = 0.5; },
    a => { a[1] = 'x'; },
    a => { a[1] = {valueOf() { return 77; }}; },
    a => { delete a[0]; },
    a => { a[10000000] = 1; },
    a => { Object.freeze(a); },
    a => { a.__proto__ = [7, 8, 9, 10]; a.length = 1; },
  ];
  const sources = [
    [1, 2, 3], [1.5, 2.5, 3.5], [1, , 3], Array.from({length: 1000}, (_, i) => i),
    Array.from({length: 1000}, (_, i) => i / 2)
  ];
  for (const T of types) {
    for (const source of sources) {
      for (const change of changes) {
        const array = source.slice();
        let changed = 0;
        const newTarget = new Proxy(T, {
          get(target, key, receiver) {
            if (key === 'prototype' && changed++ == 0) change(array);
            return Reflect.get(target, key, receiver);
          }
        });
        const made = Reflect.construct(T, [array], newTarget);
        assertEquals(1, changed);
        assertEquals(source.length, made.length);
        const one = new T(1);
        for (let i = 0; i < source.length; i++) {
          one[0] = array[i];
          assertSame(one[0], made[i]);
        }
      }
    }
  }
})();

(function TestHolesOfThePrototype() {
  Array.prototype[1] = 7;
  assertEquals([1, 7, 3], [...make(Uint8Array, [1, , 3])]);
  assertEquals([0.5, 7, 3], [...make(Float64Array, [0.5, , 3])]);
  delete Array.prototype[1];
})();

(function TestOwnIterator() {
  const a = [1, 2, 3];
  a[Symbol.iterator] = function*() { yield 9; yield 8; };
  assertEquals([9, 8], [...make(Uint8Array, a)]);
  assertEquals([1, 2], [...make(Uint8Array, [1, 2])]);
  a[Symbol.iterator] = undefined;
  assertEquals([1, 2, 3], [...make(Uint8Array, a)]);
  a[Symbol.iterator] = 5;
  assertThrows(() => make(Uint8Array, a), TypeError);
})();

(function TestChangedIteration() {
  const values = Array.prototype[Symbol.iterator];
  const prototype = Object.getPrototypeOf([][Symbol.iterator]());
  const next = prototype.next;
  let calls = 0;
  prototype.next = function() { calls++; return next.call(this); };
  assertEquals(3, make(Uint8Array, [1, 2, 3]).length);
  assertEquals(4, calls);
  prototype.next = next;
  Array.prototype[Symbol.iterator] = function*() { yield 42; };
  assertEquals(1, make(Uint8Array, [1, 2, 3]).length);
  assertEquals(42, make(Uint8Array, [0.5])[0]);
  Array.prototype[Symbol.iterator] = values;
  assertEquals(3, make(Uint8Array, [1, 2, 3]).length);
})();
