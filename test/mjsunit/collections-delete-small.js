// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Deletes from maps and sets that are small, with all orders of additions, and
// while they are iterated.

let seed = 12345;
const random = n => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) % n;

for (const range of [2, 4, 5, 9, 40]) {
  for (const [bias, steps] of [[2, 600], [3, 300]]) {
    const map = new Map, set = new Set, list = [];
    for (let i = 0; i < steps; i++) {
      const k = 'k' + random(range), at = list.findIndex(e => e[0] === k);
      if (random(bias)) {
        assertSame(at >= 0, map.delete(k));
        assertSame(at >= 0, set.delete(k));
        if (at >= 0) list.splice(at, 1);
      } else {
        map.set(k, i);
        set.add(k);
        if (at >= 0) list[at][1] = i; else list.push([k, i]);
      }
      assertSame(list.length, map.size);
      assertSame(list.length, set.size);
      if (i % 16 == 0) {
        assertEquals(list, [...map]);
        assertEquals(list.map(e => e[0]), [...set]);
      }
    }
  }
}

(function TestWhileIterating() {
  for (const n of [1, 2, 3, 4, 5, 8, 9, 30]) {
    const map = new Map, set = new Set;
    for (let i = 0; i < n; i++) { map.set(i, i); set.add(i); }
    const seen = [];
    for (const [k] of map) {
      seen.push(k);
      map.delete(k);
      if (seen.length < 3 * n && k % 2 == 0) map.set(k + n + 1, 1);
    }
    const seenInSet = [];
    for (const k of set) {
      seenInSet.push(k);
      set.delete(k);
      if (seenInSet.length < 3 * n && k % 2 == 0) set.add(k + n + 1);
    }
    assertEquals(seen, seenInSet);
    assertEquals(0, map.size);
    assertEquals(0, set.size);
    assertEquals([], [...map]);
    set.add('x');
    assertEquals(['x'], [...set]);
  }
})();

(function TestQueue() {
  // One comes, one goes, thousands of times.
  const set = new Set, map = new Map;
  for (let i = 0; i < 5000; i++) {
    set.add(i); map.set(i, -i);
    assertTrue(set.delete(i) && map.delete(i));
    assertFalse(set.has(i) || map.has(i));
  }
  assertEquals(0, set.size + map.size);
})();
