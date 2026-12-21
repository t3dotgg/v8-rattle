// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --max-inlined-bytecode-size=1

// Calls whose target is one of a few known functions, where no target can be
// inlined.

function check(f, args, expected) {
  %PrepareFunctionForOptimization(f);
  for (let i = 0; i < 2; i++) {
    args.forEach((it, k) => assertEquals(expected[k], f(...it)));
  }
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < 2; i++) {
    args.forEach((it, k) => assertEquals(expected[k], f(...it)));
  }
}

// Methods with fewer, as many and more parameters than arguments.
const classes = [
  class A {
    m() { return ['A', this.x, arguments.length]; }
    get g() { return ['A', this.x]; }
  },
  class B {
    m(a, b) { return ['B', this.x, a, b, arguments.length]; }
    get g() { return ['B', this.x]; }
  },
  class C {
    m(a, b, c, d) { return ['C', this.x, a, b, c, d]; }
    get g() { return ['C', this.x]; }
  },
  class D {
    m(...rest) { return ['D', this.x, rest]; }
    get g() { return ['D', this.x]; }
  },
];
const results = [
  ['A', 0, 2], ['B', 1, 5, 6, 2], ['C', 2, 5, 6, undefined, undefined],
  ['D', 3, [5, 6]]
];
for (let n = 1; n <= 4; n++) {
  const objects = classes.slice(0, n).map((C, x) => {
    const o = new C();
    o.x = x;
    return [o];
  });
  const method = eval('(function (o) { return o.m(5, 6); })');
  check(method, objects, results);
  const inLoop = eval(`(function (o) {
    let last;
    for (let i = 0; i < 3; i++) last = o.m(5, 6);
    return last;
  })`);
  check(inLoop, objects, results);
  const getter = eval('(function (o) { return o.g; })');
  check(getter, objects, [['A', 0], ['B', 1], ['C', 2], ['D', 3]]);
  // Another map comes only now.
  const late = {x: 7, m(a) { return ['late', this.x, a]; }};
  assertEquals(['late', 7, 5], method(late));
  assertEquals(results[0], method(objects[0][0]));
}

// One of a few functions by a condition. Sloppy functions convert the receiver.
function sloppy(a) { return [typeof this, this === globalThis, a]; }
function strict(a, b) { 'use strict'; return [typeof this, a, b]; }
function thrower(a) { throw new Error('thrown ' + a); }
class Base { constructor(a) { this.a = a; this.t = new.target.name; } }
class Derived extends Base { constructor(a, b) { super(b); this.b = a; } }
function Plain(a) { if (a === 2) return {plain: 2}; this.p = a; }

check(k => (k ? sloppy : strict)(1, 2), [[0], [1]],
      [['undefined', 1, 2], ['object', true, 1]]);
check((k, r) => (k ? sloppy : strict).call(r, 1), [[0, 3], [1, 3], [1, null]],
      [['number', 1, undefined], ['object', false, 1], ['object', true, 1]]);
check((k) => {
  try {
    return (k === 0 ? strict : k === 1 ? thrower : sloppy)(k);
  } catch (e) {
    return e.message;
  } finally {
    k = 9;
  }
}, [[0], [1], [2]],
      [['undefined', 0, undefined], 'thrown 1', ['object', true, 2]]);
check((k) => {
  const o = new (k === 0 ? Base : k === 1 ? Derived : Plain)(k, 5);
  return [o.a, o.b, o.t, o.p, o.plain];
}, [[0], [1], [2], [3]], [
  [0, undefined, 'Base', undefined, undefined],
  [5, 1, 'Derived', undefined, undefined],
  [undefined, undefined, undefined, undefined, 2],
  [undefined, undefined, undefined, 3, undefined]
]);

// Receivers that aren't objects.
Number.prototype.kind = function() { return ['number', typeof this, +this]; };
String.prototype.kind = function() {
  'use strict';
  return ['string', typeof this, this.length];
};
check(v => v.kind(), [[5], ['abc'], [1.5]],
      [['number', 'object', 5], ['string', 'string', 3],
       ['number', 'object', 1.5]]);

// The code of the caller is thrown away while it waits for one of the targets.
let caller;
function deopts(a) { %DeoptimizeFunction(caller); return a + 1; }
function stays(a) { return a + 2; }
caller = function(k, a) { return [a, (k ? deopts : stays)(a), a]; };
%PrepareFunctionForOptimization(caller);
for (let i = 0; i < 2; i++) { caller(0, 1); caller(1, 1); }
%OptimizeFunctionOnNextCall(caller);
assertEquals([1, 3, 1], caller(0, 1));
assertEquals([1, 2, 1], caller(1, 1));
assertEquals([1, 3, 1], caller(0, 1));
