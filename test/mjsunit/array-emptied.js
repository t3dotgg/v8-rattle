// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Queues and stacks that get empty again and again, with elements of all kinds.

const values = [
  i => i, i => i + 0.5, i => ({i}), i => i % 3 ? i : i + 0.25,
  i => i % 2 ? 'x' + i : i, i => undefined
];

function check(actual, expected) {
  assertEquals(expected.length, actual.length);
  for (let i = 0; i < expected.length; i++) assertSame(expected[i], actual[i]);
  assertFalse(expected.length in actual);
  assertSame(undefined, actual[expected.length]);
}

function run(make, push, take, takeFromModel) {
  for (let most = 1; most < 50; most += most < 4 ? 1 : 7) {
    const array = [];
    let model = [];
    for (let round = 0; round < 6; round++) {
      for (let i = 0; i < most; i++) {
        const value = make(round * 100 + i);
        push(array, value);
        model = [...model, value];
      }
      check(array, model);
      while (model.length) {
        assertSame(takeFromModel(model), take(array));
        model = takeFromModel === first ? model.slice(1) : model.slice(0, -1);
        check(array, model);
      }
      assertSame(undefined, take(array));
      check(array, []);
    }
  }
}
const first = model => model[0], last = model => model[model.length - 1];

for (const make of values) {
  run(make, (a, x) => a.push(x), a => a.shift(), first);
  run(make, (a, x) => a.push(x), a => a.pop(), last);
  run(make, (a, x) => a[a.length] = x, a => a.shift(), first);
  run(make, (a, x) => a[a.length] = x, a => a.pop(), last);
}

// The array still shows what its prototype has behind its end.
(function() {
  const array = [];
  array.push(1);
  assertEquals(1, array.pop());
  array.push(2);
  assertEquals(2, array.shift());
  Array.prototype[0] = 'from the prototype';
  assertEquals('from the prototype', array[0]);
  assertFalse(array.hasOwnProperty(0));
  array.push(3);
  assertEquals(3, array.pop());
  assertEquals('from the prototype', array[0]);
  delete Array.prototype[0];
  assertEquals(undefined, array[0]);
})();

// Arrays that can't change.
(function() {
  const frozen = Object.freeze([1]);
  assertThrows(() => frozen.pop(), TypeError);
  assertThrows(() => frozen.shift(), TypeError);
  const fixed = Object.defineProperty([1], 'length', {writable: false});
  assertThrows(() => fixed.pop(), TypeError);
  assertThrows(() => fixed.shift(), TypeError);
  assertEquals(1, fixed.length);
})();
