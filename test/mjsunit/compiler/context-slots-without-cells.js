// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Variables that closures capture and change. The slots of a context that
// optimized code allocates have no cells, so that code needs no checks for
// them, and the context goes away if its closures are inlined.

function check(f, inputs) {
  const expected = inputs.map(input => f(input));
  %PrepareFunctionForOptimization(f);
  for (let round = 0; round < 2; round++) {
    inputs.forEach((input, i) => assertEquals(expected[i], f(input)));
  }
  for (const optimize of [
           () => %OptimizeMaglevOnNextCall(f),
           () => %OptimizeFunctionOnNextCall(f)]) {
    %PrepareFunctionForOptimization(f);
    f(inputs[0]);
    optimize();
    inputs.forEach((input, i) => assertEquals(expected[i], f(input)));
  }
}

// The variable is a small integer, a double, or a string in the end.
(function TestAccumulator() {
  function sum(list) {
    let all = 0;
    list.forEach(x => { all += x; });
    return all;
  }
  check(sum, [
    [1, 2, 3], [1.5, 2.5, 3.25], [], [2 ** 30, 2 ** 30, 2 ** 30], [1, 'a', 2],
    [0, -0], [NaN], [1, , 3]
  ]);
})();

// Two variables. Objects, and undefined at first.
(function TestTwoVariables() {
  function longest(list) {
    let word, length = -1;
    list.forEach(it => {
      if (it.length > length) {
        word = it;
        length = it.length;
      }
    });
    return word;
  }
  check(longest, [['a', 'bcd', 'ef'], [], [[1, 2], 'a']]);
})();

// Functions that aren't inlined change the variables, too.
(function TestCallsChangeVariables() {
  function call(f, x) { return f(x); }
  %NeverOptimizeFunction(call);
  function counts(x) {
    let n = 0, last;
    const count = v => { n = n + v; last = v; return n; };
    count(1);
    const first = n;
    call(count, x);
    const second = n;
    n = 'text';
    call(count, x);
    return [first, second, n, last];
  }
  check(counts, [5, 1.5, 'b', undefined, 2 ** 31]);
})();

// Closures and their variables live on.
(function TestEscapingClosures() {
  function counter(start) {
    let n = start;
    const next = () => ++n;
    next();
    return {next, get: () => n, set: v => { n = v; }};
  }
  function use(start) {
    const {next, get, set} = counter(start);
    next();
    const seen = [get()];
    set(1.5);
    next();
    seen.push(get());
    set('5');
    next();
    seen.push(get());
    return seen;
  }
  check(use, [1, 0.5, -1, 2 ** 30 - 2, '7']);
})();

// The code gives up in the middle. Everybody still sees the same variable.
(function TestDeoptimize() {
  function give_up(x) {
    let n = 1, more = 2;
    const add = v => { n += v; };
    const get = () => n;
    add(1);
    const o = {n: x.value};
    add(o.n);
    more += n;
    add(1);
    return [get(), more, get];
  }
  %PrepareFunctionForOptimization(give_up);
  give_up({value: 1});
  give_up({value: 2});
  %OptimizeFunctionOnNextCall(give_up);
  give_up({value: 1});
  const [a, b, get] = give_up({other: 1, value: 0.5});
  assertEquals([3.5, 4.5, 3.5], [a, b, get()]);
  const [c, d, get2] = give_up({value: 'x'});
  assertEquals(['2x1', '22x', '2x1'], [c, d, get2()]);
})();

// A variable that isn't initialized yet.
(function TestTemporalDeadZone() {
  function dead_zone(early) {
    const get = () => value;
    const set = v => { value = v; };
    if (early === 1) get();
    if (early === 2) set(1);
    let value = 5;
    set(value + 1);
    return get();
  }
  function caught(early) {
    try {
      return dead_zone(early);
    } catch (e) {
      return e.name;
    }
  }
  check(caught, [0, 1, 2, 0]);
})();

// An arrow function initializes `this` of a derived constructor.
(function TestDerivedConstructor() {
  class Base { constructor(x) { this.x = x; } }
  function call(f) { return f(); }
  %NeverOptimizeFunction(call);
  class Derived extends Base {
    constructor(x) {
      let calls = 0;
      const init = () => { calls++; super(x); };
      call(init);
      const read = () => this.x;
      this.y = calls + read();
    }
  }
  function make(x) {
    const o = new Derived(x);
    return [o.x, o.y];
  }
  %PrepareFunctionForOptimization(Derived);
  check(make, [1, 2.5, 'a']);

  class Late extends Base {
    constructor(x) {
      const init = () => super(x);
      const read = () => this;
      if (x === 0) read();
      call(init);
      if (x === 1) call(init);
      this.z = read() === this;
    }
  }
  function late(x) {
    try {
      return new Late(x).z;
    } catch (e) {
      return e.name;
    }
  }
  %PrepareFunctionForOptimization(Late);
  check(late, [2, 0, 1, 3]);
  %OptimizeFunctionOnNextCall(Late);
  assertTrue(late(4));
  assertEquals('ReferenceError', late(0));
  assertEquals('ReferenceError', late(1));
})();

// Sloppy eval stores by name.
(function TestEval() {
  function by_name(x) {
    let n = 1;
    const add = v => { n += v; };
    add(x);
    eval('n = n * 2');
    add(1);
    return n;
  }
  check(by_name, [1, 0.25, 'a']);
})();

// What comes before the first yield and the first await.
(function TestGenerators() {
  function* numbers(list) {
    let n = 0;
    const add = v => { n += v; };
    list.forEach(add);
    const seen = n;
    yield n;
    list.forEach(add);
    yield n + seen;
  }
  function all(list) { return [...numbers(list)]; }
  %PrepareFunctionForOptimization(numbers);
  check(all, [[1, 2], [0.5], ['a']]);
  %OptimizeFunctionOnNextCall(numbers);
  assertEquals([3, 9], all([1, 2]));
})();

// In a loop that is entered from the interpreter.
(function TestOSR() {
  function loop(limit) {
    let n = 0;
    const add = v => { n += v; };
    for (let i = 0; i < 50; i++) {
      if (i === 25) %OptimizeOsr();
      add(limit);
    }
    return n;
  }
  %PrepareFunctionForOptimization(loop);
  assertEquals(100, loop(2));
  %PrepareFunctionForOptimization(loop);
  assertEquals(25, loop(0.5));
})();
