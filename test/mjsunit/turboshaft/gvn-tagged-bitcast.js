// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --stress-compaction --max-semi-space-size=1

// The elements of small typed arrays are on the heap. Optimized code can use
// their address for several accesses, but only until a GC can move them.

const kept = new Array(1024).fill(0);

function Loop(a, b, n) {
  let sum = 0;
  for (let i = 0; i < n; i++) {
    const x = a[i & 7];
    kept[i & 1023] = {x, i};
    a[i & 7] = x + 1;
    kept[(i + 1) & 1023] = [x, i];
    b[i & 7] = b[i & 7] + a[(i + 1) & 7];
    sum = sum + b[i & 7] | 0;
  }
  return sum;
}

function StraightLine(a, b, n) {
  let sum = 0;
  for (let i = 0; i < n; i += 4) {
    a[0] = a[1] + i;
    const p = {v: a[0]};
    a[1] = a[2] + p.v;
    const q = [p, a[1]];
    a[2] = a[3] ^ i;
    kept[i & 1023] = {p, q, w: a[2]};
    a[3] = b[i & 7] + 1;
    b[i & 7] = a[3] + a[0];
    sum = sum + a[i & 3] | 0;
  }
  return sum;
}

function Branches(a, b, n) {
  let sum = 0;
  for (let i = 0; i < n; i++) {
    const x = a[i & 7];
    if (i & 4) {
      kept[i & 1023] = {x};
    } else {
      sum = sum + b[i & 7] | 0;
    }
    a[i & 7] = x + 1;
    if (i & 8) {
      b[i & 7] = a[(i + 1) & 7];
      kept[(i + 9) & 1023] = "x" + x;
    }
    sum = sum + b[i & 7] + a[i & 7] | 0;
    b[(i + 2) & 7] = sum;
  }
  return sum;
}

function Run(f, length, n) {
  const a = Int32Array.from({length}, (_, i) => i * 37 - 60);
  const b = Int32Array.from({length}, (_, i) => i * 11);
  return [f(a, b, n), ...a.slice(0, 8), ...b.slice(0, 8)];
}

for (const f of [Loop, StraightLine, Branches]) {
  %PrepareFunctionForOptimization(f);
  Run(f, 8, 50);
  Run(f, 40, 50);
  %OptimizeFunctionOnNextCall(f);
  // The elements of the longer arrays are off the heap, so they never move.
  const expected = Run(f, 40, 50000);
  for (let i = 0; i < 3; i++) {
    assertEquals(expected, Run(f, 8, 50000));
  }
}
