// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// The name and the length of a function are native data properties. The
// handler of the load IC reads both from the SharedFunctionInfo, where the name
// is a string or in the ScopeInfo, behind the names and infos of the context
// locals. The runtime's answer comes from the getters in C++.

function name(f) { return f.name; }
function length(f) { return f.length; }
function keyed(f, key) { return f[key]; }

let count = 0;
function check(f, expectedName, expectedLength) {
  assertEquals(expectedName, Object.getOwnPropertyDescriptor(f, 'name').value);
  assertEquals(
      expectedLength, Object.getOwnPropertyDescriptor(f, 'length').value);
  // A load with feedback of its own, so that it is monomorphic.
  const own = (0, eval)(
      `(function own${count++}(f) { return [f.name, f.length]; })`);
  %EnsureFeedbackVectorForFunction(own);
  for (let i = 0; i < 3; i++) {
    assertEquals([expectedName, expectedLength], own(f));
    assertEquals(expectedName, name(f));
    assertEquals(expectedLength, length(f));
    assertEquals(expectedName, keyed(f, 'name'));
    assertEquals(expectedLength, keyed(f, 'length'));
  }
}
%EnsureFeedbackVectorForFunction(name);
%EnsureFeedbackVectorForFunction(length);
%EnsureFeedbackVectorForFunction(keyed);

// Before a function is compiled, compiled, and after its bytecode is gone.
function checkStates(f, expectedName, expectedLength, call = () => f()) {
  check(f, expectedName, expectedLength);
  call();
  check(f, expectedName, expectedLength);
  %PrepareFunctionForOptimization(f);
  call();
  %OptimizeFunctionOnNextCall(f);
  call();
  check(f, expectedName, expectedLength);
  // A job of the compiler doesn't expect that the feedback goes away.
  %FinalizeOptimization();
  %DeoptimizeFunction(f);
  %ForceFlush(f);
  check(f, expectedName, expectedLength);
  call();
  check(f, expectedName, expectedLength);
}

function test(run) {
  run();
  // All sites are megamorphic now.
  run();
}

test(function kinds() {
  checkStates(function simple(a, b) { return a; }, 'simple', 2);
  checkStates(function() {}, '', 0);
  checkStates((a, b, c) => a, '', 3);
  const arrow = (a, b = 1, c) => a;
  checkStates(arrow, 'arrow', 1);
  const anonymous = function(...rest) {};
  checkStates(anonymous, 'anonymous', 0);
  checkStates(function* generator(a) {}, 'generator', 1);
  checkStates(async function asynchronous(a) {}, 'asynchronous', 1);
  checkStates(async function* both(a, b) {}, 'both', 2);

  const symbol = Symbol('description');
  const object = {
    method(a) {},
    get accessor() { return 1; },
    set accessor(value) {},
    [symbol]() {},
    [Symbol()]() {},
    ['com' + 'puted'](a, b) {},
    1.5(a) {},
    property: function() {},
  };
  checkStates(object.method, 'method', 1);
  const accessor = Object.getOwnPropertyDescriptor(object, 'accessor');
  checkStates(accessor.get, 'get accessor', 0);
  checkStates(accessor.set, 'set accessor', 1);
  checkStates(object[symbol], '[description]', 0);
  checkStates(object[Object.getOwnPropertySymbols(object)[1]], '', 0);
  checkStates(object.computed, 'computed', 2);
  checkStates(object[1.5], '1.5', 1);
  checkStates(object.property, 'property', 0);
});

test(function classes() {
  class Base {
    constructor(a) {}
    static method(a, b) {}
    #secret = 1;
    static has(o) { return #secret in o; }
  }
  class Derived extends Base {
    static superName() { return super.name; }
    static superLength() { return super.length; }
  }
  const Unnamed = class {};
  class StaticName { static name = 'own'; }
  class StaticMethod { static name() {} }
  class StaticLength { static length = 'long'; }
  check(Base, 'Base', 1);
  new Base();
  check(Base, 'Base', 1);
  check(Derived, 'Derived', 0);
  new Derived();
  check(Derived, 'Derived', 0);
  check(Unnamed, 'Unnamed', 0);
  check(class { }, '', 0);
  checkStates(Base.method, 'method', 2);
  check(StaticName, 'own', 0);
  check(StaticMethod, StaticMethod.name, 0);
  assertEquals('name', StaticMethod.name.name);
  check(StaticLength, 'StaticLength', 'long');

  // The holder isn't the receiver.
  assertEquals('Base', name(new Base().constructor));
  assertEquals('Derived', name(Object.create(Derived)));
  assertEquals(1, length(Object.create(Base)));
  %EnsureFeedbackVectorForFunction(Derived.superName);
  %EnsureFeedbackVectorForFunction(Derived.superLength);
  for (let i = 0; i < 3; i++) {
    assertEquals('Base', Derived.superName());
    assertEquals(1, Derived.superLength());
  }
  assertTrue(delete Derived.name);
  assertEquals('Base', name(Derived));
  assertEquals('Base', name(Object.create(Derived)));
  assertTrue(delete Base.name);
  assertEquals('', name(Derived));
  assertEquals('', name(Base));
  assertTrue(delete Base.length);
  assertEquals(0, length(Base));
});

// The place of the name in the ScopeInfo depends on how many variables are in
// the context. From 75 on their names are in a hash table.
test(function contextLocals() {
  for (const locals of [0, 1, 2, 3, 73, 74, 75, 76, 77, 300]) {
    const names = Array.from({length: locals}, (_, i) => `v${i}`);
    const declaration = locals == 0 ? '' : `let ${names.join(', ')};`;
    const parameters = names.slice(0, 5).map(n => n + '_').join(', ');
    const use = `return () => [${names.join(', ')}];`;
    const n = Math.min(locals, 5);
    const make = source => (0, eval)(`(${source})`);
    checkStates(
        make(`function plain(${parameters}) { ${declaration} ${use} }`),
        'plain', n);
    checkStates(
        make(`function(${parameters}) { ${declaration} ${use} }`), '', n);
    // The function's own name is a variable on the stack or in the context.
    checkStates(
        make(`function onStack(${parameters}) {
                ${declaration} if (!onStack) return; ${use} }`),
        'onStack', n);
    checkStates(
        make(`function inContext(${parameters}) {
                ${declaration} (() => inContext)(); ${use} }`),
        'inContext', n);
    checkStates(
        make(`function withEval(${parameters}) {
                ${declaration} eval(''); ${use} }`),
        'withEval', n);
    checkStates(
        make(`(${parameters}) => { ${declaration} ${use} }`), '', n);
  }
});

test(function constructed() {
  checkStates(new Function('a', 'b', 'return a'), 'anonymous', 2);
  checkStates(new Function(), 'anonymous', 0);
  const GeneratorFunction = (function*() {}).constructor;
  checkStates(new GeneratorFunction('a', ''), 'anonymous', 1);
  // The length has 16 bits without a sign.
  const parameters = Array.from({length: 40000}, (_, i) => `p${i}`);
  check(new Function(...parameters, ''), 'anonymous', 40000);
});

test(function notByJavaScript() {
  check(Math.max, 'max', 2);
  check(Array.prototype.push, 'push', 1);
  check(Function.prototype, '', 0);
  check(Object.getOwnPropertyDescriptor(Map.prototype, 'size').get,
        'get size', 0);
  check(Array.prototype[Symbol.iterator], 'values', 0);
  check(RegExp.prototype[Symbol.replace], '[Symbol.replace]', 2);
  function target(a, b, c) {}
  check(target.bind(null, 1), 'bound target', 2);
  check(target.bind().bind(), 'bound bound target', 3);
});

test(function changed() {
  function f(a) {}
  function g(a) {}
  check(f, 'f', 1);
  Object.defineProperty(f, 'name', {value: 'other'});
  Object.defineProperty(f, 'length', {value: 17});
  check(f, 'other', 17);
  check(g, 'g', 1);
  assertTrue(delete f.name);
  assertEquals('', name(f));
  assertTrue(delete f.length);
  assertEquals(0, length(f));
  Object.defineProperty(g, 'name', {get() { return this === g; }});
  assertEquals(true, name(g));
  // The property is read-only, so this has no effect.
  function h() {}
  h.name = 'ignored';
  check(h, 'h', 0);
});

// The same loads in optimized code.
%PrepareFunctionForOptimization(name);
%PrepareFunctionForOptimization(length);
class A { constructor(a, b) {} }
assertEquals('A', name(A));
assertEquals(2, length(A));
%OptimizeFunctionOnNextCall(name);
%OptimizeFunctionOnNextCall(length);
assertEquals('A', name(A));
assertEquals(2, length(A));
assertEquals('name', name(name));
gc();
assertEquals('A', name(A));
