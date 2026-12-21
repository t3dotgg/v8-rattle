// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// Backing stores of all lengths and kinds that are filled, copied and grown.
// Copies go by 16 bytes, so each length has its own way through the loop.

const object = {};
const kinds = {
  smi: i => i * 7 - 3,
  double: i => i % 5 == 4 ? NaN : i % 5 == 3 ? -0 : i + 0.5,
  object: i => i % 3 == 0 ? object : i % 3 == 1 ? 'e' + i : i,
};

function check(expected, array, what) {
  assertEquals(expected.length, array.length, what);
  for (let i = 0; i < expected.length; i++) {
    if (!(i in expected)) {
      assertFalse(i in array, what);
    } else if (!Object.is(expected[i], array[i])) {
      assertSame(expected[i], array[i], what + ', element ' + i);
    }
  }
}

function make(kind, length, holes) {
  // Element by element, so that nothing is copied but by growing.
  const model = {length};
  const array = holes ? new Array(length) : [];
  for (let i = 0; i < length; i++) {
    if (holes && i % 4 == 2) continue;
    array[i] = model[i] = kinds[kind](i);
  }
  return [array, model];
}

function part(model, start, end) {
  const result = {length: end - start};
  for (let i = start; i < end; i++) {
    if (i in model) result[i - start] = model[i];
  }
  return result;
}

function push(array, value) { array.push(value); }
function store(array, index, value) { array[index] = value; }
function slice(array, start, end) { return array.slice(start, end); }
function splice(array, start, count) { return array.splice(start, count); }
function insert(array, start, value) { return array.splice(start, 0, value); }
function spread(array) { return [...array]; }

function test() {
  for (const kind in kinds) {
    for (const holes of [false, true]) {
      for (let length = 0; length < 70; length++) {
        const what = `${kind}, ${holes ? 'holes, ' : ''}${length}`;
        const [array, model] = make(kind, length, holes);
        check(model, array, what);
        check(model, array.slice(), what);
        for (const start of [0, 1, 2, 3, 5, 8, length - 3, length - 1]) {
          if (start < 0 || start > length) continue;
          for (const end of [start, start + 1, length - 1, length]) {
            if (end < start || end > length) continue;
            check(part(model, start, end), slice(array, start, end), what);
            const rest = array.slice();
            check(part(model, start, end), splice(rest, start, end - start),
                  what);
            assertEquals(length - end + start, rest.length);
            for (let i = end; i < length; i++) {
              if (i in model) assertSame(model[i], rest[i - end + start], what);
            }
          }
        }
        const spreaded = spread(array);
        for (let i = 0; i < length; i++) assertSame(model[i], spreaded[i]);

        // Behind the elements is nothing, whatever the capacity is.
        const longer = array.slice();
        push(longer, kinds[kind](length));
        assertSame(kinds[kind](length), longer[length]);
        longer.length += 9;
        for (let i = 1; i < 9; i++) assertFalse(length + i in longer, what);
        const further = array.slice();
        store(further, length + 20, kinds[kind](0));
        for (let i = 0; i < 20; i++) assertFalse(length + i in further, what);
        assertSame(kinds[kind](0), further[length + 20]);
        const inserted = array.slice();
        insert(inserted, length >> 1, object);
        assertSame(object, inserted[length >> 1]);
        assertEquals(length + 1, inserted.length);

        const empty = new Array(length);
        for (let i = 0; i < length; i++) assertFalse(i in empty);
      }
    }
  }
}

test();
for (const f of [push, store, slice, splice, insert, spread]) {
  %PrepareFunctionForOptimization(f);
}
test();
for (const f of [push, store, slice, splice, insert, spread]) {
  %OptimizeFunctionOnNextCall(f);
}
test();
gc();

// A NaN that has the bits of a hole becomes another one, and stays a NaN.
(function TestNaN() {
  const bits = new BigUint64Array([0xfff7fffffff7ffffn, 0x7ff8000000000001n]);
  const nans = new Float64Array(bits.buffer);
  const array = [0.5, nans[0], 1.5, nans[1]];
  for (let i = 0; i < 40; i++) array.push(nans[i & 1]);
  for (const copy of [array.slice(), [...array], array.slice(1), array]) {
    for (let i = 3; i < copy.length; i++) {
      assertTrue(i in copy);
      assertSame(NaN, copy[i]);
    }
  }
})();
