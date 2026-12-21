// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// A generator that throws is closed, whoever resumes it, and the exception goes
// to the handler of the function that resumed it.

let log = [];
let during = () => {};

function* gen(n, end) {
  try {
    for (let i = 0; i < n; i++) yield i;
    during();
  } finally {
    log.push('finally');
  }
  if (end) throw end;
  return 'end';
}

function assertClosed(g) {
  assertEquals({value: undefined, done: true}, g.next());
  assertEquals({value: 1, done: true}, g.return(1));
}

function sum(g) {
  let s = 0;
  for (;;) {
    const {value, done} = g.next();
    if (done) return s + value;
    s += value;
  }
}

function sumInTry(g) {
  let s = 0;
  try {
    for (;;) {
      const {value, done} = g.next();
      if (done) return s + value;
      s += value;
    }
  } catch (e) {
    return [e, s];
  }
}

function sumInFinally(g) {
  let s = 0;
  try {
    s = g.next().value;
    s += g.next().value;
    s += g.next().value;
  } finally {
    log.push(s);
  }
  return s;
}

function sumOf(g) {
  let s = 0;
  for (const x of g) s += x;
  return s;
}

function sumOfInTry(g) {
  let s = 0;
  try {
    for (const x of g) s += x;
  } catch (e) {
    return [e, s];
  }
  return s;
}

function callsInTry(f, g) {
  try {
    return sum(g);
  } catch (e) {
    return ['outer', e];
  }
}

const functions = [sum, sumInTry, sumInFinally, sumOf, sumOfInTry];

function check(f, before) {
  const e = new Error('from a generator');
  const inTry = f === sumInTry || f === sumOfInTry;
  const n = f === sumInFinally ? 2 : 3;
  const s = f === sumInFinally ? 1 : 3;

  // It returns.
  before();
  let g = gen(3);
  log = [];
  if (f === sumInFinally) {
    assertEquals(3, f(g));
    assertEquals([3], log);
    g.return();
  } else {
    assertEquals(f === sum || f === sumInTry ? '3end' : 3, f(g));
    assertEquals(['finally'], log);
  }
  assertClosed(g);

  // It throws.
  before();
  g = gen(n, e);
  log = [];
  if (inTry) {
    const [caught, sum_before] = f(g);
    assertSame(e, caught);
    assertEquals(s, sum_before);
  } else {
    let caught;
    try {
      f(g);
    } catch (x) {
      caught = x;
    }
    assertSame(e, caught);
  }
  assertEquals(f === sumInFinally ? ['finally', 1] : ['finally'], log);
  assertClosed(g);
}

function warmUp(f, throwing) {
  %ClearFunctionFeedback(f);
  %PrepareFunctionForOptimization(f);
  if (throwing) {
    check(f, () => {});
    check(f, () => {});
  } else {
    // The exception handler of f was never used.
    f(gen(3));
    f(gen(3));
  }
}

%PrepareFunctionForOptimization(gen);
for (const throwing of [true, false]) {
  for (const f of functions) {
    for (const deopt of [false, true]) {
      warmUp(f, throwing);
      // With deopt, f is deoptimized while the generator runs.
      during = deopt ? () => %DeoptimizeFunction(f) : () => {};
      check(f, () => {
        %PrepareFunctionForOptimization(f);
        %OptimizeFunctionOnNextCall(f);
      });
      during = () => {};
    }
  }
}

// The exception goes from an inlined function to the handler of its caller.
for (const throwing of [true, false]) {
  for (const deopt of [false, true]) {
    %ClearFunctionFeedback(sum);
    %ClearFunctionFeedback(callsInTry);
    %PrepareFunctionForOptimization(sum);
    %PrepareFunctionForOptimization(callsInTry);
    const e = new Error('from a generator');
    for (let i = 0; i < 3; i++) {
      assertEquals('3end', callsInTry(sum, gen(3)));
      if (throwing) assertEquals(['outer', e], callsInTry(sum, gen(3, e)));
    }
    %OptimizeFunctionOnNextCall(callsInTry);
    assertEquals('3end', callsInTry(sum, gen(3)));
    during = deopt ? () => %DeoptimizeFunction(callsInTry) : () => {};
    const g = gen(3, e);
    const [where, caught] = callsInTry(sum, g);
    during = () => {};
    assertEquals('outer', where);
    assertSame(e, caught);
    assertClosed(g);
  }
}

// A generator that resumes another one, and is closed by its exception, too.
(function() {
  function* outer(inner) {
    let s = 0;
    for (;;) {
      const {value, done} = inner.next();
      if (done) return s;
      s += value;
      yield s;
    }
  }
  %PrepareFunctionForOptimization(outer);
  for (let i = 0; i < 3; i++) {
    assertEquals([0, 1, 3], [...outer(gen(3))]);
    assertThrows(() => [...outer(gen(3, new Error('inner')))], Error, 'inner');
  }
  %OptimizeFunctionOnNextCall(outer);
  assertEquals([0, 1, 3], [...outer(gen(3))]);
  const inner = gen(2, new Error('inner'));
  const g = outer(inner);
  assertEquals({value: 0, done: false}, g.next());
  assertEquals({value: 1, done: false}, g.next());
  assertThrows(() => g.next(), Error, 'inner');
  assertClosed(g);
  assertClosed(inner);
})();

// The stack of an error shows the call of next.
(function() {
  function* thrower() {
    yield 1;
    throw new Error('stack');
  }
  function resume(g) {
    return g.next();
  }
  function frames() {
    const g = thrower();
    resume(g);
    try {
      resume(g);
    } catch (e) {
      // Optimized code doesn't know the receiver of next.
      return e.stack.split('\n').slice(1, 5).map(
          x => x.trim().split(' ')[1].replace('thrower.next', 'next'));
    }
  }
  %PrepareFunctionForOptimization(resume);
  const expected = frames();
  frames();
  assertEquals(['thrower', 'next', 'resume', 'frames'], expected);
  %OptimizeFunctionOnNextCall(resume);
  assertEquals(expected, frames());
})();
