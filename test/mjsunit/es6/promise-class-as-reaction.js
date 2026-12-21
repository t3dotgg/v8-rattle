// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// A class can't be called without new. The reaction of a promise is no
// exception.

let constructed = 0;
class Base {
  constructor() { constructed++; }
}
class Derived extends Base {
  constructor() { super(); constructed++; }
}

for (const C of [Base, Derived]) {
  for (const react
           of [() => Promise.resolve(1).then(C),
               () => Promise.reject(1).then(undefined, C),
               () => Promise.reject(1).catch(C),
               () => Promise.resolve(1).finally(C),
               () => (class extends Promise {}).resolve(1).then(C),
               () => Promise.resolve({then: C}),
               async () => await {then: C}]) {
    let error;
    react().then(assertUnreachable, e => error = e);
    %PerformMicrotaskCheckpoint();
    assertInstanceof(error, TypeError);
    assertEquals(
        `Class constructor ${C.name} cannot be invoked without 'new'`,
        error.message);
  }
}
assertEquals(0, constructed);
