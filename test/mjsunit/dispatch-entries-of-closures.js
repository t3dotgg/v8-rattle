// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc --stress-flush-code
// Flags: --flush-bytecode --turbofan

// All closures of one function get their entries in the JSDispatchTable at once.
// Each entry has a parameter count of its own.
function makeFunctions(count) {
  let source = 'return [';
  for (let i = 0; i < count; i++) {
    const names = Array.from({length: i % 23}, (_, k) => 'p' + k);
    source += `function (${names}) {
      return [${i}, arguments.length, ${names.map(n => n + ' ?? -1')}];
    },`;
  }
  return new Function(source + '];');
}

function check(functions) {
  functions.forEach((f, i) => {
    const parameters = i % 23;
    assertEquals(parameters, f.length);
    for (const given of [0, 1, parameters, parameters + 1, 30]) {
      const args = Array.from({length: given}, (_, k) => k * k);
      const expected = [i, given];
      for (let k = 0; k < parameters; k++) {
        expected.push(k < given ? k * k : -1);
      }
      assertEquals(expected, f(...args));
      assertEquals(expected, f.apply(null, args));
    }
  });
}

for (const count of [0, 1, 2, 3, 40, 400]) {
  const make = makeFunctions(count);
  const first = make();
  check(first);
  // These closures share the entries with the first ones.
  const second = make();
  check(second);
  // The code is thrown away, so the functions and their closures are compiled
  // again.
  gc();
  check(first);
  check(make());
  check(second);
}

// A new closure doesn't lose the request to optimize the older one, whose entry
// it shares, and both have the same code later.
(function() {
  function make(n) {
    return function(a, b) {
      return n + a * b;
    };
  }
  %PrepareFunctionForOptimization(make);
  const f = make(1);
  %PrepareFunctionForOptimization(f);
  assertEquals(7, f(2, 3));
  assertEquals(7, f(2, 3));
  %OptimizeFunctionOnNextCall(f);
  const g = make(2);
  assertEquals(7, f(2, 3));
  assertOptimized(f);
  assertEquals(8, g(2, 3));
  assertEquals(9, make(3)(2, 3));
  assertEquals(NaN, f('', {}));
  %DeoptimizeFunction(f);
  assertEquals(7, f(2, 3));
  assertEquals(8, g(2, 3));
  gc();
  assertEquals(7, f(2, 3));
  assertEquals(8, g(2, 3));
  assertEquals(10, make(4)(2, 3));
})();
