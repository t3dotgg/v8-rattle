// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Load elimination knows the maps of objects behind merges and takes objects
// with different maps for different objects. These functions change the maps
// of their objects at bad moments, or get the same object twice.

function optimize(f, ...calls) {
  %PrepareFunctionForOptimization(f);
  for (let i = 0; i < 3; ++i) {
    for (const call of calls) call();
  }
  %OptimizeFunctionOnNextCall(f);
  for (const call of calls) call();
}

class A {
  constructor(x) { this.x = x; }
}
class B {
  constructor(x) { this.first = 0; this.x = x; }
}
class C {
  constructor(x) { this.first = 0; this.second = 0; this.x = x; }
}

(function TestObjectChangesBetweenPolymorphicAccesses() {
  function f(o, p, change) {
    let sum = o.x;
    if (change) p.added = 100;
    sum += o.x;
    if (o.added !== undefined) sum += o.added;
    return sum;
  }
  const spare = new C(0);
  optimize(f, () => assertEquals(2, f(new A(1), spare, false)),
           () => assertEquals(4, f(new B(2), spare, false)),
           () => assertEquals(6, f(new B(3), new A(0), true)),
           () => assertEquals(6, f(new A(3), new B(0), true)));
  for (const o of [new A(1), new B(1), new C(1)]) {
    assertEquals(102, f(o, o, true));
    assertEquals(102, f(o, o, true));
    assertEquals(102, f(o, new A(0), true));
  }
})();

(function TestStoreToTheSameObject() {
  function f(a, b, value) {
    const before = a.x;
    b.x = value;
    return a.x - before;
  }
  optimize(f, () => assertEquals(0, f(new A(1), new B(2), 5)));
  const a = new A(1), b = new B(1), c = new C(1);
  assertEquals(4, f(a, a, 5));
  assertEquals(4, f(b, b, 5));
  assertEquals(0, f(a, b, 6));
  assertEquals(4, f(c, c, 5));

  // Both can have both maps.
  optimize(f, () => assertEquals(0, f(new A(1), new B(2), 5)),
           () => assertEquals(0, f(new B(1), new A(2), 5)));
  assertEquals(1, f(a, a, 6));
  assertEquals(-3, f(b, b, 3));
})();

(function TestSetsOfMapsThatOverlap() {
  // All have {x} at the same offset, and it isn't a constant field of any, so
  // one check of two maps is enough for a load or a store.
  const makers = [() => ({x: 1}), () => ({x: 1, y: 0}), () => ({x: 1, z: 0})];
  for (const make of makers) make().x = 2;
  let count = 0;
  // The compiler sorts maps in the order in which it sees them, {first} makes
  // that any order.
  for (const [p, q, r] of [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0],
                           [2, 0, 1], [2, 1, 0]]) {
    for (const first of makers) {
      const [makeP, makeQ, makeR] = [makers[p], makers[q], makers[r]];
      const f = new Function('a', 'b', 'first', 'value', `
          // Function ${++count}, with feedback of its own.
          const before = first.x - first.x + a.x;
          b.x = value;
          return a.x - before;`);
      optimize(f, () => assertEquals(0, f(makeP(), makeQ(), first(), 5)),
               () => assertEquals(0, f(makeQ(), makeR(), first(), 5)));
      const o = makeQ();
      assertEquals(4, f(o, o, first(), 5));
      assertEquals(0, f(o, makeQ(), first(), 6));
    }
  }
})();

(function TestThreeShapes() {
  function f(o, p) {
    const x = o.x;
    p.x = x + 1;
    return o.x * 10 + p.x;
  }
  optimize(f, () => assertEquals(12, f(new A(1), new C(0))),
           () => assertEquals(23, f(new B(2), new C(0))),
           () => assertEquals(34, f(new C(3), new C(0))));
  for (const o of [new A(1), new B(1), new C(1), {x: 1}]) {
    assertEquals(22, f(o, o));
    assertEquals(33, f(o, o));
  }
})();

(function TestPhiOfTwoShapes() {
  function f(a, b, which, grow) {
    const o = which ? a : b;
    if (grow) a.added = 1;
    return o.x + o.x * 10 + (o.added === undefined ? 0 : 100);
  }
  optimize(f, () => assertEquals(11, f(new A(1), new B(2), true, false)),
           () => assertEquals(22, f(new A(1), new B(2), false, false)));
  assertEquals(111, f(new A(1), new B(2), true, true));
  assertEquals(22, f(new A(1), new B(2), false, true));
  const same = new A(3);
  assertEquals(133, f(same, same, false, true));
})();

(function TestLoopThatChangesAnObject() {
  function f(o, p, n, at) {
    let sum = 0;
    for (let i = 0; i < n; ++i) {
      sum += o.x;
      if (i === at) p.added = 1000;
      if (i > at) sum += o.added === undefined ? 0 : o.added;
      sum += o.x;
    }
    return sum;
  }
  optimize(f, () => assertEquals(40, f(new A(1), new C(0), 20, 30)),
           () => assertEquals(80, f(new B(2), new C(0), 20, 30)),
           () => assertEquals(40, f(new A(1), new C(0), 20, 15)));
  for (const o of [new A(1), new B(1), new C(1)]) {
    assertEquals(4040, f(o, o, 20, 15));
  }
})();

(function TestTwoNamesOfAnArray() {
  function f(a, b, value) {
    const before = a[0];
    b[0] = value;
    return [before, a[0], a.length];
  }
  optimize(f, () => assertEquals([1, 1, 2], f([1, 2], [1.5, 2.5], 3.5)),
           () => assertEquals(['a', 'a', 1], f(['a'], [1.5, 2.5], 3.5)));
  for (const make of [() => [1, 2], () => [1.5, 2], () => ['a', 2],
                      () => [, 2], () => [, 2.5]]) {
    for (const value of [7, 7.5, 'b', undefined, -0]) {
      const a = make(), first = a[0];
      assertEquals([first, value, 2], f(a, a, value));
      assertEquals([value, value, 2], f(a, a, value));
    }
  }
})();

(function TestElementsChangeTheirKindInALoop() {
  function f(a, b, values) {
    let sum = '';
    for (let i = 0; i < values.length; ++i) {
      sum += a[1];
      b[1] = values[i];
      sum += a[1] + ';';
    }
    return sum;
  }
  const other = () => [0.5, 1.5, 2.5];
  optimize(f, () => assertEquals('11;11;', f([0, 1], other(), [2, 3])),
           () => assertEquals('1.51.5;1.51.5;', f(other(), [0, 1], [2, 3])),
           () => assertEquals('xx;xx;', f(['', 'x'], other(), [2, 3.5])));
  for (const make of [() => [0, 1], () => [0, 1, 2.5], () => [0, 1, 'x']]) {
    const a = make();
    assertEquals('12;23.5;3.5s;s-1;', f(a, a, [2, 3.5, 's', -1]));
    assertEquals('-1x;xundefined;undefined4;', f(a, a, ['x', undefined, 4]));
  }
})();

(function TestMatrixWithSharedRows() {
  function multiply(a, b, n) {
    const m = [];
    for (let i = 0; i < n; ++i) {
      const row = m[i] = [];
      const from = a[i];
      for (let j = 0; j < n; ++j) {
        let sum = 0;
        for (let k = 0; k < n; ++k) sum += from[k] * b[k][j];
        row[j] = sum;
      }
    }
    return m;
  }
  function multiplyInPlace(a, b, n) {
    for (let i = 0; i < n; ++i) {
      for (let j = 0; j < n; ++j) {
        let sum = 0.5;
        for (let k = 0; k < n; ++k) sum += a[i][k] * b[k][j];
        a[i][j] = sum;
      }
    }
    return a;
  }
  const d = () => [[1.5, 2], [3, 4.5]], s = () => [[1, 2], [3, 4]];
  optimize(multiply,
           () => assertEquals([[8.25, 12], [18, 26.25]], multiply(d(), d(), 2)),
           () => assertEquals([[7, 10], [15, 22]], multiply(s(), s(), 2)));
  assertEquals([[7.5, 11], [16.5, 24]], multiply(d(), s(), 2));
  assertEquals([[NaN, NaN], [NaN, NaN]], multiply([['a', 1], [1, {}]], s(), 2));

  const plain = (a, b, n) => {
    const sums = a.map(row => [...row]);
    const at = (m, i, j) => m === a ? sums[i][j] : m[i][j];
    for (let i = 0; i < n; ++i) {
      for (let j = 0; j < n; ++j) {
        let sum = 0.5;
        for (let k = 0; k < n; ++k) sum += sums[i][k] * at(b, k, j);
        sums[i][j] = sum;
      }
    }
    return sums;
  };
  const check = (a, b) => {
    const expected = plain(a, b, 2);
    assertEquals(expected, multiplyInPlace(a, b, 2));
  };
  optimize(multiplyInPlace, () => check(d(), s()), () => check(s(), d()));
  for (const make of [d, s]) {
    const m = make();
    check(m, m);
  }
})();

(function TestStringsThatBecomeThin() {
  function f(x, key, object) {
    const before = x.length;
    // Puts {key} into the table of strings, which can change the map of {x}.
    const value = object[key];
    return [before, x.length, x[1], value];
  }
  const long = (end) => 'aNameThatIsLong' + end;
  const object = {aNameThatIsLongEnough: 1};
  optimize(f, () => assertEquals([21, 21, 'N', 1],
                                 f(long('Enough'), long('Enough'), object)),
           () => assertEquals([2, 2, 'b', 1],
                              f(['a', 'b'], long('Enough'), object)));
  const same = long('Enough');
  assertEquals([21, 21, 'N', 1], f(same, same, object));
  assertEquals([21, 21, 'N', 1], f(same, same, object));
})();

(function TestDeprecatedMaps() {
  function Point(x, y) { this.x = x; this.y = y; }
  function f(p, q, value) {
    const sum = [p.x, q.y];
    q.y = value;
    sum.push(p.y);
    p.x = value;
    sum.push(q.x);
    return sum;
  }
  function train() {
    const p = new Point(1, 4), q = new Point(5, 2);
    q.z = 0;
    optimize(f, () => assertEquals([1, 2, 4, 5],
                                   f(new Point(1, 4), new Point(5, 2), 7)),
             () => assertEquals([7, 7, 4, 5], (p.x = q.y = 7, f(p, q, 7))));
  }
  const old = [new Point(1, 2), new Point(3, 4), new Point(5, 6)];
  train();
  // The fields become doubles, and then anything.
  const doubles = new Point(1.5, 2.5);
  assertEquals([1, 2, 7.5, 7.5], f(old[0], old[0], 7.5));
  assertEquals([3, 2.5, 4, 1.5], f(old[1], doubles, 8.5));
  assertEquals([1.5, 6, 8.5, 5], f(doubles, old[2], 9.5));
  train();
  const strings = new Point('a', 'b');
  assertEquals(['a', 'b', 'c', 'c'], f(strings, strings, 'c'));
  assertEquals([7.5, 7.5, 1, 1], f(old[0], old[0], 1));
  assertEquals([8.5, 'c', 4, 'c'], f(old[1], strings, 2));
})();
