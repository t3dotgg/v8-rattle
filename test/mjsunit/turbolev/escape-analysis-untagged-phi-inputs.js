// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbolev --turbolev-escape-analysis
// Flags: --no-maglev-range-analysis

// The double field of {o} becomes a Float64 phi when {o} is removed. One of its
// inputs untags {x}, which is a phi itself. When {x} gets untagged, that node
// goes away. Range analysis is off, as the pass that follows it would hide a
// phi that still refers to the removed node.

function branch(a, c) {
  let x;
  if (c) x = a * 0.5; else x = a * 0.25;
  const o = {d: 1.5};
  if (x > 1.25) o.d = x;
  return o.d;
}

function loop(limit, c) {
  let x = 0.5;
  while (x < limit) x = x * 1.5;
  const o = {d: 1.5};
  if (c) o.d = x;
  return o.d;
}

for (const f of [branch, loop]) {
  %PrepareFunctionForOptimization(f);
  const expected = [];
  for (let i = 0; i < 20; i++) expected.push(f(i + 0.25, i & 1));
  for (let i = 0; i < 20; i++) f(i + 0.25, i & 1);
  %OptimizeFunctionOnNextCall(f);
  for (let i = 0; i < 20; i++) assertEquals(expected[i], f(i + 0.25, i & 1));
}
