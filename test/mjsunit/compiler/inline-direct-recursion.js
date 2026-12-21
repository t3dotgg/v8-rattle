// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan

// A function that calls itself can be inlined into its own code. Each source is
// compiled twice, and only one of the two functions gets optimized.
function check(source, args, prepare = (f) => f) {
  const interpreted = prepare(eval(`(${source})`));
  %NeverOptimizeFunction(interpreted);
  const f = prepare(eval(`(${source})`));
  const run = (it, a) => {
    try {
      return it(...a);
    } catch (e) {
      return [e.constructor.name, e.message];
    }
  };
  %PrepareFunctionForOptimization(f);
  for (let i = 0; i < 3; i++) args.forEach((a) => run(f, a));
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < 2; i++) {
    for (const a of args) assertEquals(run(interpreted, a), run(f, a));
  }
}

// One call, two calls, a call in a loop, a call that ends the function.
check('function f(n) { return n === 0 ? 1 : n * f(n - 1); }', [[5], [9], [0]]);
check('function f(n) { return n < 2 ? n : f(n - 1) + f(n - 2); }', [[9], [1]]);
check(`function f(n) {
  let s = n;
  for (let i = 0; i < n; i++) s = s * 3 + f(i) | 0;
  return s;
}`, [[6], [3]]);
check('function f(a, b) { return b === 0 ? a : f(b, a % b); }',
      [[36, 60], [17, 5]]);

// The function calls itself through a closure or another function. The copies
// have the same limit then.
check(`function f(n) {
  const g = (k) => k <= 0 ? [n] : f(k - 1).concat(k);
  return n === 0 ? [0] : [n, n - 1].map(g).flat();
}`, [[6], [1]]);
check(`function f(n, odd) {
  function g(k) { return k === 0 ? [odd] : f(k - 1, !odd).concat(k, odd); }
  return n === 0 ? [n, odd] : g(n);
}`, [[9, true], [4, false], [0, true]]);
check(`function f(tree) {
  const all = {
    get html() { return this.map(it => it.html ?? it).join(); },
    __proto__: Array.prototype
  };
  const make = it => Array.isArray(it) ?
      Object.assign(Object.create(all), {length: it.length}, it.map(make)) : it;
  return make(tree).html;
}`, [[[1, [2, 3, [4, [5, 'a'], 6]], [], [[[[[7]]]]]]], [[[[1.5]], 'b']]]);

// The number of arguments differs from the number of parameters.
check(`function f(n, a, b) {
  if (n === 0) return [a, b, arguments.length];
  return n & 1 ? f(n - 1, b) : f(n - 1, a, n, 7, 8);
}`, [[5, 1, 2], [4, 1, 2, 3], [0]]);
check(`function f(n) {
  'use strict';
  const all = [...arguments];
  return n === 0 ? all : [all, f(n - 1, ...all), f(n - 1, n)];
}`, [[3, 'a'], [2]]);
check(`function f(n, ...rest) {
  return n === 0 ? rest : f(n - 1, n, ...rest).concat(f(n - 1, rest.length));
}`, [[3, 'a'], [2]]);

// The receiver.
check(`function f(n) {
  const kind = [typeof this, this === globalThis, +this];
  return n === 0 ? [kind] : [kind, ...f.call(n, n - 1), ...f(n - 1)];
}`, [[3], [2]]);

// Closures of one function that call each other, each with its own context.
const pairs = (source) => {
  const make = eval('(function (k) { let other; const f = ' + source +
      '; f.set = (o) => { other = o; }; return f; })');
  const a = make(1), b = make(2);
  a.set(b);
  b.set(a);
  return a;
};
check('(n) => n === 0 ? [k] : [k, ...other(n - 1)]', [[4], [5]],
      (f) => pairs('(n) => n === 0 ? [k] : [k, ...other(n - 1)]'));
{
  const source = `function (n) {
    k += n;
    return n === 0 ? [k] : [k, ...other(n - 1), k];
  }`;
  const f = pairs(source), g = pairs(source);
  %NeverOptimizeFunction(g);
  %PrepareFunctionForOptimization(f);
  for (let i = 0; i < 3; i++) assertEquals(g(5), f(5));
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < 3; i++) assertEquals(g(5), f(5));
}

// Constructors.
function Tree(depth, tag) {
  this.tag = tag;
  this.target = new.target === Tree;
  this.left = depth > 0 ? new Tree(depth - 1, tag + 'l') : null;
  this.right = depth > 0 ? new Tree(depth - 1, tag + 'r') : null;
}
class Base {
  constructor(depth) { this.depth = depth; this.name = new.target.name; }
}
class Derived extends Base {
  constructor(depth) {
    super(depth);
    this.kid = depth > 0 ? new Derived(depth - 1) : null;
  }
}
check('(d) => JSON.stringify([new Tree(d, "t"), new Derived(d)])', [[3], [2]]);
%PrepareFunctionForOptimization(Tree);
%PrepareFunctionForOptimization(Derived);
const before = JSON.stringify([new Tree(4, 't'), new Derived(5)]);
new Tree(4, 't');
new Derived(5);
%OptimizeFunctionOnNextCall(Tree);
%OptimizeFunctionOnNextCall(Derived);
assertEquals(before, JSON.stringify([new Tree(4, 't'), new Derived(5)]));

// Exceptions go through the copies.
check(`function f(n, k) {
  try {
    if (n === 0) throw new Error('bottom');
    return f(n - 1, k);
  } catch (e) {
    if (n < k) throw new Error(e.message + ' ' + n);
    return [e.message, n];
  } finally {
    if (n === 7) return 'finally';
  }
}`, [[5, 3], [6, 9], [8, 0], [2, 1]]);

// The code is thrown away somewhere in the recursion. All variables of all
// copies have to survive.
let current;
check(`function f(n, x) {
  const a = n * x, b = [n], c = n + 0.5;
  let r = 0;
  if (n === 0) {
    %DeoptimizeFunction(current);
  } else {
    r = f(n - 1, x + 1);
  }
  return [a, b, c, r, n, x];
}`, [[3, 5], [4, 2], [0, 1], [5, 1]], (f) => current = f);
// Another type arrives only in the deepest call.
{
  const f = function f(n, x) { return n === 0 ? x + x : f(n - 1, x) + n; };
  %PrepareFunctionForOptimization(f);
  assertEquals(16, f(3, 5));
  assertEquals(16, f(3, 5));
  %OptimizeFunctionOnNextCall(f);
  assertEquals(16, f(3, 5));
  assertEquals('aa123', f(3, 'a'));
  assertEquals(16, f(3, 5));
}

// Too deep.
{
  let depth = 0;
  const f = function f(n) { depth++; return f(n + 1) + 1; };
  %PrepareFunctionForOptimization(f);
  assertThrows(() => f(0), RangeError);
  %OptimizeFunctionOnNextCall(f);
  depth = 0;
  assertThrows(() => f(0), RangeError);
  assertTrue(depth > 100);
}
