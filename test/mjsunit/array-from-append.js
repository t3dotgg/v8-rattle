// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// Arrays that builtins make element by element: their kinds of elements, and
// what happens to their length.

function* values(...all) { yield* all; }
const identity = x => x;

(function TestKinds() {
  const object = {};
  function kinds(...all) {
    const results = [
      Array.from(values(...all)), Array.from(values(...all), identity),
      Array.from({length: all.length, ...all}, identity), Array.of(...all),
      Array.from(new Set(all), identity)
    ];
    for (const result of results.slice(0, 4)) assertEquals(all, result);
    assertEquals([...new Set(all)], results[4]);
    return results[1];
  }
  assertTrue(%HasSmiElements(kinds()));
  assertTrue(%HasSmiElements(kinds(1, 2, 3)));
  assertTrue(%HasDoubleElements(kinds(1.5)));
  assertTrue(%HasDoubleElements(kinds(1, 2.5, 3)));
  assertTrue(%HasObjectElements(kinds(object)));
  assertTrue(%HasObjectElements(kinds(1, 2, object, 3.5)));
  assertTrue(%HasObjectElements(kinds(1.5, 2, object)));
  assertTrue(%HasObjectElements(kinds('a', 1, 2.5)));
  assertTrue(%HasObjectElements(kinds(1n, Symbol.iterator, null, true)));
  assertFalse(%HasHoleyElements(kinds(object, object, 1)));
  kinds(undefined);
  kinds(1, undefined, 2);
  kinds(...Array.from({length: 100}, (_, i) => i < 50 ? i : 'x' + i));
})();

(function TestOtherRealm() {
  const realm = Realm.create();
  const OtherArray = Realm.eval(realm, 'Array');
  const result = OtherArray.from(values('a', 'b'), identity);
  assertEquals('a,b', result.join());
  assertSame(OtherArray.prototype, Object.getPrototypeOf(result));
  const mixed = Array.from.call(OtherArray, values(1, 'b'), identity);
  assertEquals('1,b', mixed.join());
  assertSame(OtherArray.prototype, Object.getPrototypeOf(mixed));
})();

(function TestSubclassAndOthers() {
  class Sub extends Array {}
  const sub = Sub.from(values({}, 1, 2.5), identity);
  assertInstanceof(sub, Sub);
  assertEquals(3, sub.length);
  const log = [];
  function Logged() {
    return new Proxy(this, {
      defineProperty(t, k, d) { log.push('define ' + String(k)); return Reflect.defineProperty(t, k, d); },
      set(t, k, v, r) { log.push(`set ${String(k)} ${v}`); return Reflect.set(t, k, v, t); }
    });
  }
  Array.from.call(Logged, values('a', 'b'), identity);
  assertEquals(['define 0', 'define 1', 'set length 2'], log);
})();

(function TestLength() {
  // The array that the constructor gives has elements already.
  function Long() { return [1, 2, 3, 4, 5]; }
  assertEquals(['a', 'b'], Array.from.call(Long, values('a', 'b'), identity));
  assertEquals([], Array.from.call(Long, values(), identity));
  assertEquals(['a', 2, 3, 4, 5].slice(0, 1), Array.of.call(Long, 'a'));
  // Its length can't be written: an error, even if it wouldn't change.
  function Fixed() {
    return Object.defineProperty([], 'length', {writable: false});
  }
  assertThrows(() => Array.from.call(Fixed, values(), identity), TypeError);
  assertThrows(() => Array.from.call(Fixed, values(1), identity), TypeError);
  function FixedTwo() {
    return Object.defineProperty([1, 2], 'length', {writable: false});
  }
  assertThrows(
      () => Array.from.call(FixedTwo, values(3, 4), identity), TypeError);
  function Frozen() { return Object.freeze([]); }
  assertThrows(() => Array.from.call(Frozen, values(), identity), TypeError);
  // Dictionaries.
  function Sparse() { const a = []; a[1e6] = 1; return a; }
  assertEquals(['a'], Array.from.call(Sparse, values('a'), identity));
  function Named() { const a = [1, 2]; a.x = 1; delete a.x; return a; }
  assertEquals(['a', 'b'], Array.from.call(Named, values('a', 'b'), identity));
})();

(function TestLiteralSites() {
  // The array comes from a literal, which learns the kind of its elements.
  function Literal() { return []; }
  for (let i = 0; i < 5; i++) {
    assertEquals(['a', i], Array.from.call(Literal, values('a', i), identity));
    assertEquals([i, i], Array.from.call(Literal, values(i, i), identity));
  }
})();
