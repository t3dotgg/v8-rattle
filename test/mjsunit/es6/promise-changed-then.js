// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Promise.all and the like call "then" of the promise that they make of each
// value, whatever the value is. A program can see that once it changes "then".

const values = [
  ['small integer', 1], ['number', 1.5], ['string', 'a'],
  ['undefined', undefined], ['null', null], ['boolean', true],
  ['symbol', Symbol()], ['BigInt', 1n], ['object', {}], ['array', []],
  ['function', () => 1], ['promise', Promise.resolve(1)],
];
const {then} = Promise.prototype;

let calls = 0;
function count(...args) {
  calls++;
  return then.apply(this, args);
}

function run(method, value) {
  calls = 0;
  Promise[method]([value, value]);
  %PerformMicrotaskCheckpoint();
  return calls;
}

// With the original function, nobody counts.
for (const method of ['all', 'allSettled', 'any', 'race']) {
  for (const [name, value] of values) assertEquals(0, run(method, value));
}

Promise.prototype.then = count;
for (const method of ['all', 'allSettled', 'any', 'race']) {
  for (const [name, value] of values) {
    assertEquals(2, run(method, value), `${method} of ${name}`);
  }
}

// A subclass that has its own function.
Promise.prototype.then = then;
class Counting extends Promise {
  then(...args) {
    calls++;
    return super.then(...args);
  }
}
for (const method of ['all', 'allSettled', 'any', 'race']) {
  for (const [name, value] of values) {
    calls = 0;
    Counting[method]([value, value]);
    assertEquals(2, calls, `Counting.${method} of ${name}`);
    %PerformMicrotaskCheckpoint();
  }
}
