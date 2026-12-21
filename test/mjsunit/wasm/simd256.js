// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --expose-gc

// TurboFan can join two 128-bit operations into one of 256 bits. The functions
// here do the same to pairs of values, so it can do that in all of them, and
// they have to give what Liftoff's code gives.

d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');

const kValues = 12;  // Pairs of 128-bit values in memory, for each input.
const kInputA = 0, kInputB = 32 * kValues, kOutput = 1024;

const builder = new WasmModuleBuilder();
// With a declared maximum an index can't wrap around and still be in bounds.
builder.addMemory(1, 10);
builder.exportMemoryAs('memory');
const inner = builder.addStruct([makeField(kWasmI32, true)]);
const outer = builder.addStruct([makeField(wasmRefNullType(inner), true)]);
const array = builder.addArray(wasmRefNullType(inner), {mutable: true});
const gc_import = builder.addImport('m', 'gc', kSig_v_v);

const simd = (opcode) => [kSimdPrefix, ...wasmUnsignedLeb(opcode)];
// {base} is added to the parameter, {offset} is part of the instruction.
const address = (base) => base == 0 ?
    [kExprLocalGet, 0] :
    [kExprLocalGet, 0, ...wasmI32Const(base), kExprI32Add];
const load = (base, offset) =>
    [...address(base), ...simd(kExprS128LoadMem), 0,
     ...wasmUnsignedLeb(offset)];
const store = (base, offset, value) =>
    [...address(base), ...value, ...simd(kExprS128StoreMem), 0,
     ...wasmUnsignedLeb(offset)];
const shuffle = (a, b, lanes) => {
  const size = 16 / lanes.length;
  const bytes = lanes.flatMap(
      (lane) => Array.from({length: size}, (_, i) => lane * size + i));
  return [...a, ...b, ...simd(kExprI8x16Shuffle), ...bytes];
};
const binop = (opcode, a, b) => [...a, ...b, ...simd(opcode)];
const shift = (opcode, a, by) => [...a, ...wasmI32Const(by), ...simd(opcode)];
const rotate = (a, by) =>
    binop(kExprS128Or, shift(kExprI64x2ShrU, a, by),
          shift(kExprI64x2Shl, a, 64 - by));

// Each case maps two pairs of values and the half (0 or 1) to a value.
const cases = {
  rotate32: (a, b, h) => rotate(binop(kExprI64x2Add, a[h], b[h]), 32),
  rotate24: (a, b, h) => rotate(binop(kExprS128Xor, a[h], b[h]), 24),
  rotate16: (a, b, h) => rotate(binop(kExprS128Xor, a[h], b[h]), 16),
  rotate63: (a, b, h) => rotate(binop(kExprS128Xor, a[h], b[h]), 63),
  // The values are needed in the other order.
  swapped: (a, b, h) => binop(kExprI32x4Add, a[1 - h], b[h]),
  // The output has lanes of both halves of the input.
  crossed: (a, b, h) =>
      binop(kExprI32x4Sub, shuffle(a[h], a[1 - h], [1, 2]), b[h]),
  crossed_other_order: (a, b, h) =>
      binop(kExprI32x4Sub, shuffle(a[1 - h], a[h], [3, 0]), b[h]),
  shuffle_one: (a, b, h) => binop(
      kExprI16x8Add, shuffle(a[h], a[h], [3, 0, 2, 1]), b[h]),
  shuffle_two: (a, b, h) => shuffle(a[h], b[h], [0, 4, 1, 5]),
  // Only the lanes 0 and 2 of the inputs are multiplied.
  mul_even_u: (a, b, h) => binop(
      kExprI64x2ExtMulLowI32x4U, shuffle(a[h], a[h], [0, 2, 0, 2]),
      shuffle(b[h], b[h], [0, 2, 0, 2])),
  mul_even_s: (a, b, h) => binop(
      kExprI64x2ExtMulLowI32x4S, shuffle(a[h], a[h], [0, 2, 1, 3]),
      shuffle(b[h], b[h], [0, 2, 1, 3])),
  mul_mixed: (a, b, h) => binop(
      kExprI64x2ExtMulLowI32x4U, shuffle(a[h], a[h], [0, 2, 0, 2]),
      shuffle(b[h], b[h], [1, 3, 1, 3])),
  mul_pairs_of_lanes: (a, b, h) => binop(
      h ? kExprI64x2ExtMulHighI32x4S : kExprI64x2ExtMulLowI32x4S, a[0], b[0]),
  xor: (a, b, h) => binop(kExprS128Xor, a[h], b[h]),
};

// What happens between the last use of the inputs and the stores.
const cast = (local, type) =>
    [kExprLocalGet, local, kGCPrefix, kExprRefCast, type];
const effects = {
  nothing: [],
  // The slow path of a write barrier calls C++ code.
  struct_set: [
    ...cast(1, outer), ...cast(2, inner), kGCPrefix, kExprStructSet, outer, 0
  ],
  array_set: [
    ...cast(3, array), kExprI32Const, 1, ...cast(2, inner), kGCPrefix,
    kExprArraySet, array
  ],
  call: [kExprCallFunction, gc_import],
};

const kFirstLocal = 4;
const names = [];
for (const [effect_name, effect] of Object.entries(effects)) {
  for (const [name, make] of Object.entries(cases)) {
    if (effect_name != 'nothing' && name != 'xor') continue;
    // Half of the accesses are neighbours by their index, not by their offset.
    // The outputs are neighbours in some cases, and apart in the others.
    for (const distance of [16, 48]) {
      const body = [];
      for (let i = 0; i < kValues; ++i) {
        const at = (input, half) => i % 2 ?
            load(input + 32 * i + 16 * half, 0) :
            load(0, input + 32 * i + 16 * half);
        const a = [at(kInputA, 0), at(kInputA, 1)];
        const b = [at(kInputB, 0), at(kInputB, 1)];
        for (const half of [0, 1]) {
          body.push(
              ...make(a, b, half), kExprLocalSet, kFirstLocal + 2 * i + half);
        }
      }
      body.push(...effect);
      for (let i = 0; i < kValues; ++i) {
        for (const half of [0, 1]) {
          body.push(...store(
              0, kOutput + 64 * i + distance * half,
              [kExprLocalGet, kFirstLocal + 2 * i + half]));
        }
      }
      const full_name = `${name}_${effect_name}_${distance}`;
      builder.addFunction(full_name, makeSig(
          [kWasmI32, kWasmAnyRef, kWasmAnyRef, kWasmAnyRef], []))
          .addLocals(kWasmS128, 2 * kValues).addBody(body).exportFunc();
      names.push(full_name);
    }
  }
}
// All values take the last lane of one of two loaded vectors. That is a load of
// this lane. But the multiplications use the vectors themselves.
for (const [name, vectors] of [['one', [0, 0]], ['two', [0, 1]]]) {
  const vector = kFirstLocal, lanes = vector + 2, value = lanes + 2;
  const get = (local) => [kExprLocalGet, local];
  const body = [];
  for (const i of [0, 1]) {
    body.push(
        ...shuffle(
            [...load(0, 16 * i), kExprLocalTee, vector + i], get(vector + i),
            [3, 3, 3, 3]),
        kExprLocalSet, lanes + i);
  }
  const values = [
    ...[0, 0, 1, 1].map((i) => [kExprI32x4Add, i]),
    ...vectors.map((i) => [kExprI64x2ExtMulHighI32x4U, i]),
  ];
  values.forEach(([opcode, i], index) => body.push(
      ...binop(opcode, get(lanes + i), load(0, kInputB + 16 * index)),
      kExprLocalSet, value + index));
  values.forEach((_, index) => body.push(
      ...store(0, kOutput + 16 * index, get(value + index))));
  const full_name = `last_lane_of_${name}_nothing`;
  builder.addFunction(full_name, makeSig(
      [kWasmI32, kWasmAnyRef, kWasmAnyRef, kWasmAnyRef], []))
      .addLocals(kWasmS128, 4 + values.length).addBody(body).exportFunc();
  names.push(full_name);
}
builder.addFunction('newInner', makeSig([kWasmI32], [kWasmAnyRef]))
    .addBody([kExprLocalGet, 0, kGCPrefix, kExprStructNew, inner]).exportFunc();
builder.addFunction('newOuter', makeSig([], [kWasmAnyRef]))
    .addBody([kGCPrefix, kExprStructNewDefault, outer]).exportFunc();
builder.addFunction('newArray', makeSig([], [kWasmAnyRef]))
    .addBody([
      ...wasmI32Const(50000), kGCPrefix, kExprArrayNewDefault, array
    ]).exportFunc();

const exports = builder.instantiate({m: {gc}}).exports;
const input = new Uint32Array(exports.memory.buffer, 0, kOutput / 4);
const output = new Uint32Array(exports.memory.buffer, kOutput, 1024);
for (let i = 0, x = 1; i < input.length; ++i) {
  x = Math.imul(x, 1103515245) + 12345;
  input[i] = x;
}

function run(name) {
  const objects = [null, null, null];
  if (!name.includes('nothing')) {
    // Old objects that have no slots with young values yet, so that the barrier
    // has to take its slow path.
    objects[2] = exports.newArray();
    objects[0] = exports.newOuter();
    gc();
    gc();
    objects[1] = exports.newInner(5);
  }
  output.fill(0);
  exports[name](0, ...objects);
  return Array.from(output);
}

for (const name of names) {
  const expected = run(name);
  %WasmTierUpFunction(exports[name]);
  assertEquals(expected, run(name), name);
}

// The last function reads and writes at the end of the memory: the same traps,
// and the first half of the last store is there.
{
  const last = exports['xor_nothing_16'];
  const end = exports.memory.buffer.byteLength;
  const bytes = new Uint8Array(exports.memory.buffer);
  const at = end - kOutput - 64 * (kValues - 1) - 16;
  bytes.fill(0xaa, at, end);
  assertTraps(kTrapMemOutOfBounds, () => last(at));
  assertEquals(0, bytes[end - 1]);
  assertTraps(kTrapMemOutOfBounds, () => last(-16));
}
