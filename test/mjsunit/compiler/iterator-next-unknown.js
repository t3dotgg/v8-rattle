// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan
// Flags: --no-maglev-osr --js-staging

// TurboFan inlines "next" of iterators that it doesn't see being made: a
// generator or an async function reads them back from its register file, code
// that is entered by OSR finds them in the frame, and any function can get one
// as a parameter. What it assumes about them must be checked. Each case runs in
// the interpreter first, and optimized code has to do the same.

const realm = Realm.create();
const other = source => Realm.eval(realm, source);

const makers = {
  packedSmi: () => [1, 2, 3, 4, 5, 6],
  holeySmi: () => [1, , 3, 4, , 6],
  packed: () => ['a', {}, 3, null, undefined, 1.5],
  holey: () => ['a', , 3, , undefined, 1.5],
  packedDouble: () => [.5, NaN, -0, 4, 5.5, 6.5],
  holeyDouble: () => [.5, , -0, , 5.5, 6.5],
  empty: () => [],
  hugeLength: () => { const a = [1, 2, 3]; a.length = 2 ** 32 - 1; return a; },
  dictionary: () => {
    const a = [1, 2, 3, 4];
    Object.defineProperty(a, 1, {get() { return 'getter'; }});
    return a;
  },
  sealed: () => Object.seal([1, 'b', 3, 4]),
  frozen: () => Object.freeze([1, 'b', 3, 4]),
  ownPrototype: () => {
    const a = [1, , 3, , 5];
    Object.setPrototypeOf(a, {__proto__: Array.prototype, 1: 'proto', 3: 7});
    return a;
  },
  subclass: () => { class A extends Array {} return A.of(1, 2, 3, 4); },
  keys: () => ['x', , 'y', 'z'].keys(),
  entries: () => ['x', , 'y', 'z'].entries(),
  doubleEntries: () => [1.5, , 2.5, -0].entries(),
  arrayLike: () => Array.prototype.values.call({length: 4, 0: 'x', 2: 'y'}),
  arguments: () => (function() { return arguments; })('x', 2, 3.5, {}),
  typedInt8: () => new Int8Array([1, -2, 3, 4]),
  typedFloat64: () => new Float64Array([.5, NaN, -0, 4]).entries(),
  typedBigInt: () => new BigInt64Array([1n, -2n, 3n, 4n]),
  typedTracking: () =>
      new Uint8Array(new ArrayBuffer(4, {maxByteLength: 64})).fill(7),
  withProperty: () => Object.assign([1, 2, 3, 4].values(), {extra: 1}),
  started: () => { const i = [1, 2, 3, 4, 5].values(); i.next(); return i; },
  exhausted: () => { const i = [1].values(); i.next(); i.next(); return i; },
  otherRealm: () => other('[1, 2, 3, 4]'),
  otherRealmIterator: () => other('[1, 2, 3, 4].entries()'),
  map: () => new Map([[1, 'a'], ['b', 2], [3.5, {}], [NaN, -0], [5, 5]]),
  mapKeys: () => new Map([[1, 'a'], ['b', 2], [3.5, {}], [4, 4]]).keys(),
  mapValues: () => new Map([[1, 'a'], ['b', 2], [3.5, {}], [4, 4]]).values(),
  mapEmpty: () => new Map(),
  mapOtherRealm: () => other('new Map([[1, 2], [3, 4], [5, 6], [7, 8]])'),
  set: () => new Set([1, 'b', 3.5, {}, undefined]),
  setEntries: () => new Set([1, 'b', 3.5, {}, undefined]).entries(),
  setWithProperty: () => Object.assign(new Set([1, 2, 3]).keys(), {extra: 1}),
  string: () => 'a\u{1F600}b\uD83D\uDE00c\uD83D',
  stringTwoByte: () => '\u0416a\u0416b'.repeat(2),
  generator: () => (function*() { yield 1; yield 2; yield 3; yield 4; })(),
  // The iterator is made in a function that isn't inlined at first.
  method: () => ({
    a: [1, 2, 3, 4],
    [Symbol.iterator]() { return this.a.keys(); }
  }),
};

// What happens to the thing in the middle of the loop, and again when most
// iterators have come to their end.
const changes = {
  nothing() {},
  grow(x) {
    if (x instanceof Array) x.push('new', 2.5);
    if (x instanceof Map) for (let i = 0; i < 40; i++) x.set('new' + i, i);
    if (x instanceof Set) for (let i = 0; i < 40; i++) x.add('new' + i);
    if (x instanceof Uint8Array) x.buffer.resize(9);
  },
  shrink(x) {
    if (x instanceof Array) x.length = 2;
    if (x instanceof Map || x instanceof Set) {
      for (const k of [...x.keys()].slice(1)) x.delete(k);
    }
    if (x instanceof Uint8Array) x.buffer.resize(1);
  },
  clear(x) {
    if (x instanceof Array) x.length = 0;
    if (x instanceof Map || x instanceof Set) x.clear();
    if (ArrayBuffer.isView(x)) %ArrayBufferDetach(x.buffer);
  },
  transition(x) {
    if (x instanceof Array) { x[3] = {}; delete x[4]; }
  },
  toDouble(x) {
    if (x instanceof Array) x[3] = 4.25;
  },
  freeze(x) {
    if (x instanceof Array) Object.freeze(x);
  },
  prototype(x) {
    if (x instanceof Array) {
      Object.setPrototypeOf(x, {__proto__: Array.prototype, 4: 'proto'});
    }
  },
};
// The changes would throw.
const fixed = new Set(['sealed', 'frozen', 'dictionary']);

const describe = v => Array.isArray(v) ? `[${v.map(describe)}]` :
    Object.is(v, -0) ? '-0' : typeof v == 'object' && v ? 'object' :
    `${typeof v} ${String(v)}`;

// Each loop calls {step} before each value but the first.
const loops = {
  generator: [
    `(function*(x) { for (const v of x) yield v; })`,
    (f, x, log, step) => { for (const v of f(x)) { log(v); step(); } },
  ],
  async: [
    `(async function(x, log, step) {
      for (const v of x) { log(v); step(); await 0; }
    })`,
    (f, x, log, step, fail) => {
      f(x, log, step).catch(fail);
      %PerformMicrotaskCheckpoint();
    },
  ],
  osr: [
    `(function(x, log, step) {
      let i = 0;
      for (const v of x) {
        log(v); step();
        if (i++ == 1) %OptimizeOsr();
      }
    })`,
    (f, x, log, step) => f(x, log, step),
  ],
  // The iterator that is found in the frame, and those of the inner loop.
  osrOuter: [
    `(function(x, log, step) {
      const a = [x, [1, 2], [3.5, , 4]];
      for (const y of a) {
        for (const v of y) { log(v); step(); }
        %OptimizeOsr();
      }
    })`,
    (f, x, log, step) => f(x, log, step),
  ],
  parameter: [
    `(function(iterator) { return iterator.next(); })`,
    (f, x, log, step) => {
      const iterator = x[Symbol.iterator]();
      for (let i = 0; i < 15; i++) {
        const {value, done} = f(iterator);
        log(value); log(done); step();
      }
    },
  ],
  // An iterator that isn't the one whose creation is in the loop.
  replaced: [
    `(function(iterator, log, step) {
      for (let i = 0; i < 15; i++) {
        const {value, done} = iterator.next();
        log(value); log(done); step();
        if (i == 12) iterator = [7, 8, 9].values();
      }
    })`,
    (f, x, log, step) => f(x[Symbol.iterator](), log, step),
  ],
};

function run(loop, f, maker, change) {
  const events = [];
  const x = makers[maker]();
  const log = v => {
    // An array that is that long would take forever.
    if (events.length > 60) throw new RangeError();
    events.push(describe(v));
  };
  let i = 0;
  const step = () => {
    i++;
    if (i == 2 || i == 11) changes[change](x);
  };
  const fail = e => events.push(e.constructor.name);
  try {
    loops[loop][1](f, x, log, step, fail);
  } catch (e) {
    fail(e);
  }
  return events.join();
}

// Functions with the same source would share their code.
let count = 0;
const make = source => eval(`${source} // ${count++}`);

function check(loop, trained, maker, change) {
  if (fixed.has(maker) && change != 'nothing') return;
  const source = loops[loop][0];
  const reference = make(source.replace('%OptimizeOsr()', '0'));
  %NeverOptimizeFunction(reference);
  const expected = run(loop, reference, maker, change);
  const f = make(source);
  %PrepareFunctionForOptimization(f);
  if (!loop.startsWith('osr')) {
    run(loop, f, trained ?? maker, 'nothing');
    %OptimizeFunctionOnNextCall(f);
  }
  const what = `${loop} ${trained} ${maker} ${change}`;
  assertEquals(expected, run(loop, f, maker, change), what);
  // Once more, with what it has learned.
  %PrepareFunctionForOptimization(f);
  if (!loop.startsWith('osr')) %OptimizeFunctionOnNextCall(f);
  assertEquals(expected, run(loop, f, maker, change), what);
}

// All cases together take a while, so this runs one of {kStep}.
const kStep = 7;
let next = 0;
const chosen = () => next++ % kStep == 0;

for (const loop in loops) {
  for (const maker in makers) {
    for (const change in changes) {
      if (chosen()) check(loop, undefined, maker, change);
    }
    if (loop.startsWith('osr')) continue;
    for (const trained of ['packed', 'packedDouble', 'entries', 'mapValues']) {
      if (chosen()) check(loop, trained, maker, 'nothing');
    }
  }
}

// What isn't an iterator at all, or another kind.
for (const good of ['[1, 2].values()', 'new Map([[1, 2]]).values()',
                    'new Set([1, 2]).values()', '"ab"[Symbol.iterator]()']) {
  const makeGood = eval(`() => ${good}`);
  const next = makeGood().next;
  for (const source of [
           `(function(x) { return next.call(x); })`,
           // Here the graph has the creation of a good one.
           `(function(x) {
             let result;
             for (let i = 0; i < 2; i++) {
               result = next.call(x);
               x = ${good};
             }
             return result;
           })`]) {
    for (const wrong of [undefined, 1, {}, [1, 2], (function*() {})(),
                         [1].values(), new Map().keys(), new Set().entries()]) {
      if (next === wrong?.next) continue;
      const f = eval(`${source} // ${count++}`);
      %PrepareFunctionForOptimization(f);
      assertFalse(f(makeGood()).done);
      %OptimizeFunctionOnNextCall(f);
      assertFalse(f(makeGood()).done);
      assertThrows(() => f(wrong), TypeError);
      assertFalse(f(makeGood()).done);
    }
  }
}

// Elements on a prototype show through the holes. This is the last one, since
// from here on nothing expects that there are none.
{
  const f = make(loops.parameter[0]);
  %PrepareFunctionForOptimization(f);
  assertEquals(undefined, f([, 2].values()).value);
  %OptimizeFunctionOnNextCall(f);
  assertEquals(undefined, f([, 2].values()).value);
  Array.prototype[0] = 'proto';
  assertEquals('proto', f([, 2].values()).value);
  delete Array.prototype[0];
}
