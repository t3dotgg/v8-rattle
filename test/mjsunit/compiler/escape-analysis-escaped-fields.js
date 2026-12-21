// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan

function check(f, ...sizes) {
  %PrepareFunctionForOptimization(f);
  const expected = sizes.map(it => JSON.stringify(f(it)));
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < sizes.length; i++) {
    assertEquals(expected[i], JSON.stringify(f(sizes[i])));
  }
}

// One object escapes in a loop, and both change before and after that.
check(function(n) {
  const sink = [], a = {x: 0, y: 1}, b = {x: 10, y: 11};
  for (let i = 0; i < n; i++) {
    if (i & 1) a.x += i; else b.y += i;
    if (i == 5) sink.push(b);
    if (i & 2) b.x = a.x; else a.y = b.y;
  }
  return [a.x, a.y, b.x, b.y, sink];
}, 1, 5, 6, 20);

// An object escapes only through another one that escapes later.
check(function(n) {
  const inner = {x: 1}, outer = {inner: null, y: 2};
  let other = {z: 3};
  for (let i = 0; i < n; i++) {
    if (i % 3 == 0) outer.inner = inner; else inner.x += i;
    if (i % 4 == 1) other = {z: other.z + inner.x};
    outer.y = other.z;
  }
  globalThis.sink = n > 3 ? outer : null;
  return [inner.x, outer.y, other.z, sink];
}, 0, 1, 4, 17);

// The fields of an object that doesn't escape hold objects that do.
check(function(n) {
  const pair = {left: {v: 1}, right: {v: 2}};
  const all = [];
  for (let i = 0; i < n; i++) {
    const left = pair.left;
    if (i % 5 == 4) all.push(left);
    left.v += i;
    pair.left = pair.right;
    pair.right = left;
  }
  return [pair.left.v, pair.right.v, all];
}, 0, 3, 5, 12);

// Many objects at once. They are made for real when the code deoptimizes.
const many = new Function('n', 'last', `
    ${Array.from({length: 60}, (_, i) =>
        `const o${i} = {a: n + ${i}, b: ${i}, c: n, d: 0};`).join('\n')}
    for (let i = 0; i < n; i++) {
      if (i & 1) { o1.d = o59.a + i; } else { o59.d = o30.a - i; }
      o30.b = o1.d + o59.d;
    }
    const x = last.x;
    return [${Array.from({length: 60}, (_, i) =>
        `o${i}.a + o${i}.b + o${i}.c + o${i}.d`).join(', ')}, x];`);
%PrepareFunctionForOptimization(many);
const expected = [0, 1, 7].map(n => many(n, {x: 5}));
%OptimizeFunctionOnNextCall(many);
[0, 1, 7].forEach((n, i) => assertEquals(expected[i], many(n, {x: 5})));
assertOptimized(many);
[0, 1, 7].forEach((n, i) => assertEquals(expected[i], many(n, {y: 1, x: 5})));
assertUnoptimized(many);
