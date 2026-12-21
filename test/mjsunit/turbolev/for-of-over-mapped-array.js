// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbofan

// Array.prototype.map makes an array for Smis and changes its map as needed.
// A loop over that array in the same function must not expect the first map
// forever.

function settles(f, items, expected) {
  // Code that has never seen the array of an inlined map() may deoptimize, once
  // for each loop. After that the feedback has to be good enough.
  for (let i = 0; i < 4; i++) {
    %PrepareFunctionForOptimization(f);
    assertEquals(expected, f(items));
    assertEquals(expected, f(items));
    %OptimizeFunctionOnNextCall(f);
    assertEquals(expected, f(items));
    if (isOptimized(f)) break;
  }
  assertOptimized(f);
}

const items = [1, 2, 3].map(n => ({value: {n}, n, half: n / 2, name: 'n' + n}));

settles(function(items) {
  let all = 0;
  for (const it of items.map(x => x.value)) all += it.n;
  return all;
}, items, 6);

settles(function(items) {
  let all = 0;
  for (const it of items.map(x => x.n)) all += it;
  return all;
}, items, 6);

settles(function(items) {
  let all = 0;
  for (const it of items.map(x => x.half)) all += it;
  return all;
}, items, 3);

settles(function(items) {
  let all = '';
  for (const it of items.map(x => x.name)) all += it;
  return all;
}, items, 'n1n2n3');

settles(function(items) {
  let all = 0;
  for (const it of items.filter(x => x.n > 1)) all += it.n;
  return all;
}, items, 5);

settles(function(items) {
  let all = 0;
  for (const one of items.map(x => x.value)) {
    for (const [i, it] of items.map(x => x.value).entries()) {
      all += one.n * it.n + i;
    }
  }
  return all;
}, items, 45);
