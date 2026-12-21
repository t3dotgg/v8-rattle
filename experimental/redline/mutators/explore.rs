// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/explore.cc, experimental/redline/mutators/explore.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow_expr, assign, await_, bigint, binary, block, bool_, break_, call, call_method, expr_stmt, for_in,
    for_of, id, if_, index, let_, logical, make, member, null, num, str_, try_, unary, undefined, update,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, Variable, js_type};
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, CallExpression, Expression, Identifier, LogicalOp, Node, Statement, StringLiteral,
    TryStatement, UnaryOp, UpdateOp, VariableKind, operator_text, operator_text_binary_op, operator_text_logical_op,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::is_identifier_name;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::imports::strtod;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::unordered_map;
use crate::lib::algorithm::{find_ptr_wrap_iter, stable_sort};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{add_str_copy, add_string_copy, add_string_string_copy, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::unordered_map::UnorderedMapAction;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBuilderSlot, vector};
use rt::{Place as _, Ptr, Text as _};

// The runtime-assisted "Explore" mutator, after Fuzzilli's ExplorationMutator.
//
// Static type guesses only go so far: for most variables the fuzzer does not
// know which properties and methods exist, and it never knows about objects
// coming from builtins it has no model of (d8.test.*, Intl, user classes,
// ...). Exploration asks the target instead:
//
//  1. Mutate(): inserts a few probes `__redline_explore("eN", v, [args])`
//     (wrapped in try/catch) at random statement positions, each exploring
//     one visible variable `v` with a few other visible variables and
//     literals as potential arguments. The probes are described in
//     MutationContext::probes.
//  2. The worker executes the instrumented program with kExploreRuntime
//     prepended. At runtime the probe inspects the value (typeof, property
//     names along the prototype chain, function arity, ...) picks an action
//     that makes sense for it (call a method, load/store a property, call or
//     construct a function, arithmetic/comparison for primitives, iterate,
//     ...), performs it to check that it does not throw, and reports it as
//     one JSON line "EXPLORE_ACTION: {...}" on the fuzzout channel.
//  3. ApplyExploreActions() replaces every probe that reported an action by
//     ordinary code performing exactly that action (`let rN = v.m(a, b);`),
//     and removes the probes that reported nothing. The result is a normal,
//     deterministic program that is executed and evaluated as usual.
//
// One exploration therefore costs one extra execution.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreArg {
    pub kind: ExploreArgKind,
    /// variable name, number/bigint digits or string value
    pub text: string,
    /// boolean value
    pub flag: bool,
}

impl ExploreArg {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: ExploreArgKind::Undefined, text: string::new(), flag: false } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { kind: other.kind, text: string::new_copy(other.text.p()), flag: other.flag }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { kind: other.kind, text: string::new_move(other.text.p()), flag: other.flag }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.text.destroy(); }
}

rt::forward!(ExploreArg as NewWithZone<Ptr<ExploreArg>, false, (), (), (), false>: new(other: Ptr<ExploreArg>) -> Self = Self::new_copy);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExploreArgKind {
    Variable,
    Number,
    String,
    Boolean,
    BigInt,
    Undefined,
    Null,
}

impl rt::Destroy for ExploreArg {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreArg) { ExploreArg::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreProbe {
    /// "e<N>"/"p<N>", unique within the program
    pub id: string,
    /// explored/probed variable
    pub variable: string,
    pub args: vector<ExploreArg, allocator<ExploreArg>>,
    /// the probe sits in an async function
    pub can_await: bool,
}

impl ExploreProbe {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { id: string::new(), variable: string::new(), args: vector::new(), can_await: false }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            id: string::new_move(other.id.p()),
            variable: string::new_move(other.variable.p()),
            args: vector::new_move(other.args.p()),
            can_await: other.can_await,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.args.destroy_2();
        self.variable.destroy();
        self.id.destroy();
    }
}

rt::forward!(ExploreProbe as NewWithZone<Ptr<ExploreProbe>, false, (), (), (), false>: new(other: Ptr<ExploreProbe>) -> Self = Self::new_move);

impl rt::Destroy for ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreProbe) { ExploreProbe::destroy(&*this) }
}

/// A mutator in two halves: Mutate() only instruments the tree (and fills
/// MutationContext::probes); the worker runs the instrumented program with
/// runtime() prepended and hands the target's fuzzout to Apply(), which
/// turns the probes into ordinary code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutator {
    pub base: Mutator,
}

rt::derives!(RuntimeAssistedMutator, base: Mutator);

impl RuntimeAssistedMutator {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<string>, p2: string_view, p3: f64, p4: bool, p5: i32) {
        Mutator::construct(self, p1, p2, p3, p4, p5);
        self.m().vptr = Ptr::new(rt::table!(RUNTIME_ASSISTED_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    #[inline]
    pub unsafe fn runtime_assisted(&self) -> bool { true }

    /// JavaScript prepended to the instrumented program.
    #[inline(always)]
    pub unsafe fn runtime(&self) -> string_view {
        ((*self.p().cast::<Ptr<RuntimeAssistedMutatorVtable>>()).runtime)(self.p().raw())
    }

    /// Rewrites the probes according to `fuzzout`. Returns the number of probes
    /// turned into code (0: nothing useful happened; the mutation is a no-op).
    /// Probes without an answer are removed. `detail` gets a short description.
    #[inline(always)]
    pub unsafe fn apply(
        &self,
        builder: Ptr<Builder>,
        probes: Ptr<vector<ExploreProbe, allocator<ExploreProbe>>>,
        fuzzout: Ptr<string>,
        ctx: Ptr<MutationContext>,
        detail: Ptr<string>,
    ) -> i32 {
        ((*self.p().cast::<Ptr<RuntimeAssistedMutatorVtable>>()).apply)(
            self.p().raw(),
            builder.raw(),
            probes.raw(),
            fuzzout.raw(),
            ctx.raw(),
            detail.raw(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutatorVtable {
    pub destroy: unsafe fn(*mut RuntimeAssistedMutator),
    pub delete: unsafe fn(*mut RuntimeAssistedMutator),
    pub description: unsafe fn(*const RuntimeAssistedMutator) -> string_view,
    pub mutate: unsafe fn(*mut RuntimeAssistedMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const RuntimeAssistedMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut RuntimeAssistedMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const RuntimeAssistedMutator) -> string_view,
    pub apply: unsafe fn(
        *mut RuntimeAssistedMutator,
        *mut Builder,
        *const vector<ExploreProbe, allocator<ExploreProbe>>,
        *const string,
        *mut MutationContext,
        *mut string,
    ) -> i32,
}

pub static RUNTIME_ASSISTED_MUTATOR_VTABLE: rt::Const<(rt::VTable<RuntimeAssistedMutatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RuntimeAssistedMutatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
            mutate: |p0, p1, p2| rt::pure_virtual(),
            runtime_assisted: |p0| unsafe { (*p0).runtime_assisted() },
            set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
            runtime: |p0| rt::pure_virtual(),
            apply: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutator {
    pub base: RuntimeAssistedMutator,
}

rt::derives!(ExploreMutator, base: RuntimeAssistedMutator);

impl ExploreMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExploreMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { RuntimeAssistedMutator::destroy(self); }
}

/// Name of the runtime helper function the probes call.
pub static PROBE_FUNCTION: rt::Const<string_view> = rt::Const::new(string_view::of(c"__redline_explore"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutatorVtable {
    pub destroy: unsafe fn(*mut ExploreMutator),
    pub delete: unsafe fn(*mut ExploreMutator),
    pub description: unsafe fn(*const ExploreMutator) -> string_view,
    pub mutate: unsafe fn(*mut ExploreMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ExploreMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut ExploreMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ExploreMutator) -> string_view,
    pub apply: unsafe fn(
        *mut ExploreMutator,
        *mut Builder,
        *const vector<ExploreProbe, allocator<ExploreProbe>>,
        *const string,
        *mut MutationContext,
        *mut string,
    ) -> i32,
}

pub static EXPLORE_MUTATOR_VTABLE: rt::Const<(rt::VTable<ExploreMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExploreMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut RuntimeAssistedMutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
        runtime: |p0| unsafe { (*p0).runtime() },
        apply: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).apply(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
        },
    },
},));

/// ---------------------------------------------------------------------------
/// The runtime side. Everything the helper needs from the builtins is
/// captured up front because the program under test may have replaced them.
/// Actions are reported as "EXPLORE_ACTION: <json>" lines on the fuzzout
/// channel (redline('REDLINE_PRINT', ...)). Failures: "EXPLORE_FAILURE:
/// <id>". Argument descriptors: {"a": i} the i-th probe argument, {"n": "7"}
/// a number, {"s": "x"} a string, {"bi": "7"} a bigint, {"b": true},
/// {"u": 1} undefined, {"f": 1} a fresh identity-like callback.
pub static EXPLORE_RUNTIME: rt::Const<[i8; 14510]> = rt::Const::new(rt::chars(b"const __redline_explore = (function() {\n  const ObjectGetOwnPropertyNames = Object.getOwnPropertyNames;\n  const ObjectGetPrototypeOf = Object.getPrototypeOf;\n  const ObjectPrototype = Object.prototype;\n  const FunctionPrototype = Function.prototype;\n  const ReflectApply = Reflect.apply;\n  const ReflectConstruct = Reflect.construct;\n  const ArrayPush = Array.prototype.push;\n  const JSONStringify = JSON.stringify;\n  const NumberIsInteger = Number.isInteger;\n  const NumberIsFinite = Number.isFinite;\n  const NumberIsNaN = Number.isNaN;\n  const MathFloor = Math.floor;\n  const SymbolIterator = Symbol.iterator;\n  const StringCharCodeAt = String.prototype.charCodeAt;\n  const emit = typeof redline === 'function' ? function(s) { redline('REDLINE_PRINT', s); }\n                                              : function(s) {};\n  function push(a, v) { ReflectApply(ArrayPush, a, [v]); }\n\n  let rngState = 1;\n  function reseed(s) { rngState = (s >>> 0) || 1; }\n  function random() {\n    let x = rngState;\n    x ^= x << 13; x >>>= 0;\n    x ^= x >>> 17;\n    x ^= x << 5; x >>>= 0;\n    rngState = x;\n    return x / 4294967296;\n  }\n  function randomInt(n) { return MathFloor(random() * n); }\n  function pick(a) { return a[randomInt(a.length)]; }\n  function chance(p) { return random() < p; }\n  function hashString(s) {\n    let h = 2166136261;\n    for (let i = 0; i < s.length; i++) {\n      h ^= ReflectApply(StringCharCodeAt, s, [i]);\n      h = (h * 16777619) >>> 0;\n    }\n    return h;\n  }\n\n  const results = {__proto__: null};\n  let exploring = false;\n  let args = [];\n  let canAwait = false;\n  let mutable = false;\n\n  const INTEGERS = [0, 1, -1, 2, 3, 7, 8, 16, 31, 32, 64, 100, 127, 128, 255, 256, 1000,\n                    1023, 1024, 4096, 65535, 65536, 1073741823, 2147483647, 2147483648,\n                    4294967295, 4294967296, 9007199254740991, -2147483648];\n  const NUMBERS = [0.5, -0.0, 1.5, 1e6, 1e-6, 3.14, 1e21, 1e300, NaN, Infinity, -Infinity];\n  const STRINGS = ['', 'a', 'abc', 'length', '0', '1', 'x', 'constructor', 'valueOf', 'toString',\n                   'undefined', '\\u0000', 'ab\\u{1F600}'];\n  const PROPERTY_NAMES = ['a', 'b', 'c', 'x', 'y', 'foo', 'bar', 'length', 'name', 'value',\n                          'valueOf', 'toString', 'then', 'next', 'done', '0', '1', '2', '100',\n                          '-1', '4294967295', 'size', 'key'];\n  const CALLBACK_METHODS = ['map', 'filter', 'forEach', 'reduce', 'reduceRight', 'sort', 'find',\n                            'findIndex', 'findLast', 'findLastIndex', 'some', 'every', 'flatMap',\n                            'then', 'catch', 'finally', 'replace', 'replaceAll', 'toSorted',\n                            'groupBy', 'from', 'register', 'addEventListener', 'take', 'drop'];\n  const ARITHMETIC = ['+', '-', '*', '/', '%', '**'];\n  const BITWISE = ['|', '&', '^', '<<', '>>', '>>>'];\n  const COMPARISONS = ['==', '===', '!=', '!==', '<', '<=', '>', '>='];\n  const UNARY = ['-', '+', '!', '~', 'typeof', 'void'];\n\n  function isObject(v) { return typeof v === 'object' && v !== null; }\n  function isFunction(v) { return typeof v === 'function'; }\n  function includes(a, v) { for (let i = 0; i < a.length; i++) if (a[i] === v) return true; return false; }\n\n  // --- inputs ---------------------------------------------------------------\n  function argInput(i) { return {a: i}; }\n  function randomArgument() {\n    if (args.length === 0) return {u: 1};\n    return argInput(randomInt(args.length));\n  }\n  function findArgument(predicate) {\n    for (let i = 0; i < args.length; i++) {\n      let ok = false;\n      try { ok = predicate(args[i]); } catch (e) {}\n      if (ok) return argInput(i);\n    }\n    return null;\n  }\n  function randomNumberInput() {\n    return findArgument(x => typeof x === 'number') ||\n           (chance(0.7) ? {n: '' + pick(INTEGERS)} : {n: '' + pick(NUMBERS)});\n  }\n  function randomIntegerInput(lo, hi) {\n    return findArgument(x => NumberIsInteger(x) && x >= lo && x < hi) ||\n           {n: '' + (lo + randomInt(hi - lo))};\n  }\n  function randomBigintInput() {\n    return findArgument(x => typeof x === 'bigint') || {bi: '' + pick(INTEGERS)};\n  }\n  function randomStringInput() {\n    return findArgument(x => typeof x === 'string') || {s: pick(STRINGS)};\n  }\n  function anyInput() {\n    const r = random();\n    if (r < 0.6 && args.length > 0) return randomArgument();\n    if (r < 0.75) return {n: '' + pick(INTEGERS)};\n    if (r < 0.85) return {s: pick(STRINGS)};\n    if (r < 0.9) return {b: chance(0.5)};\n    if (r < 0.95) return {f: 1};\n    return {u: 1};\n  }\n  function argumentsFor(name, count) {\n    const inputs = [];\n    const wantsCallback = includes(CALLBACK_METHODS, name);\n    for (let i = 0; i < count; i++) {\n      if (i === 0 && wantsCallback && chance(0.8)) push(inputs, {f: 1});\n      else push(inputs, anyInput());\n    }\n    return inputs;\n  }\n  function valueOf(input) {\n    if ('a' in input) return args[input.a];\n    if ('n' in input) return +input.n;\n    if ('s' in input) return input.s;\n    if ('bi' in input) return BigInt(input.n === undefined ? input.bi : input.n);\n    if ('b' in input) return input.b;\n    if ('f' in input) return function(a, b) { return a; };\n    return undefined;\n  }\n  function valuesOf(inputs) {\n    const out = [];\n    for (let i = 0; i < inputs.length; i++) push(out, valueOf(inputs[i]));\n    return out;\n  }\n\n  // --- introspection -------------------------------------------------------\n  function propertyNames(o, skipOwn) {\n    const names = [];\n    const seen = {__proto__: null};\n    let depth = 0;\n    let p = o;\n    // Large arrays/typed arrays: enumerating every index is slow and\n    // pointless; start at the prototype.\n    if (skipOwn) { try { p = ObjectGetPrototypeOf(o); } catch (e) { return names; } }\n    for (; p !== null && p !== undefined && depth < 6; depth++) {\n      if ((p === ObjectPrototype || p === FunctionPrototype) && !chance(0.15)) break;\n      let own;\n      try { own = ObjectGetOwnPropertyNames(p); } catch (e) { break; }\n      for (let i = 0; i < own.length; i++) {\n        const n = own[i];\n        if (n === '__proto__' || n === 'caller' || n === 'callee' || n === 'arguments') continue;\n        if (n === 'constructor' && !chance(0.1)) continue;\n        if (seen[n]) continue;\n        seen[n] = true;\n        push(names, n);\n      }\n      try { p = ObjectGetPrototypeOf(p); } catch (e) { break; }\n    }\n    return names;\n  }\n  function looksLikeConstructor(f) {\n    let name;\n    try { name = f.name; } catch (e) { return false; }\n    if (typeof name !== 'string' || name.length === 0) return chance(0.1);\n    const c = ReflectApply(StringCharCodeAt, name, [0]);\n    return (c >= 65 && c <= 90) ? chance(0.9) : chance(0.1);\n  }\n  function arity(f) {\n    let n;\n    try { n = f.length; } catch (e) { return 0; }\n    if (!NumberIsInteger(n) || n < 0 || n > 8) return 1;\n    return n;\n  }\n\n  // --- action selection ----------------------------------------------------\n  function exploreObject(o) {\n    const r = random();\n    let length = -1;\n    try { if (NumberIsInteger(o.length) && o.length >= 0) length = o.length; } catch (e) {}\n    if (length > 0 && r < 0.2) {\n      const index = randomIntegerInput(0, length + 1);\n      return chance(0.5) ? {op: 'getElem', index: index}\n                         : {op: 'setElem', index: index, args: [anyInput()]};\n    }\n    let iterable = false;\n    try { iterable = isFunction(o[SymbolIterator]); } catch (e) {}\n    if (iterable && r < 0.3) return chance(0.7) ? {op: 'iterate'} : {op: 'keys'};\n    let thenable = false;\n    try { thenable = isFunction(o.then); } catch (e) {}\n    if (thenable && canAwait && r < 0.5) return {op: 'await'};\n    const names = propertyNames(o, length > 200);\n    if (names.length === 0 || r > 0.9) {\n      return {op: 'setProp', name: pick(PROPERTY_NAMES), args: [anyInput()]};\n    }\n    const name = pick(names);\n    let value;\n    try { value = o[name]; } catch (e) { return {op: 'getProp', name: name}; }\n    if (isFunction(value)) {\n      const inputs = argumentsFor(name, arity(value));\n      const construct = looksLikeConstructor(value);\n      return {op: construct ? 'constructMethod' : 'callMethod', name: name, args: inputs};\n    }\n    const r2 = random();\n    if (r2 < 0.55) return {op: 'getProp', name: name};\n    if (r2 < 0.85) return {op: 'setProp', name: name, args: [anyInput()]};\n    return {op: 'setProp', name: pick(PROPERTY_NAMES), args: [anyInput()]};\n  }\n  function exploreFunction(f) {\n    if (chance(0.4)) return exploreObject(f);\n    const inputs = argumentsFor(f.name, arity(f));\n    return {op: looksLikeConstructor(f) ? 'construct' : 'call', args: inputs};\n  }\n  function exploreNumber(n) {\n    const r = random();\n    if (r < 0.15) return exploreObject(new Number(n));\n    if (r < 0.3) {\n      if (NumberIsNaN(n) || !NumberIsFinite(n)) return {op: 'unary', operator: pick(UNARY)};\n      return {op: 'compare', operator: pick(COMPARISONS), args: [randomNumberInput()]};\n    }\n    if (r < 0.45) return {op: 'unary', operator: pick(UNARY)};\n    if (r < 0.55 && mutable) return {op: 'update', operator: chance(0.5) ? '++' : '--'};\n    if (r < 0.75) return {op: 'binary', operator: pick(BITWISE), args: [randomIntegerInput(0, 64)]};\n    return {op: 'binary', operator: pick(ARITHMETIC), args: [randomNumberInput()]};\n  }\n  function exploreBigint(b) {\n    const r = random();\n    if (r < 0.15) return exploreObject(Object(b));\n    if (r < 0.35) return {op: 'compare', operator: pick(COMPARISONS), args: [randomBigintInput()]};\n    if (r < 0.5) return {op: 'unary', operator: chance(0.5) ? '-' : '~'};\n    const ops = ['+', '-', '*', '/', '%', '**', '|', '&', '^', '<<', '>>'];\n    return {op: 'binary', operator: pick(ops), args: [randomBigintInput()]};\n  }\n  function exploreString(s) {\n    const r = random();\n    if (r < 0.1) return {op: 'compare', operator: pick(['==', '===', '<', '>']), args: [randomStringInput()]};\n    if (r < 0.2) return {op: 'binary', operator: '+', args: [anyInput()]};\n    if (r < 0.3 && s.length > 0) return {op: 'getElem', index: randomIntegerInput(0, s.length)};\n    return exploreObject(new String(s));\n  }\n  function exploreBoolean(b) {\n    const r = random();\n    if (r < 0.3) return {op: 'unary', operator: '!'};\n    return {op: 'logical', operator: pick(['&&', '||']), args: [randomArgument()]};\n  }\n  function exploreNullish(v) {\n    return chance(0.7) ? {op: 'logical', operator: '??', args: [randomArgument()]}\n                       : {op: 'compare', operator: pick(['==', '===']), args: [anyInput()]};\n  }\n  function exploreSymbol(s) {\n    return chance(0.5) ? {op: 'getProp', name: 'description'}\n                       : {op: 'callMethod', name: 'toString', args: []};\n  }\n  function chooseAction(v) {\n    if (v === null || v === undefined) return exploreNullish(v);\n    switch (typeof v) {\n      case 'object': return exploreObject(v);\n      case 'function': return exploreFunction(v);\n      case 'number': return exploreNumber(v);\n      case 'bigint': return exploreBigint(v);\n      case 'string': return exploreString(v);\n      case 'boolean': return exploreBoolean(v);\n      case 'symbol': return exploreSymbol(v);\n      default: return exploreObject(Object(v));\n    }\n  }\n\n  // --- action execution (validation) ---------------------------------------\n  function perform(action, v) {\n    const a = action.args ? valuesOf(action.args) : [];\n    switch (action.op) {\n      case 'callMethod': return ReflectApply(v[action.name], v, a);\n      case 'constructMethod': return ReflectConstruct(v[action.name], a);\n      case 'getProp': return v[action.name];\n      case 'setProp': v[action.name] = a[0]; return;\n      case 'getElem': return v[valueOf(action.index)];\n      case 'setElem': v[valueOf(action.index)] = a[0]; return;\n      case 'call': return ReflectApply(v, undefined, a);\n      case 'construct': return ReflectConstruct(v, a);\n      case 'binary':\n        switch (action.operator) {\n          case '+': return v + a[0]; case '-': return v - a[0]; case '*': return v * a[0];\n          case '/': return v / a[0]; case '%': return v % a[0]; case '**': return v ** a[0];\n          case '|': return v | a[0]; case '&': return v & a[0]; case '^': return v ^ a[0];\n          case '<<': return v << a[0]; case '>>': return v >> a[0]; case '>>>': return v >>> a[0];\n        }\n        return;\n      case 'compare':\n        switch (action.operator) {\n          case '==': return v == a[0]; case '===': return v === a[0];\n          case '!=': return v != a[0]; case '!==': return v !== a[0];\n          case '<': return v < a[0]; case '<=': return v <= a[0];\n          case '>': return v > a[0]; case '>=': return v >= a[0];\n        }\n        return;\n      case 'unary':\n        switch (action.operator) {\n          case '-': return -v; case '+': return +v; case '!': return !v; case '~': return ~v;\n          case 'typeof': return typeof v; case 'void': return void v;\n        }\n        return;\n      case 'update': return action.operator === '++' ? v + 1 : v - 1;\n      case 'logical':\n        switch (action.operator) {\n          case '&&': return v && a[0]; case '||': return v || a[0]; case '??': return v ?? a[0];\n        }\n        return;\n      case 'iterate': { let n = 0; for (const x of v) { if (++n > 100) break; } return; }\n      case 'keys': { let n = 0; for (const k in v) { if (++n > 100) break; } return; }\n      case 'await': return;\n    }\n  }\n\n  function explore(id, v, probeArgs, flags, seed) {\n    if (exploring) return;\n    exploring = true;\n    try {\n      args = probeArgs;\n      canAwait = (flags & 1) !== 0;\n      mutable = (flags & 2) !== 0;\n      let action = results[id];\n      if (action === undefined) {\n        reseed(hashString(id) ^ seed);\n        for (let attempt = 0; attempt < 4 && action === undefined; attempt++) {\n          const candidate = chooseAction(v);\n          let ok = true;\n          try { perform(candidate, v); } catch (e) { ok = false; }\n          if (ok) action = candidate;\n        }\n        if (action === undefined) {\n          results[id] = null;\n          emit('EXPLORE_FAILURE: ' + id);\n        } else {\n          action.id = id;\n          results[id] = action;\n          emit('EXPLORE_ACTION: ' + JSONStringify(action));\n        }\n      } else if (action !== null) {\n        try { perform(action, v); } catch (e) {}\n      }\n    } catch (e) {\n      try { emit('EXPLORE_ERROR: ' + id + ' ' + e); } catch (e2) {}\n    }\n    exploring = false;\n  }\n  return explore;\n})();\ntry { %NeverOptimizeFunction(__redline_explore); } catch (e) {}\n"));

pub const MAX_PROBES: i32 = 3;

pub unsafe fn is_boring(v: Ptr<Variable>) -> bool {
    // Exploring `arguments`/`undefined`-like names makes little sense.
    eq(v.name, string_view::of(c"arguments"))
        || eq(v.name, string_view::of(c"undefined"))
        || eq(v.name, string_view::of(c"NaN"))
        || eq(v.name, string_view::of(c"Infinity"))
}

/// Prefers variables whose static type is unknown or object-like: those are
/// the ones where runtime inspection adds the most information.
pub unsafe fn explore_weight(v: Ptr<Variable>) -> f64 {
    match v.type_ {
        js_type::UNKNOWN | js_type::OBJECT | js_type::CLASS | js_type::FUNCTION => 4.0,
        js_type::ARRAY
        | js_type::TYPED_ARRAY
        | js_type::MAP
        | js_type::SET
        | js_type::PROMISE
        | js_type::REGEXP
        | js_type::ARRAY_BUFFER
        | js_type::DATE
        | js_type::ERROR
        | js_type::DATA_VIEW
        | js_type::SHARED_ARRAY_BUFFER
        | js_type::WEAK_MAP
        | js_type::WEAK_SET
        | js_type::WEAK_REF
        | js_type::FINALIZATION_REGISTRY
        | js_type::ITERATOR
        | js_type::DISPOSABLE_STACK
        | js_type::ASYNC_DISPOSABLE_STACK
        | js_type::TEMPORAL_INSTANT
        | js_type::TEMPORAL_DURATION
        | js_type::TEMPORAL_PLAIN_DATE
        | js_type::TEMPORAL_PLAIN_TIME
        | js_type::TEMPORAL_PLAIN_DATE_TIME
        | js_type::TEMPORAL_PLAIN_YEAR_MONTH
        | js_type::TEMPORAL_PLAIN_MONTH_DAY
        | js_type::TEMPORAL_ZONED_DATE_TIME
        | js_type::INTL_LOCALE => 2.0,
        _ => 1.0,
    }
}

pub unsafe fn literal_for(t: Ptr<Tree>, arg: Ptr<ExploreArg>) -> Ptr<Expression> {
    match arg.kind {
        ExploreArgKind::Variable => id(t, arg.text.to_basic_string_view()).cast(),
        ExploreArgKind::Number => num(t, strtod(arg.text.c_str().raw(), ptr::null_mut())).cast(),
        ExploreArgKind::String => str_(t, arg.text.to_basic_string_view()).cast(),
        ExploreArgKind::Boolean => bool_(t, arg.flag).cast(),
        ExploreArgKind::BigInt => bigint(t, arg.text.to_basic_string_view()).cast(),
        ExploreArgKind::Null => null(t).cast(),
        ExploreArgKind::Undefined => undefined(t).cast(),
    }
}

/// The statement `try { __redline_explore("id", v, [args], flags, seed); } catch
/// (e) {}`.
pub unsafe fn make_explore_probe(
    t: Ptr<Tree>,
    probe: Ptr<ExploreProbe>,
    mutable_variable: bool,
    seed: u32,
) -> Ptr<Statement> {
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    args.reserve(probe.args.size());
    for arg in rt::each(probe.args.begin().__i, probe.args.end().__i) {
        args.push_back_move(literal_for(t, arg));
    }
    let flags: i32 = if probe.can_await { 1 } else { 0 } | if mutable_variable { 2 } else { 0 };
    RuntimeAssistedMutator::make_probe(
        t,
        *PROBE_FUNCTION.p(),
        probe,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                array(t, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast(),
                num(t, flags as f64).cast(),
                num(t, seed as f64).cast(),
            ])))
            .0,
        ),
    )
}

// --- applying actions -------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action {
    pub id: string,
    pub op: string,
    pub name: string,
    /// operator
    pub op_text: string,
    pub index: JsonValue,
    pub args: vector<JsonValue, allocator<JsonValue>>,
}

impl Action {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().id = string::new();
        self.m().op = string::new();
        self.m().name = string::new();
        self.m().op_text = string::new();
        self.m().index = JsonValue::new();
        self.m().args = vector::<JsonValue, allocator<JsonValue>>::new();
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.id.assign_move(other.id.p());
        self.op.assign_move(other.op.p());
        self.name.assign_move(other.name.p());
        self.op_text.assign_move(other.op_text.p());
        self.index.assign_move(other.index.p());
        self.args.assign_move_move(other.args.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.args.destroy_2();
        self.index.destroy();
        self.op_text.destroy();
        self.name.destroy();
        self.op.destroy();
        self.id.destroy();
    }
}

impl rt::Destroy for Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action) { Action::destroy(&*this) }
}

pub unsafe fn parse_action(json: Ptr<JsonValue>, action: Ptr<Action>) -> bool {
    if !json.is_object() {
        return false;
    }
    {
        rt::object!(
            string,
            t = json.get_string(
                string_view::of(c"id"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        action.id.assign_move(t);
    }
    {
        rt::object!(
            string,
            t = json.get_string(
                string_view::of(c"op"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        action.op.assign_move(t);
    }
    {
        rt::object!(
            string,
            t = json.get_string(
                string_view::of(c"name"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        action.name.assign_move(t);
    }
    {
        rt::object!(
            string,
            t = json.get_string(
                string_view::of(c"operator"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        action.op_text.assign_move(t);
    }
    action.index.assign(json.get(string_view::of(c"index")));
    let args = json.get(string_view::of(c"args"));
    if args.is_array() {
        let range = args.as_array();
        for a in rt::each(range.begin().__i, range.end().__i) {
            action.args.push_back_copy_2(a);
        }
    }
    !action.id.empty() && !action.op.empty()
}

/// Maps an argument descriptor to an expression; nullptr if malformed.
pub unsafe fn expression_for(b: Ptr<Builder>, probe: Ptr<ExploreProbe>, input: Ptr<JsonValue>) -> Ptr<Expression> {
    let t = b.tree();
    if !input.is_object() {
        return Ptr::null();
    }
    if input.has(string_view::of(c"a")) {
        let i = input.get_int(string_view::of(c"a"), -1);
        if i < 0 || i as usize >= probe.args.size() {
            return Ptr::null();
        }
        return literal_for(t, probe.args.index(i as usize));
    }
    if input.has(string_view::of(c"n")) {
        rt::object!(string, t_2 = input.get_string(string_view::of(c"n"), string_view::of(c"0")));
        return num(t, strtod(t_2.c_str().raw(), ptr::null_mut())).cast();
    }
    if input.has(string_view::of(c"s")) {
        rt::object!(
            string,
            t_2 = input.get_string(
                string_view::of(c"s"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        return str_(t, t_2.to_basic_string_view()).cast();
    }
    if input.has(string_view::of(c"bi")) {
        rt::object!(string, t_2 = input.get_string(string_view::of(c"bi"), string_view::of(c"0")));
        return bigint(t, t_2.to_basic_string_view()).cast();
    }
    if input.has(string_view::of(c"b")) {
        return bool_(t, input.get_bool(string_view::of(c"b"), false)).cast();
    }
    if input.has(string_view::of(c"f")) {
        let p0 = b.fresh_name(string_view::of(c"p"));
        let p1 = b.fresh_name(string_view::of(c"p"));
        return arrow_expr(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p0, p1]))).0),
            id(t, p0).cast(),
            false,
        )
        .cast();
    }
    undefined(t).cast()
}

pub unsafe fn op_from_text_binary_op(text: Ptr<string>, out: Ptr<BinaryOp>, first: BinaryOp, last: BinaryOp) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = BinaryOp::from_raw(i as u8);
        if eq_str(text, operator_text_binary_op(op)) {
            *out.m() = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn op_from_text_logical_op(
    text: Ptr<string>,
    out: Ptr<LogicalOp>,
    first: LogicalOp,
    last: LogicalOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = LogicalOp::from_raw(i as u8);
        if eq_str(text, operator_text_logical_op(op)) {
            *out.m() = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn op_from_text_unary_op(text: Ptr<string>, out: Ptr<UnaryOp>, first: UnaryOp, last: UnaryOp) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = UnaryOp::from_raw(i as u8);
        if eq_str(text, operator_text(op)) {
            *out.m() = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn access(t: Ptr<Tree>, object: Ptr<Expression>, name: Ptr<string>) -> Ptr<Expression> {
    if is_identifier_name(name.to_basic_string_view()) {
        return member(t, object, name.to_basic_string_view()).cast();
    }
    index(t, object, str_(t, name.to_basic_string_view()).cast()).cast()
}

/// Builds the statements for `action` on `probe.variable`; empty if the
/// action cannot be expressed (malformed or not applicable).
pub unsafe fn statements_for(
    ret: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    b: Ptr<Builder>,
    probe: Ptr<ExploreProbe>,
    action: Ptr<Action>,
    describe: Ptr<string>,
) {
    let t = b.tree();
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    let var = move || id(t, probe.variable.to_basic_string_view());
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for a in rt::each(action.args.begin().__i, action.args.end().__i) {
        let e = expression_for(b, probe, a);
        if e.is_null() {
            core::mem::forget(_out);
            return;
        }
        args.push_back_copy(e);
    }
    let result = move |value: Ptr<Expression>| {
        ret.push_back_move(let_(t, b.fresh_name(string_view::of(c"r")), value).cast());
    };
    let op = action.op.p();
    {
        rt::object!(string, t_2 = add_string_copy(probe.variable.p(), c" ".p()));
        rt::object!(string, t_3 = add_string_string_copy(t_2, op));
        describe.assign_move(t_3);
    }
    if eq_str(op, c"callMethod".p()) || eq_str(op, c"constructMethod".p()) {
        if action.name.empty() {
            core::mem::forget(_out);
            return;
        }
        {
            rt::object!(string, t_3 = add_str_copy(c" ".p(), action.name.p()));
            describe.add_assign(t_3);
        }
        let callee = access(t, var().cast(), action.name.p());
        rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        rt::temp!(t_3, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        result(if eq_str(op, c"callMethod".p()) {
            *t_2.p().m() = vector::new_move(args.p());
            call(t, callee, t_2.live()).cast()
        } else {
            *t_3.p().m() = vector::new_move(args.p());
            make(t, callee, t_3.live()).cast()
        });
    } else if eq_str(op, c"getProp".p()) {
        if action.name.empty() {
            core::mem::forget(_out);
            return;
        }
        {
            rt::object!(string, t_2 = add_str_copy(c" ".p(), action.name.p()));
            describe.add_assign(t_2);
        }
        result(access(t, var().cast(), action.name.p()));
    } else if eq_str(op, c"setProp".p()) {
        if action.name.empty() || args.size() != 1 {
            core::mem::forget(_out);
            return;
        }
        {
            rt::object!(string, t_2 = add_str_copy(c" ".p(), action.name.p()));
            describe.add_assign(t_2);
        }
        ret.push_back_move(
            expr_stmt(
                t,
                assign(t, access(t, var().cast(), action.name.p()), *args.index_mut(0), AssignOp::Assign).cast(),
            )
            .cast(),
        );
    } else if eq_str(op, c"getElem".p()) || eq_str(op, c"setElem".p()) {
        let index = expression_for(b, probe, action.index.p());
        if index.is_null() {
            core::mem::forget(_out);
            return;
        }
        if eq_str(op, c"getElem".p()) {
            result(ast_builder::index(t, var().cast(), index).cast());
        } else {
            if args.size() != 1 {
                core::mem::forget(_out);
                return;
            }
            ret.push_back_move(
                expr_stmt(
                    t,
                    assign(t, ast_builder::index(t, var().cast(), index).cast(), *args.index_mut(0), AssignOp::Assign)
                        .cast(),
                )
                .cast(),
            );
        }
    } else if eq_str(op, c"call".p()) {
        result(call(t, var().cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast());
    } else if eq_str(op, c"construct".p()) {
        result(make(t, var().cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast());
    } else if eq_str(op, c"binary".p()) || eq_str(op, c"compare".p()) {
        let mut bop = BinaryOp::Eq;
        if args.size() != 1 || !op_from_text_binary_op(action.op_text.p(), bop.p(), BinaryOp::Eq, BinaryOp::Instanceof)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::object!(string, t_2 = add_str_copy(c" ".p(), action.op_text.p()));
            describe.add_assign(t_2);
        }
        result(binary(t, bop, var().cast(), *args.index_mut(0)).cast());
    } else if eq_str(op, c"logical".p()) {
        let mut lop = LogicalOp::Or;
        if args.size() != 1 || !op_from_text_logical_op(action.op_text.p(), lop.p(), LogicalOp::Or, LogicalOp::Nullish)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::object!(string, t_2 = add_str_copy(c" ".p(), action.op_text.p()));
            describe.add_assign(t_2);
        }
        result(logical(t, lop, var().cast(), *args.index_mut(0)).cast());
    } else if eq_str(op, c"unary".p()) {
        let mut uop = UnaryOp::Minus;
        if !op_from_text_unary_op(action.op_text.p(), uop.p(), UnaryOp::Minus, UnaryOp::Delete) {
            core::mem::forget(_out);
            return;
        }
        if matches!(uop, UnaryOp::Delete) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::object!(string, t_2 = add_str_copy(c" ".p(), action.op_text.p()));
            describe.add_assign(t_2);
        }
        result(unary(t, uop, var().cast()).cast());
    } else if eq_str(op, c"update".p()) {
        let mut uop: UpdateOp =
            if eq_str(action.op_text.p(), c"--".p()) { UpdateOp::Decrement } else { UpdateOp::Increment };
        ret.push_back_move(expr_stmt(t, update(t, uop, /* prefix= */ false, var().cast()).cast()).cast());
    } else if eq_str(op, c"iterate".p()) {
        let counter = b.fresh_name(string_view::of(c"r"));
        let element = b.fresh_name(string_view::of(c"e"));
        ret.push_back_move(let_(t, counter, num(t, 0.0).cast()).cast());
        let guard = if_(
            t,
            binary(
                t,
                BinaryOp::GreaterThan,
                update(t, UpdateOp::Increment, /* prefix= */ true, id(t, counter).cast()).cast(),
                num(t, 1e02).cast(),
            )
            .cast(),
            break_(t, string_view::new()).cast(),
            Ptr::null(),
        )
        .cast::<Statement>();
        ret.push_back_move(
            for_of(
                t,
                VariableKind::Const,
                element,
                var().cast(),
                block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[guard]))).0))
                    .cast(),
                false,
            )
            .cast(),
        );
    } else if eq_str(op, c"keys".p()) {
        let keys = b.fresh_name(string_view::of(c"r"));
        let key = b.fresh_name(string_view::of(c"k"));
        ret.push_back_move(
            let_(
                t,
                keys,
                array(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0))
                    .cast(),
            )
            .cast(),
        );
        let body = expr_stmt(
            t,
            call_method(
                t,
                id(t, keys).cast(),
                string_view::of(c"push"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, key).cast()]))).0),
            )
            .cast(),
        )
        .cast::<Statement>();
        ret.push_back_move(
            for_in(
                t,
                VariableKind::Const,
                key,
                var().cast(),
                block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[body]))).0))
                    .cast(),
            )
            .cast(),
        );
    } else if eq_str(op, c"await".p()) {
        if !probe.can_await {
            core::mem::forget(_out);
            return;
        }
        result(await_(t, var().cast()).cast());
    } else {
        core::mem::forget(_out);
        return;
    }
    core::mem::forget(_out);
}

impl RuntimeAssistedMutator {
    /// The statement `try { function("id", v, extra...); } catch (e) {}`.
    pub unsafe fn make_probe(
        t: Ptr<Tree>,
        function: string_view,
        probe: Ptr<ExploreProbe>,
        extra: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ) -> Ptr<Statement> {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::from_initializer_list(initializer_list::of(&[
                str_(t, probe.id.to_basic_string_view()).cast(),
                id(t, probe.variable.to_basic_string_view()).cast()
            ]))
        );
        for e in rt::values(extra.begin().__i, extra.end().__i) {
            args.push_back_copy(e);
        }
        let call = ast_builder::call(t, id(t, function).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0));
        try_(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    expr_stmt(t, call.cast()).cast()
                ])))
                .0,
            ),
            string_view::of(c"e"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast()
    }

    /// Finds the probe statement for `id` (the try statement wrapping the call
    /// of `function`), or nullptr.
    pub unsafe fn find_probe(b: Ptr<Builder>, function: string_view, id: Ptr<string>) -> Ptr<Statement> {
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            calls = b.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(move |n: Ptr<Node>| -> bool {
                    let call = n.as_mut::<CallExpression, { CallExpression::KIND as u8 }>();
                    if call.is_null() || call.arguments.empty() {
                        return false;
                    }
                    let callee = call.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                    if callee.is_null() || !eq(callee.name, function) {
                        return false;
                    }
                    let literal =
                        (*call.arguments.index_mut(0)).as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
                    !literal.is_null() && crate::lib::string::eq(literal.value.p(), id)
                }))
                .0
            ))
        );
        if calls.empty() {
            return Ptr::null();
        }
        let statement = b.enclosing_statement(*calls.index_mut(0));
        if statement.is_null() {
            return Ptr::null();
        }
        let block = b.parent_of(statement.cast());
        let try_statement: Ptr<Node> = if !block.is_null() { b.parent_of(block) } else { Ptr::null() };
        if !try_statement.is_null() && try_statement.is::<{ TryStatement::KIND as u8 }>() {
            return (*try_statement).cast_mut::<TryStatement>().cast();
        }
        statement
    }
}

impl ExploreMutator {
    pub unsafe fn construct(&self) {
        RuntimeAssistedMutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Explore".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"inspects variables at runtime and performs an action fitting their actual value"),
            3.0,
            false,
            1,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXPLORE_MUTATOR_VTABLE));
    }

    pub unsafe fn runtime(&self) -> string_view { string_view::from_value(EXPLORE_RUNTIME.p().cast()) }

    pub unsafe fn apply(
        &self,
        builder: Ptr<Builder>,
        probes: Ptr<vector<ExploreProbe, allocator<ExploreProbe>>>,
        fuzzout: Ptr<string>,
        p4: Ptr<MutationContext>,
        detail: Ptr<string>,
    ) -> i32 {
        apply_explore_actions(builder, probes, fuzzout, detail)
    }

    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        ctx.probes.clear_2();
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.insertion_slots());
        if slots.empty() {
            return false;
        }
        let wanted: i32 = 1i32.wrapping_add(r.small_count(MAX_PROBES - 1, 0.5));
        let seed = r.next() as u32;
        rt::scoped!(VectorBuilderSlot, insertions = VectorBuilderSlot::new());
        rt::scoped!(vector<string, allocator<string>>, explored = vector::<string, allocator<string>>::new());
        let mut attempt: i32 = 0;
        while attempt < 4i32.wrapping_mul(wanted) && (ctx.probes.size() as i32) < wanted {
            'next: {
                let slot = slots.index_mut(r.index(slots.size()));
                rt::object!(BuilderContext, syntax = b.context_at_slot(slot));
                if syntax.in_class_field {
                    break 'next;
                }
                rt::object!(vector<Variable, allocator<Variable>>, visible = b.visible_at_slot(slot));
                rt::scoped!(
                    vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
                    candidates = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
                );
                rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::new());
                for v in rt::each(visible.begin_mut().__i, visible.end_mut().__i) {
                    if is_boring(v) {
                        continue;
                    }
                    if !eq_wrap_iter(
                        find_ptr_wrap_iter(
                            explored.begin_mut(),
                            explored.end_mut(),
                            Ptr::to(&mut rt::scoped(string::with_string_view(v.name, rt::zeroed!(allocator<i8>))).0),
                        ),
                        explored.end_mut(),
                    ) {
                        continue;
                    }
                    candidates.push_back_move(v);
                    weights.push_back_move(explore_weight(v));
                }
                if candidates.empty() {
                    break 'next;
                }
                let target = *candidates.index_mut(r.weighted(weights.p()));
                rt::scoped!(ExploreProbe, probe = ExploreProbe::new());
                {
                    rt::object!(string, t = string_printf(c"e%u".p(), rt::va!((r.next() % 100000) as u32)));
                    probe.id.assign_move(t);
                }
                probe.variable.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_string_view(target.name, rt::zeroed!(allocator<i8>))).0,
                ));
                probe.can_await = syntax.in_async && !syntax.in_static_block;
                // Up to 4 other visible variables plus a literal or two as arguments.
                rt::scoped!(
                    vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
                    others = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
                );
                for v in rt::each(visible.begin_mut().__i, visible.end_mut().__i) {
                    if !eq(v.name, target.name) && !is_boring(v) {
                        others.push_back_move(v);
                    }
                }
                let mut i: i32 = 0;
                while i < 4 && !others.empty() {
                    {
                        let index = r.index(others.size());
                        rt::scoped!(ExploreArg, arg = ExploreArg::new());
                        arg.kind = ExploreArgKind::Variable;
                        arg.text.assign_move(Ptr::to(
                            &mut rt::scoped(string::with_string_view(
                                (*others.index_mut(index)).name,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ));
                        probe.args.push_back_copy_2(arg.p());
                        others.erase_ptr(__wrap_iter::from_ptr(others.begin_mut().add(index as isize)));
                    }
                    i += 1;
                }
                {
                    rt::scoped!(ExploreArg, arg = ExploreArg::new());
                    arg.kind = ExploreArgKind::Number;
                    let numbers = ctx.env.numbers();
                    let n = *numbers.index(r.index(numbers.size()));
                    {
                        rt::object!(string, t = string_printf(c"%.17g".p(), rt::va!(n)));
                        arg.text.assign_move(t);
                    }
                    if arg.text.find_str(c"nan".p(), 0) != usize::MAX || arg.text.find_str(c"inf".p(), 0) != usize::MAX
                    {
                        arg.text.assign_str_2(c"0".p());
                    }
                    probe.args.push_back_copy_2(arg.p());
                }
                if r.coin() {
                    rt::scoped!(ExploreArg, arg = ExploreArg::new());
                    arg.kind = ExploreArgKind::String;
                    let strings = ctx.env.strings();
                    {
                        let t: allocator<i8> = rt::zeroed!(allocator<i8>);
                        arg.text.assign_move(Ptr::to(
                            &mut rt::scoped(string::with_string_view(*strings.index(r.index(strings.size())), t)).0,
                        ));
                    }
                    probe.args.push_back_copy_2(arg.p());
                }
                let statement = make_explore_probe(b.tree(), probe.p(), !target.is_constant, seed);
                insertions.emplace_back_with_2_args::<Ptr<BuilderSlot>, Ptr<Ptr<Statement>>, _, _>(slot, statement);
                explored.push_back_copy_3(probe.variable.p());
                ctx.probes.push_back_move_2(probe.p());
            }
            attempt += 1;
        }
        if ctx.probes.empty() {
            return false;
        }
        // Insert back to front within each list so that earlier slot indices stay
        // valid; different lists do not interfere.
        stable_sort::<_, _, 0>(insertions.begin_mut(), insertions.end_mut(), ExploreMutatorMutateClosure { _empty: 0 });
        let begin = insertions.begin_mut();
        let end = insertions.end_mut();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let slot = parts.first.p();
            let statement = parts.second.p();
            b.insert(slot, *statement);
            begin.inc();
        }
        ctx.detail.assign_str_2(c"probing".p());
        for p in rt::each(ctx.probes.begin_mut().__i, ctx.probes.end_mut().__i) {
            rt::object!(string, t = add_str_copy(c" ".p(), p.variable.p()));
            ctx.detail.add_assign(t);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutatorMutateClosure {
    pub _empty: u8,
}

impl ExploreMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        x: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        y: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) -> bool {
        x.first.index > y.first.index
    }
}

/// Rewrites the probes in `builder`'s tree according to the actions in the
/// target's fuzzout output (see ExploreMutator::Apply).
pub unsafe fn apply_explore_actions(
    b: Ptr<Builder>,
    probes: Ptr<vector<ExploreProbe, allocator<ExploreProbe>>>,
    fuzzout: Ptr<string>,
    detail: Ptr<string>,
) -> i32 {
    rt::scoped!(UnorderedMapAction, actions = UnorderedMapAction::new());
    let mut start: usize = 0;
    while start < fuzzout.size() {
        let mut nl = fuzzout.find_2(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = fuzzout.size();
        }
        let line = string_view::with_value(fuzzout.data().add(start), nl.wrapping_sub(start));
        start = nl.wrapping_add(1);
        if !line.starts_with_2(*APPLY_EXPLORE_ACTIONS_ACTION.p()) {
            continue;
        }
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::scoped!(string, error = string::new());
        if !JsonValue::parse(line.substr_i8(16, usize::MAX), json.p(), error.p()) {
            log(LogLevel::Verbose, c"explore".p(), c"unparsable action: %s".p(), rt::va!(error.c_str()));
            continue;
        }
        rt::object!(action = Action::construct());
        if parse_action(json.p(), action) {
            let action_2 = action;
            actions.index_copy_5(action.id.p()).assign_move(action_2);
        }
    }
    let mut applied: i32 = 0;
    rt::scoped!(string, description = string::new());
    for probe in rt::each(probes.begin().__i, probes.end().__i) {
        let statement = RuntimeAssistedMutator::find_probe(b, *PROBE_FUNCTION.p(), probe.id.p());
        if statement.is_null() {
            continue;
        }
        let slot = b.slot_of(statement);
        if !slot.valid() {
            continue;
        }
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            replacement = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let it = actions.find_mut(probe.id.p());
        if !unordered_map::eq(it, actions.end_mut()) {
            rt::scoped!(string, describe = string::new());
            {
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    t = statements_for(b, probe, it.second.p(), describe.p())
                );
                replacement.assign_move(t);
            }
            if !replacement.empty() {
                applied = applied.wrapping_add(1);
                if !description.empty() {
                    description.add_assign_2(c"; ".p());
                }
                description.add_assign(describe.p());
            }
        }
        b.remove(slot.p());
        if !replacement.empty() {
            b.insert_all(slot.p(), replacement.p());
        }
    }
    if !detail.is_null() {
        rt::object!(string, t = add_str_copy(c"explored ".p(), description.p()));
        detail.assign_move(t);
    }
    applied
}

pub static APPLY_EXPLORE_ACTIONS_ACTION: rt::Const<string_view> = rt::Const::new(string_view::of(c"EXPLORE_ACTION: "));
