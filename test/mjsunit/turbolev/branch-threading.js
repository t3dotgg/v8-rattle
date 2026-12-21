// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan --turbolev-escape-analysis
// Flags: --turbolev-branch-threading

// A block that only merges values and then branches on one of them is jumped
// over by those predecessors that decide the branch. Everything behind it, also
// what a deopt sees, has to get the value of the path that was taken.

function optimize(f, ...args) {
  %PrepareFunctionForOptimization(f);
  f(...args);
  f(...args);
  %OptimizeFunctionOnNextCall(f);
}

(function ForOf() {
  function sum(a) {
    let s = 0;
    for (const x of a) s += x;
    return s;
  }
  optimize(sum, [1, 2, 3]);
  assertEquals(6, sum([1, 2, 3]));
  assertEquals(0, sum([]));
  assertOptimized(sum);
  assertEquals(NaN, sum([1, , 3]));
  assertEquals(6.5, sum([1, 2.5, 3]));
  assertEquals('012', sum(['1', '2']));
  assertEquals(6, sum(new Set([1, 2, 3])));
})();

(function ForOfWithDeoptInTheBody() {
  function f(a, at, log) {
    let i = 0;
    for (const x of a) {
      if (i++ == at) {
        %DeoptimizeNow();
        log.push('deopt');
      }
      log.push(x);
    }
    log.push(i);
    return log;
  }
  optimize(f, [1, 2, 3], -1, []);
  assertEquals([1, 2, 3, 3], f([1, 2, 3], -1, []));
  for (const at of [0, 1, 2]) {
    %PrepareFunctionForOptimization(f);
    %OptimizeFunctionOnNextCall(f);
    const expected = [1, 2, 3, 3];
    expected.splice(at, 0, 'deopt');
    assertEquals(expected, f([1, 2, 3], at, []));
  }
})();

(function ForOfArrayChanges() {
  function f(a, b) {
    const seen = [];
    for (const x of a) {
      seen.push(x);
      if (x == 2) b.push(9);
      if (x == 3) b.length = 0;
    }
    return seen;
  }
  optimize(f, [1, 2, 3], []);
  assertEquals([1, 2, 3], f([1, 2, 3], []));
  let a = [1, 2, 3, 4];
  assertEquals([1, 2, 3], f(a, a));
  a = [1, 2];
  assertEquals([1, 2, 9], f(a, a));
})();

(function ForOfLeavesEarly() {
  function find(a, wanted) {
    for (const x of a) if (x === wanted) return 'found ' + x;
    return 'none';
  }
  optimize(find, [1, 2, 3], 2);
  assertEquals('found 3', find([1, 2, 3], 3));
  assertEquals('none', find([1, 2, 3], 4));
  assertEquals('none', find([], 4));
  let closed = 0;
  const iterable = {
    [Symbol.iterator]() {
      let i = 0;
      return {
        next() { return {value: i++, done: i > 5}; },
        return() { closed++; return {}; }
      };
    }
  };
  assertEquals('found 3', find(iterable, 3));
  assertEquals(1, closed);
  assertEquals('none', find(iterable, 7));
  assertEquals(1, closed);
})();

(function Predicates() {
  function between(x, a, b) { return x >= a && x < b; }
  function either(x, y) { return between(x, 0, 10) || between(y, 0, 10); }
  function f(x, y) {
    let r = 0;
    if (between(x, 0, 10)) r += 1;
    if (!between(y, 0, 10)) r += 2;
    if (either(x, y)) r += 4;
    if (between(x, 0, 10) && between(y, 0, 10)) r += 8; else r += 16;
    return r;
  }
  %PrepareFunctionForOptimization(between);
  %PrepareFunctionForOptimization(either);
  %PrepareFunctionForOptimization(f);
  for (const x of [-1, 5, 10]) for (const y of [-1, 5, 10]) f(x, y);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(1 + 4 + 8, f(5, 5));
  assertEquals(1 + 2 + 4 + 16, f(5, 10));
  assertEquals(4 + 16, f(-1, 0));
  assertEquals(2 + 16, f(-1, 10));
  assertEquals(2 + 16, f(NaN, undefined));
  assertEquals(1 + 4 + 8, f('5', 9.5));
})();

(function ValuesOfBothPaths() {
  // `kind` and `value` are used behind the branch that `ok` decides.
  function f(x) {
    let ok = false, kind = 'none', value = -1;
    if (x > 10) {
      ok = true;
      kind = 'large';
      value = x * 2;
    } else if (x > 5) {
      ok = true;
      kind = 'medium';
      value = x + 0.5;
    } else if (x == 3) {
      kind = 'three';
    }
    if (ok) return kind + ' ' + value;
    return 'not ' + kind + ' ' + value;
  }
  %PrepareFunctionForOptimization(f);
  for (const x of [1, 3, 6, 11]) f(x);
  %OptimizeFunctionOnNextCall(f);
  assertEquals('large 22', f(11));
  assertEquals('medium 6.5', f(6));
  assertEquals('not three -1', f(3));
  assertEquals('not none -1', f(1));
  assertEquals('large ' + 2 ** 32, f(2 ** 31));
})();

(function InTryBlocks() {
  function check(x) {
    if (x < 0) throw 'negative';
    return x > 5;
  }
  function f(list) {
    const log = [];
    for (const x of list) {
      let state = 'start';
      try {
        const large = check(x);
        state = 'checked';
        if (large) {
          state = 'large';
          if (x > 100) throw 'too large';
        }
        log.push(state);
      } catch (e) {
        log.push(state + ' ' + e);
      } finally {
        log.push(x);
      }
    }
    return log;
  }
  %PrepareFunctionForOptimization(check);
  optimize(f, [1, 7, -1, 101]);
  assertEquals(['checked', 1, 'large', 7, 'start negative', -1,
                'large too large', 101], f([1, 7, -1, 101]));
  assertEquals(['large', 2 ** 40 / 2 ** 36], f([16]));
})();

(function LoopWithFlag() {
  function indexOf(a, x) {
    let found = false;
    let i = 0;
    while (!found && i < a.length) {
      if (a[i] === x) found = true; else i++;
    }
    return found ? i : -1;
  }
  optimize(indexOf, [1, 2, 3], 2);
  assertEquals(1, indexOf([1, 2, 3], 2));
  assertEquals(2, indexOf([1, 2, 3], 3));
  assertEquals(-1, indexOf([1, 2, 3], 4));
  assertEquals(-1, indexOf([], 4));
})();
