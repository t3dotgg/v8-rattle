// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// x.concat(y) with arrays of all fast kinds and many lengths.

const object = {}, symbol = Symbol();
const makers = [
  n => Array.from({length: n}, (_, i) => i - 3),
  n => Array.from({length: n}, (_, i) => i * 0.5 - 1),
  n => Array.from({length: n}, (_, i) => [NaN, -0, 2 ** 40, -Infinity, 0.1][i % 5]),
  n => Array.from({length: n}, (_, i) => [object, 'x' + i, i, symbol, undefined, null, 1n][i % 7]),
  n => { const a = Array(n); for (let i = 0; i < n; i += 2) a[i] = i; return a; },
  n => { const a = Array(n); for (let i = 1; i < n; i += 2) a[i] = i / 4; return a; },
  n => { const a = Array(n); for (let i = 1; i < n; i += 3) a[i] = 'y' + i; return a; },
  n => { const a = []; for (let i = 0; i < n; i++) a.push(i); a.pop(); return a; },
  n => { const a = []; for (let i = 0; i < n; i++) a.push(i + 0.5); a.pop(); return a; },
];
const lengths = [0, 1, 2, 3, 7, 16, 17, 49, 50, 51, 99, 100, 101, 150];

function concat(x, y) { return x.concat(y); }

function check(x, y) {
  const before = [x.length, y.length];
  const result = concat(x, y);
  assertEquals(before, [x.length, y.length]);
  assertSame(Array.prototype, Object.getPrototypeOf(result));
  assertEquals(x.length + y.length, result.length);
  let right = result !== x && result !== y;
  for (let i = 0; i < x.length; i++) {
    right &&= i in x == i in result && Object.is(x[i], result[i]);
  }
  for (let i = 0; i < y.length; i++) {
    const to = x.length + i;
    right &&= i in y == to in result && Object.is(y[i], result[to]);
  }
  assertTrue(right);
  assertFalse(result.length in result);
  return result;
}

function all() {
  for (const one of makers) {
    for (const two of makers) {
      for (const n of lengths) {
        const x = one(n);
        for (const m of lengths) {
          const result = check(x, two(m));
          // The result has its own elements.
          result[0] = 'changed';
          result.push(object);
          if (n) assertFalse(x[0] === 'changed');
        }
      }
    }
  }
}
%PrepareFunctionForOptimization(concat);
all();
%OptimizeFunctionOnNextCall(concat);
all();
gc();

(function TestItself() {
  const a = [1, 2, 3], b = [0.5, , 1.5], c = ['a', {}];
  assertEquals([1, 2, 3, 1, 2, 3], a.concat(a));
  assertEquals([0.5, , 1.5, 0.5, , 1.5], b.concat(b));
  assertEquals([...c, ...c], c.concat(c));
})();

(function TestLiterals() {
  for (let i = 0; i < 3; i++) {
    const a = [1, 2, 3], b = ['x', 'y'];
    const c = a.concat(b);
    c[0] = 9;
    c[3] = 'z';
    assertEquals([1, 2, 3], a);
    assertEquals(['x', 'y'], b);
    assertEquals([9, 2, 3, 'z', 'y'], c);
  }
})();

(function TestGarbageCollections() {
  // Old arrays, young elements, and a collection now and then.
  const old = [{a: 1}, {a: 2}];
  gc(); gc();
  let last = [];
  for (let i = 0; i < 20000; i++) {
    const c = old.concat([{a: i}]);
    if (i % 5000 == 0) gc({type: 'minor'});
    assertSame(i, c[2].a);
    if (i % 100 == 0) last = last.concat([c]);
  }
  gc();
  assertEquals(200, last.length);
  last.forEach((c, i) => assertSame(i * 100, c[2].a));
})();

(function TestOthers() {
  assertEquals([1, 2, 3], [1].concat(2, 3));
  assertEquals([1, 2, 3], [1].concat([2], [3]));
  assertEquals([1, 'ab'], [1].concat('ab'));
  assertEquals([1, {length: 1}], [1].concat({length: 1}));
  assertEquals([1, new Uint8Array(2)], [1].concat(new Uint8Array(2)));
  const proxy = new Proxy([5, 6], {});
  assertEquals([1, 5, 6], [1].concat(proxy));
  const sparse = [1];
  sparse[1e6] = 2;
  assertEquals(1e6 + 3, [0, 0].concat(sparse).length);
  assertEquals([1, 2, 3, 4], Object.freeze([1, 2]).concat(Object.seal([3, 4])));
  class Sub extends Array {}
  assertTrue(Sub.of(1).concat([2]) instanceof Sub);
  assertFalse([1].concat(Sub.of(2)) instanceof Sub);
  assertEquals([1, 2], [1].concat(Sub.of(2)));
  assertThrows(() => Array.prototype.concat.call(null, [1]), TypeError);
  const boxed = Array.prototype.concat.call(5, [1]);
  assertEquals(2, boxed.length);
  assertEquals(1, boxed[1]);
})();

(function TestHolesOfThePrototype() {
  const a = [1, , 3], b = [, 'x'];
  assertEquals([1, , 3, , 'x'], a.concat(b));
  Array.prototype[1] = 'inherited';
  const c = a.concat([4, , 6]);
  assertTrue(c.hasOwnProperty(1) && c.hasOwnProperty(4));
  assertEquals([1, 'inherited', 3, 4, 'inherited', 6], c);
  delete Array.prototype[1];
})();

(function TestSpreadable() {
  const a = [1], b = [2, 3];
  b[Symbol.isConcatSpreadable] = false;
  const c = concat(a, b);
  assertEquals(2, c.length);
  assertSame(b, c[1]);
  assertEquals([b, 1], concat(b, a));
  const like = {length: 2, 0: 'x', 1: 'y', [Symbol.isConcatSpreadable]: true};
  assertEquals([1, 'x', 'y'], concat(a, like));
})();

(function TestSpecies() {
  const a = [1];
  a.constructor = {[Symbol.species]: function(n) { return {n}; }};
  const c = concat(a, [2, 3]);
  assertFalse(Array.isArray(c));
  assertEquals(0, c.n);
  assertEquals(3, c.length);
  assertEquals(3, c[2]);
})();
