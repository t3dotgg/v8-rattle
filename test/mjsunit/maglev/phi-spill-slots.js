// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --maglev --no-stress-opt

// More variables than registers, so that many phis have no register. They get
// the stack slots of their inputs if they can. Each function is compared with a
// copy of itself that is never optimized.

const kVariables = 24;
const names = Array.from({length: kVariables}, (_, i) => `v${i}`);

// The first third of the variables are integers, then doubles, then strings.
const kind = i => Math.floor(i * 3 / kVariables);
const initial = i => [`${i}`, `${i}.5`, `'${i}'`][kind(i)];
// A new value for variable {i} from its old one and from {j}, of the same kind.
const update = (i, j) => [
  `(v${i} * 3 + v${j} | 0)`,
  `(v${i} * 0.75 - v${j})`,
  `(v${j} + '${i}').slice(-6)`,
][kind(i)];
const sameKind = (i, k) => {
  const first = kind(i) * kVariables / 3;
  return first + (i + k) % (kVariables / 3);
};
const declare =
    'let ' + names.map((n, i) => `${n} = ${initial(i)}`).join(', ') + ';\n';
const all = `[${names.join(', ')}]`;

let count = 0;
function make(parameters, body) {
  // Each copy has a source of its own, or they would share one function.
  const copies = [0, 1].map(
      _ => new Function('call', ...parameters,
                        `// ${count++}\nreturn ${body}`));
  return copies;
}

function call(x) { return x; }
%NeverOptimizeFunction(call);

function check(parameters, body, inputs, last = []) {
  const [optimized, reference] =
      make([], `function(${parameters}) {\n${body}\n}`).map(it => it(call));
  %NeverOptimizeFunction(reference);
  %PrepareFunctionForOptimization(optimized);
  for (const it of inputs) assertEquals(reference(...it), optimized(...it));
  %OptimizeMaglevOnNextCall(optimized);
  for (const it of [...inputs, ...last]) {
    assertEquals(reference(...it), optimized(...it));
  }
}

// An interpreter: each step changes one variable.
{
  const cases = names.map((n, i) => `
      case ${i}: ${n} = ${update(i, sameKind(i, 3))}; break;
      case ${i + kVariables}:
        ${n} = call(${update(i, sameKind(i, 5))});
        break;`);
  const program = Array.from({length: 200}, (_, i) => i * 7 % (2 * kVariables));
  // The last program deoptimizes, and the values are read from the slots.
  const deoptimizes = [...program, 2 * kVariables, ...program];
  check(
      'program, o', `${declare}
      for (let at = 0; at < program.length; at++) {
        switch (program[at]) {${cases.join('')}
          case ${2 * kVariables}: v0 = v0 + o.x | 0; break;
        }
      }
      return ${all};`,
      [[program, {x: 1}], [[...program, 2 * kVariables], {x: 1}]],
      [[deoptimizes, {y: 1, x: 2}]]);
}

// Values go round in circles.
check(
    'n', `${declare}
    for (let i = 0; i < n; i++) {
      const a = v0, b = v8, c = v16;
      ${Array.from({length: 7}, (_, i) =>
        `v${i} = v${i + 1}; v${i + 8} = v${i + 9}; v${i + 16} = v${i + 17};`)
        .join('\n')}
      v7 = a; v15 = b; v23 = c;
      if (i % 3 == 0) { const t = v2; v2 = v5; v5 = t; }
      if (i % 5 == 0) call(i);
    }
    return ${all};`,
    [[0], [1], [2], [17], [100]]);

// The old values are needed after the merge.
check(
    'n, flag', `${declare}
    const old = [];
    for (let i = 0; i < n; i++) {
      ${names.map((n, i) => `const w${i} = ${n};`).join(' ')}
      if (i % 2 == 0) {
        ${names.map((n, i) => `${n} = ${update(i, sameKind(i, 1))};`).join(' ')}
      } else if (flag) {
        ${names.map((n, i) => `${n} = call(w${sameKind(i, 2)});`).join(' ')}
      }
      old.push(${names.map((n, i) => `w${i}, ${n}`).join(', ')});
    }
    return old;`,
    [[10, true], [10, false]]);

// The phi {p} has a register, and is spilled after its input {x} has died,
// which is after the phi was defined.
check(
    'x, flag', `
    let p = x;
    if (flag) p = call(x + 1);
    const r = x + 3;
    call(0);
    return p + r;`,
    [[1, true], [2, false], [3, true]]);

// Exceptions, and loops in loops.
check(
    'n', `${declare}
    for (let i = 0; i < n; i++) {
      try {
        ${names.map((n, i) => `
        if (i % ${i + 2} == 1) ${n} = call(${update(i, sameKind(i, 1))});`)
        .join('')}
        if (i % 4 == 3) throw i;
        for (let k = 0; k < i % 5; k++) {
          v1 = v1 + k | 0;
          v9 = v9 + 0.5;
          if (k == 3) { v17 = v18; continue; }
          v18 = call(v19);
        }
      } catch (e) {
        v2 = v2 + e | 0;
        v10 = v11;
      }
    }
    return ${all};`,
    [[0], [3], [40]]);

// Generators leave the loop and come back into it.
{
  const [optimized, reference] = make([], `function*(n) {
    ${declare}
    for (let i = 0; i < n; i++) {
      ${names.map((n, i) => `
      if (i % ${i + 2} == 1) ${n} = ${update(i, sameKind(i, 1))};`).join('')}
      if (i % 3 == 0) v3 = v3 + (yield ${all}) | 0;
    }
    return ${all};
  }`).map(it => it(call));
  const run = f => {
    const result = [], it = f(30);
    for (let k = 0, step; !(step = it.next(k)).done; k++) {
      result.push(step.value);
    }
    return result;
  };
  %NeverOptimizeFunction(reference);
  %PrepareFunctionForOptimization(optimized);
  assertEquals(run(reference), run(optimized));
  %OptimizeMaglevOnNextCall(optimized);
  assertEquals(run(reference), run(optimized));
  assertEquals(run(reference), run(optimized));
}

// Random functions.
{
  let seed = 42;
  const random = n => {
    seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff;
    return (seed >> 8) % n;
  };
  const assign = () => {
    const i = random(kVariables), j = sameKind(i, random(8));
    switch (random(4)) {
      case 0: return `v${i} = v${j};`;
      case 1: return `v${i} = call(v${j});`;
      case 2: return `{ const t = v${i}; v${i} = v${j}; v${j} = t; }`;
      default: return `v${i} = ${update(i, j)};`;
    }
  };
  let loops = 0;
  const block = depth => {
    let result = '';
    for (let k = random(4) + 1; k > 0; k--) {
      const kind = depth > 3 ? 0 : random(6);
      if (kind < 3) {
        result += assign() + '\n';
      } else if (kind == 3) {
        const condition = `(v${random(8)} & ${random(4) + 1}) == ${random(2)}`;
        result += `if (${condition}) {\n` + block(depth + 1) + '} else {\n' +
            block(depth + 1) + '}\n';
      } else if (kind == 4) {
        const n = `i${loops++}`;
        result += `for (let ${n} = 0; ${n} < ${random(6) + 1}; ${n}++) {\n` +
            block(depth + 1) +
            (random(2) ? `if (v${random(8)} % 7 == 3) break;\n` : '') +
            block(depth + 1) + '}\n';
      } else {
        result += `switch (v${random(8)} & 3) {\n` +
            [0, 1, 2].map(c => `case ${c}: ${block(depth + 1)}` +
                               (random(4) ? 'break;\n' : '')).join('') + '}\n';
      }
    }
    return result;
  };
  for (let i = 0; i < 30; i++) {
    check(
        'x', `${declare} v0 = x;
        for (let i = 0; i < 12; i++) {\n${block(0)}}
        return ${all};`,
        [[1], [2], [77]]);
  }
}
