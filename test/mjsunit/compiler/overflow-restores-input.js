// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan --no-always-turbofan

// An addition or a subtraction overwrites its first operand. If only the frame
// state needs that operand after an overflow, the deoptimization exit has to
// restore it.

const kMax = 2 ** 31 - 1;
const kMin = -(2 ** 31);

const values = new Int32Array(2);
const bigValues = new BigInt64Array(2);

function clobberRegisters() {}
%NeverOptimizeFunction(clobberRegisters);

function test(f, a, b, expected) {
  const input = typeof a === 'bigint' ? bigValues : values;
  const [one, two] = typeof a === 'bigint' ? [1n, 2n] : [1, 2];
  input[0] = one;
  input[1] = two;
  %DeoptimizeFunction(f);
  %ClearFunctionFeedback(f);
  %PrepareFunctionForOptimization(f);
  f();
  f();
  %OptimizeFunctionOnNextCall(f);
  f();
  assertOptimized(f);

  input[0] = a;
  input[1] = b;
  assertEquals(expected, f());
  // Not all configurations have 64-bit additions with a check for overflows.
  if (typeof a !== 'bigint') assertUnoptimized(f);
}

// Both operands in registers.
function add() {
  return values[0] + values[1];
}
test(add, kMax, 1, 2 ** 31);
test(add, 1, kMax, 2 ** 31);
test(add, kMax, kMax, 2 ** 32 - 2);
test(add, kMin, -1, -(2 ** 31) - 1);
test(add, kMin, kMin, -(2 ** 32));

function sub() {
  return values[0] - values[1];
}
test(sub, kMin, 1, -(2 ** 31) - 1);
test(sub, 0, kMin, 2 ** 31);
test(sub, -2, kMax, -(2 ** 31) - 1);
test(sub, kMax, -1, 2 ** 31);
test(sub, kMax, kMin, 2 ** 32 - 1);

// A constant as the second operand.
function addConstant() {
  return values[0] + 7;
}
test(addConstant, kMax, 0, 2 ** 31 + 6);
test(addConstant, kMax - 6, 0, 2 ** 31);

function subConstant() {
  return values[0] - 1000000000;
}
test(subConstant, kMin, 0, -(2 ** 31) - 1000000000);

function increment() {
  let x = values[0];
  x++;
  return x;
}
test(increment, kMax, 0, 2 ** 31);

function decrement() {
  let x = values[0];
  x--;
  return x;
}
test(decrement, kMin, 0, -(2 ** 31) - 1);

// The second operand in a stack slot.
function addStackSlot() {
  const b = values[1];
  clobberRegisters();
  return values[0] + b;
}
test(addStackSlot, kMax, 1, 2 ** 31);
test(addStackSlot, kMin, kMin, -(2 ** 32));

function subStackSlot() {
  const b = values[1];
  clobberRegisters();
  return values[0] - b;
}
test(subStackSlot, kMin, 1, -(2 ** 31) - 1);

// The first operand in a stack slot.
function addToStackSlot() {
  const a = values[0];
  clobberRegisters();
  return a + values[1];
}
test(addToStackSlot, kMax, kMax, 2 ** 32 - 2);

// Both operands are the same value.
function double() {
  const a = values[0];
  return a + a;
}
test(double, kMax, 0, 2 ** 32 - 2);
test(double, kMin, 0, -(2 ** 32));

// Several variables have the restored value. The branch hasn't been taken when
// the function is optimized, so it needs nothing in optimized code.
function copies() {
  const a = values[0];
  let b = a;
  let c = a;
  b += values[1];
  if (b > 2 ** 30) return [a, b, c];
  return b;
}
test(copies, kMax, 1, [kMax, 2 ** 31, kMax]);
test(copies, kMax, kMax, [kMax, 2 ** 32 - 2, kMax]);

// The restored value is a field of an object that isn't allocated in optimized
// code.
function field() {
  const o = {x: values[0], y: 0};
  o.y = o.x + values[1];
  if (o.y > 2 ** 30) return [o.x, o.y, o];
  return o.y;
}
test(field, kMax, 2, [kMax, 2 ** 31 + 1, {x: kMax, y: 2 ** 31 + 1}]);

// The operands are needed after the operation.
function keep() {
  const a = values[0];
  const b = values[1];
  return [a - b, a, b];
}
test(keep, kMin, 3, [-(2 ** 31) - 3, kMin, 3]);

// Loops, in which the sum is in the same register in each iteration.
function sum() {
  let sum = 0;
  for (let i = 0; i < 4; i++) sum += values[i & 1];
  return sum;
}
test(sum, kMax, 0, 2 ** 32 - 2);
test(sum, 1 << 30, 5, 2 ** 31 + 10);

function difference() {
  let difference = 0;
  for (let i = 0; i < 100; i++) difference -= values[i & 1];
  return difference;
}
test(difference, 1 << 29, 1 << 28, -50 * (2 ** 29 + 2 ** 28));

function twoSums() {
  let a = 0;
  let b = 0;
  for (let i = 0; i < 100; i++) {
    a += values[0];
    b += values[1];
  }
  return [a, b];
}
test(twoSums, 1 << 28, 1, [100 * 2 ** 28, 100]);
test(twoSums, 1, -(1 << 28), [100, -100 * 2 ** 28]);

// 64 bits.
function addBigInt() {
  return bigValues[0] + bigValues[1];
}
test(addBigInt, 2n ** 63n - 1n, 1n, 2n ** 63n);
test(addBigInt, -(2n ** 63n), -(2n ** 63n), -(2n ** 64n));

function subBigInt() {
  return bigValues[0] - bigValues[1];
}
test(subBigInt, -(2n ** 63n), 1n, -(2n ** 63n) - 1n);
test(subBigInt, 0n, -(2n ** 63n), 2n ** 63n);
