// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --maglev --turbolev --turbofan

// Builtins that are called on constants. The compilers rely on the constant's
// map, and notice when it changes.

const optimizers = [f => %OptimizeMaglevOnNextCall(f),
                    f => %OptimizeFunctionOnNextCall(f)];

// Checks {f} for all pairs of arguments and results before and after it is
// optimized, and after {change}.
function test(make, cases, change, casesAfterwards) {
  for (const optimize of optimizers) {
    const [f, constant] = make();
    %PrepareFunctionForOptimization(f);
    for (const [arg, result] of cases) assertEquals(result, f(arg));
    optimize(f);
    for (const [arg, result] of cases) assertEquals(result, f(arg));
    assertOptimized(f);
    change(constant);
    for (const [arg, result] of casesAfterwards) assertEquals(result, f(arg));
  }
}

// A function that has the constant in its context.
function makeWith(constant, source) {
  const make = new Function('it', `const constant = it; return ${source}`);
  return [make(constant), constant];
}

const addProperty = constant => { constant.more = 1; };
const cases = {
  mapGet: [() => new Map([['a', 1]]), 'k => constant.get(k)',
           [['a', 1], ['b', undefined]]],
  mapHas: [() => new Map([['a', 1]]), 'k => constant.has(k)',
           [['a', true], ['b', false]]],
  setHas: [() => new Set([1, 2]), 'k => constant.has(k)',
           [[1, true], [3, false]]],
  regexp: [() => /b+/, 's => constant.test(s)', [['abba', true], ['', false]]],
  date: [() => new Date(1000), 'x => constant.getTime() + x', [[1, 1001]]],
  push: [() => [], 'x => { constant.push(x); return constant.pop(); }',
         [[1, 1], [2, 2]]],
  indexOf: [() => [1, 2, 3], 'x => constant.indexOf(x)', [[2, 1], [7, -1]]],
  charCodeAt: [() => 'abc', 'i => constant.charCodeAt(i)', [[0, 97], [2, 99]]],
};

for (const name in cases) {
  const [constant, source, results] = cases[name];
  // The map changes, but what the function gives stays the same.
  test(() => makeWith(constant(), source), results,
       constant => { if (typeof constant == 'object') addProperty(constant); },
       results);
}

// The builtin is hidden by a property of the constant, or by another prototype.
const [map, get, results] = cases.mapGet;
test(() => makeWith(map(), get), results,
     map => { map.get = k => k + 'own'; }, [['a', 'aown'], ['b', 'bown']]);
test(() => makeWith(map(), get), results,
     map => Object.setPrototypeOf(map, {get: k => k + 'proto'}),
     [['a', 'aproto']]);
test(() => makeWith(map(), get), results,
     map => Object.setPrototypeOf(map, null), []);

// Constants whose map isn't stable have a map check.
test(() => {
  const constant = new Map([['a', 1]]);
  const other = new Map();
  constant.x = 1;
  other.x = 1;
  other.y = 1;
  return makeWith(constant, get);
}, results, addProperty, results);

// Elements of another kind change the map of an array.
test(() => makeWith([1, 2, 3], 'x => constant.includes(x)'),
     [[1, true], [7, false]], array => { array[1] = 1.5; },
     [[1, true], [1.5, true], [2, false]]);
test(() => makeWith([1, 2, 3], 'x => constant.includes(x)'),
     [[1, true], [7, false]], array => { array[1] = 'a'; },
     [[1, true], ['a', true], [2, false]]);

// The prototype of arrays as a receiver. It is an array, too.
test(() => {
  delete Array.prototype[0];
  return makeWith(Array.prototype, 'x => constant.indexOf(x)');
}, [[1, -1]], prototype => { prototype[0] = 1; }, [[1, 0], [2, -1]]);
delete Array.prototype[0];
