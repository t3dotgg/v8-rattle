// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan

// Optimized code doesn't store registers in the generator that are dead when it
// suspends.

(function TestValuesAfterResume() {
  function* gen(n, p) {
    let sum = 0;
    for (let i = 0; i < n; i++) {
      const a = {v: i}, b = a.v * 2, c = b + p, d = [a, b, c];
      yield d[2];
      // a, b and c are dead, d isn't.
      sum += d.length;
      if (i % 3 === 1) {
        const e = d[1] + 1, f = e * 2;
        const got = yield f;
        // d is dead.
        sum += got + e;
        for (let k = 0; k < 2; k++) {
          const g = k + e, h = g * 2;
          sum += yield h;
        }
      }
      p++;
    }
    return sum;
  }
  function run(n) {
    const g = gen(n, 10), out = [];
    for (let send = 0;; send++) {
      const {value, done} = g.next(send);
      out.push(value);
      if (done) return out;
    }
  }
  %PrepareFunctionForOptimization(gen);
  const expected = run(20);
  run(20);
  %OptimizeFunctionOnNextCall(gen);
  assertEquals(expected, run(20));
  assertEquals(expected, run(20));
  // From the interpreter to optimized code in the middle, and back.
  const g = gen(20, 10), out = [];
  for (let send = 0;; send++) {
    if (send % 7 === 3) {
      %PrepareFunctionForOptimization(gen);
      %OptimizeFunctionOnNextCall(gen);
    }
    if (send % 7 === 6) %DeoptimizeFunction(gen);
    const {value, done} = g.next(send);
    out.push(value);
    if (done) break;
  }
  assertEquals(expected, out);
})();

(function TestAsyncFunction() {
  async function f(n) {
    let sum = 0;
    for (let i = 0; i < n; i++) {
      const a = i + 1, b = a * 2, c = {a, b};
      const x = await c;
      const y = x.a + x.b;
      const z = await y;
      sum += z + i;
    }
    return sum;
  }
  %PrepareFunctionForOptimization(f);
  let done = 0;
  for (let i = 0; i < 3; i++) f(10).then(v => { assertEquals(210, v); done++; });
  %PerformMicrotaskCheckpoint();
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < 3; i++) f(10).then(v => { assertEquals(210, v); done++; });
  %PerformMicrotaskCheckpoint();
  assertEquals(6, done);
})();

(function TestDebuggerScope() {
  // The debugger can look at a suspended generator. What is dead has no value
  // there that a program could see.
  function* gen(a) {
    let x = {big: a}, y = a + 1;
    yield x.big + y;
    x = y;
    yield y;
    y = 0;
    yield 0;
  }
  function localsOf(g) {
    const scope = %GetGeneratorScopeDetails(g, 0)[1];
    const values = [];
    for (const name of ['a', 'x', 'y']) {
      let value;
      try {
        value = scope[name];
      } catch (e) {
        assertInstanceof(e, ReferenceError);
        continue;
      }
      // Reading and comparing must not find any of V8's internal values.
      assertTrue(['undefined', 'number', 'object'].includes(typeof value));
      values.push(`${name}: ${JSON.stringify(value)}`);
    }
    return values;
  }
  function run() {
    const g = gen(7);
    for (let i = 0; i < 3; i++) {
      g.next();
      assertTrue(localsOf(g).includes('a: 7'));
    }
  }
  %PrepareFunctionForOptimization(gen);
  run();
  run();
  %OptimizeFunctionOnNextCall(gen);
  run();
  run();
})();
