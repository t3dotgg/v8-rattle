// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --verify-heap

// Resolving a promise and awaiting skip the lookup of "then" if the maps and
// the flags of dictionaries say that there is none. These objects get "then" in
// unusual ways.

function then(resolve) {
  resolve('then');
}

function dictionary() {
  const object = {a: 1, b: 2};
  delete object.a;
  assertFalse(%HasFastProperties(object));
  return object;
}

const thenKey = 'th' + 'en';

const thenables = {
  fast: () => ({then}),
  keyed: () => { const o = {}; o[thenKey] = then; return o; },
  dictionaryNamed: () => { const o = dictionary(); o.then = then; return o; },
  dictionaryKeyed: () => { const o = dictionary(); o[thenKey] = then; return o; },
  dictionaryDefine: () => Object.defineProperty(dictionary(), 'then', {value: then}),
  dictionaryGetter: () => Object.defineProperty(dictionary(), 'then', {get() { return then; }}),
  dictionaryAssign: () => Object.assign(dictionary(), {then}),
  dictionaryReflect: () => { const o = dictionary(); Reflect.set(o, 'then', then); return o; },
  dictionaryCopy: () => { const o = dictionary(); o.then = then; return {...o}; },
  turnsIntoDictionary: () => { const o = {a: 1, then}; delete o.a; return o; },
  nullPrototype: () => { const o = Object.create(null); o.then = then; return o; },
  createWithProperties: () => Object.create(null, {then: {value: then}}),
  fromEntries: () => Object.fromEntries([['then', then]]),
  groups: () => { const o = /(?<then>.)/.exec('a').groups; o.then = then; return o; },
  groupsOfIndices: () => { const o = /(?<then>.)/d.exec('a').indices.groups; o.then = then; return o; },
  onPrototype: () => Object.create({then}),
  onDictionaryPrototype: () => { const p = dictionary(); p.then = then; return Object.create(p); },
  onPrototypeLater: () => { const p = {}; const o = Object.create(Object.create(p)); p.then = then; return o; },
  computedMethod: () => new (class { [thenKey](resolve) { then(resolve); } }),
  methodInDictionary: () => new (class { then(resolve) { then(resolve); } ['x' + thenKey]() { } }),
  getterInDictionary: () => new (class { get then() { return then; } ['x' + thenKey]() { } }),
  staticInDictionary: () => class { static then(resolve) { then(resolve); } static ['x' + thenKey]() { } },
  field: () => new (class { then = then; }),
  static: () => class { static then(resolve) { then(resolve); } },
  array: () => { const a = [1]; a.then = then; return a; },
  function: () => { const f = () => 1; f.then = then; return f; },
  proxy: () => new Proxy({}, {get: (target, key) => key == 'then' ? then : undefined}),
  onProxy: () => Object.create(new Proxy({}, {get: (target, key) => key == 'then' ? then : undefined})),
};

const plain = {
  dictionary,
  deleted: () => { const o = {then}; delete o.then; return o; },
  notCallable: () => ({then: 1}),
  groups: () => /(?<then>.)/.exec('a').groups,
};

const ways = {
  await: async make => await make(),
  return: async make => make(),
  resolve: make => new Promise(resolve => resolve(make())),
  then: make => Promise.resolve().then(make),
  all: make => Promise.all([make()]).then(values => values[0]),
  allSettled: make => Promise.allSettled([make()]).then(results => results[0].value),
  any: make => Promise.any([make()]),
  race: make => Promise.race([make()]),
  yield: make => (async function*() { yield make(); })().next().then(result => result.value),
};

let count = 0;
for (const [way, run] of Object.entries(ways)) {
  for (const [name, make] of Object.entries(thenables)) {
    run(make).then(value => { assertEquals('then', value, way + ' ' + name); count++; });
  }
  for (const [name, make] of Object.entries(plain)) {
    let object;
    run(() => object = make()).then(value => { assertSame(object, value, way + ' ' + name); count++; });
  }
}
%PerformMicrotaskCheckpoint();
assertEquals(Object.keys(ways).length * (Object.keys(thenables).length + Object.keys(plain).length), count);

// A promise whose constructor is Promise is awaited, even if its prototype was
// replaced and so it has no "then". Resolving with it doesn't look at the
// constructor.
for (const prototype of [null, {}, Object.prototype]) {
  const make = () => {
    const promise = Promise.resolve(1);
    Object.setPrototypeOf(promise, prototype);
    promise.constructor = Promise;
    return promise;
  };
  const results = {};
  for (const [way, run] of Object.entries(ways)) {
    run(make).then(value => results[way] = value, error => results[way] = error);
  }
  %PerformMicrotaskCheckpoint();
  assertEquals(1, results.await);
  assertEquals(1, results.yield);
  for (const way of ['return', 'resolve', 'then']) {
    assertSame(prototype, Object.getPrototypeOf(results[way]));
  }
  for (const way of ['all', 'allSettled', 'any', 'race']) {
    assertInstanceof(results[way], TypeError);
  }
}
