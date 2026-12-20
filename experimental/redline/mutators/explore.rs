// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/explore.cc, experimental/redline/mutators/explore.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow_expr, assign, await_, bigint, binary, block, bool_, break_, call, call_method, expr_stmt, for_in,
    for_of, id, if_, index, let_, logical, make, member, null, num, str_, try_, unary, undefined, update,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, JsType, Variable};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, CallExpression, Expression, Identifier, LogicalOp, Node, Statement, StringLiteral,
    TryStatement, UnaryOp, UpdateOp, VariableKind, operator_text, operator_text_binary_op, operator_text_logical_op,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::is_identifier_name;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::imports::strtod;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::unordered_map;
use crate::lib::algorithm::{CallWithOps, find_wrap_iter_2, stable_sort};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{Delete, allocator};
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_copy, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::unordered_map::UnorderedMapAction;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBuilderSlot, vector};
use crate::src::base::lazy_instance::Construct;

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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { kind: (*other).kind, text: string::new_copy(&raw const (*other).text), flag: (*other).flag }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { kind: (*other).kind, text: string::new_move(&raw mut (*other).text), flag: (*other).flag }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).text); }
}

rt::forward!(ExploreArg as NewWithZone<*const ExploreArg, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ExploreArg as NewWithZone<*mut ExploreArg, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ExploreArg as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    unsafe fn destroy(this: *mut ExploreArg) { ExploreArg::destroy(this) }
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
        Self {
            id: string::new(),
            variable: string::new(),
            args: vector::<ExploreArg, allocator<ExploreArg>>::new(),
            can_await: false,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            id: string::new_move(&raw mut (*other).id),
            variable: string::new_move(&raw mut (*other).variable),
            args: vector::<ExploreArg, allocator<ExploreArg>>::new_move(&raw mut (*other).args),
            can_await: (*other).can_await,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ExploreArg, allocator<ExploreArg>>::destroy_2(&raw mut (*this).args);
        string::destroy(&raw mut (*this).variable);
        string::destroy(&raw mut (*this).id);
    }
}

rt::forward!(ExploreProbe as NewWithZone<*mut ExploreProbe, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ExploreProbe as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreProbe) { ExploreProbe::destroy(this) }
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

impl RuntimeAssistedMutator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut string, p2: string_view, p3: f64, p4: bool, p5: i32) {
        Mutator::construct(this as *mut Mutator, p1, p2, p3, p4, p5);
        (*this).base.base.vptr = rt::table!(RUNTIME_ASSISTED_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    #[inline]
    pub unsafe fn runtime_assisted(this: *const Self) -> bool { true }

    /// JavaScript prepended to the instrumented program.
    #[inline(always)]
    pub unsafe fn runtime(this: *const Self) -> string_view {
        ((**(this as *const *const RuntimeAssistedMutatorVtable)).runtime)(this)
    }

    /// Rewrites the probes according to `fuzzout`. Returns the number of probes
    /// turned into code (0: nothing useful happened; the mutation is a no-op).
    /// Probes without an answer are removed. `detail` gets a short description.
    #[inline(always)]
    pub unsafe fn apply(
        this: *mut Self,
        builder: *mut Builder,
        probes: *const vector<ExploreProbe, allocator<ExploreProbe>>,
        fuzzout: *const string,
        ctx: *mut MutationContext,
        detail: *mut string,
    ) -> i32 {
        ((**(this as *const *const RuntimeAssistedMutatorVtable)).apply)(this, builder, probes, fuzzout, ctx, detail)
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
        type_info: std::ptr::null(),
        slots: RuntimeAssistedMutatorVtable {
            destroy: RuntimeAssistedMutator::destroy,
            delete: |p0| unsafe {
                RuntimeAssistedMutator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
            mutate: |p0, p1, p2| rt::pure_virtual(),
            runtime_assisted: RuntimeAssistedMutator::runtime_assisted,
            set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
            runtime: |p0| rt::pure_virtual(),
            apply: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutator {
    pub base: RuntimeAssistedMutator,
}

impl ExploreMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExploreMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RuntimeAssistedMutator::destroy(this as *mut RuntimeAssistedMutator); }
}

rt::forward!(ExploreMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    type_info: std::ptr::null(),
    slots: ExploreMutatorVtable {
        destroy: ExploreMutator::destroy,
        delete: |p0| unsafe {
            ExploreMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: ExploreMutator::mutate,
        runtime_assisted: |p0| unsafe { RuntimeAssistedMutator::runtime_assisted(p0 as *const RuntimeAssistedMutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
        runtime: ExploreMutator::runtime,
        apply: ExploreMutator::apply,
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

pub unsafe fn is_boring(v: *const Variable) -> bool {
    // Exploring `arguments`/`undefined`-like names makes little sense.
    eq((*v).name, string_view::of(c"arguments"))
        || eq((*v).name, string_view::of(c"undefined"))
        || eq((*v).name, string_view::of(c"NaN"))
        || eq((*v).name, string_view::of(c"Infinity"))
}

/// Prefers variables whose static type is unknown or object-like: those are
/// the ones where runtime inspection adds the most information.
pub unsafe fn explore_weight(v: *const Variable) -> f64 {
    match (*v).type_ {
        JsType::Unknown | JsType::Object | JsType::Class | JsType::Function => 4.0,
        JsType::Array
        | JsType::TypedArray
        | JsType::Map
        | JsType::Set
        | JsType::Promise
        | JsType::RegExp
        | JsType::ArrayBuffer
        | JsType::Date
        | JsType::Error
        | JsType::DataView
        | JsType::SharedArrayBuffer
        | JsType::WeakMap
        | JsType::WeakSet
        | JsType::WeakRef
        | JsType::FinalizationRegistry
        | JsType::Iterator
        | JsType::DisposableStack
        | JsType::AsyncDisposableStack
        | JsType::TemporalInstant
        | JsType::TemporalDuration
        | JsType::TemporalPlainDate
        | JsType::TemporalPlainTime
        | JsType::TemporalPlainDateTime
        | JsType::TemporalPlainYearMonth
        | JsType::TemporalPlainMonthDay
        | JsType::TemporalZonedDateTime
        | JsType::IntlLocale => 2.0,
        _ => 1.0,
    }
}

pub unsafe fn literal_for(t: *mut Tree, arg: *const ExploreArg) -> *mut Expression {
    match (*arg).kind {
        ExploreArgKind::Variable => id(t, string::to_string_view(&raw const (*arg).text)) as *mut Expression,
        ExploreArgKind::Number => {
            num(t, strtod(string::c_str(&raw const (*arg).text), std::ptr::null_mut::<*mut i8>())) as *mut Expression
        }
        ExploreArgKind::String => str_(t, string::to_string_view(&raw const (*arg).text)) as *mut Expression,
        ExploreArgKind::Boolean => bool_(t, (*arg).flag) as *mut Expression,
        ExploreArgKind::BigInt => bigint(t, string::to_string_view(&raw const (*arg).text)) as *mut Expression,
        ExploreArgKind::Null => null(t) as *mut Expression,
        ExploreArgKind::Undefined => undefined(t) as *mut Expression,
    }
}

/// The statement `try { __redline_explore("id", v, [args], flags, seed); } catch
/// (e) {}`.
pub unsafe fn make_explore_probe(
    t: *mut Tree,
    probe: *const ExploreProbe,
    mutable_variable: bool,
    seed: u32,
) -> *mut Statement {
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    vector::<*mut Expression, allocator<*mut Expression>>::reserve(
        &raw mut args,
        vector::<ExploreArg, allocator<ExploreArg>>::size(&raw const (*probe).args),
    );
    for arg in rt::each(
        vector::<ExploreArg, allocator<ExploreArg>>::begin(&raw const (*probe).args).__i,
        vector::<ExploreArg, allocator<ExploreArg>>::end(&raw const (*probe).args).__i,
    ) {
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(&raw mut args, literal_for(t, arg));
    }
    let flags: i32 = if (*probe).can_await { 1 } else { 0 } | if mutable_variable { 2 } else { 0 };
    RuntimeAssistedMutator::make_probe(
        t,
        *PROBE_FUNCTION.p(),
        probe,
        &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[
                array(
                    t,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                ) as *mut Expression,
                num(t, flags as f64) as *mut Expression,
                num(t, seed as f64) as *mut Expression,
            ]),
        ))
        .0,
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).id = string::new();
        (*this).op = string::new();
        (*this).name = string::new();
        (*this).op_text = string::new();
        (*this).index = JsonValue::new();
        (*this).args = vector::<JsonValue, allocator<JsonValue>>::new();
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).id, &raw mut (*other).id);
        string::assign_move(&raw mut (*this).op, &raw mut (*other).op);
        string::assign_move(&raw mut (*this).name, &raw mut (*other).name);
        string::assign_move(&raw mut (*this).op_text, &raw mut (*other).op_text);
        JsonValue::assign_move(&raw mut (*this).index, &raw mut (*other).index);
        vector::<JsonValue, allocator<JsonValue>>::assign_move_move(&raw mut (*this).args, &raw mut (*other).args);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<JsonValue, allocator<JsonValue>>::destroy_2(&raw mut (*this).args);
        JsonValue::destroy(&raw mut (*this).index);
        string::destroy(&raw mut (*this).op_text);
        string::destroy(&raw mut (*this).name);
        string::destroy(&raw mut (*this).op);
        string::destroy(&raw mut (*this).id);
    }
}

rt::forward!(Action as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(Action as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action) { Action::destroy(this) }
}

pub unsafe fn parse_action(json: *const JsonValue, action: *mut Action) -> bool {
    if !JsonValue::is_object(json) {
        return false;
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"id"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        );
        string::assign_move(&raw mut (*action).id, t.live());
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"op"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        );
        string::assign_move(&raw mut (*action).op, t.live());
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"name"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        );
        string::assign_move(&raw mut (*action).name, t.live());
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"operator"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        );
        string::assign_move(&raw mut (*action).op_text, t.live());
    }
    JsonValue::assign(&raw mut (*action).index, JsonValue::get(json, string_view::of(c"index")));
    let args = JsonValue::get(json, string_view::of(c"args"));
    if JsonValue::is_array(args) {
        let range = JsonValue::as_array(args);
        for a in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
        ) {
            vector::<JsonValue, allocator<JsonValue>>::push_back_copy_3(&raw mut (*action).args, a);
        }
    }
    !string::empty(&raw const (*action).id) && !string::empty(&raw const (*action).op)
}

/// Maps an argument descriptor to an expression; nullptr if malformed.
pub unsafe fn expression_for(b: *mut Builder, probe: *const ExploreProbe, input: *const JsonValue) -> *mut Expression {
    let t = Builder::tree(b);
    if !JsonValue::is_object(input) {
        return std::ptr::null_mut::<Expression>();
    }
    if JsonValue::has(input, string_view::of(c"a")) {
        let i = JsonValue::get_int(input, string_view::of(c"a"), -1);
        if i < 0 || i as usize >= vector::<ExploreArg, allocator<ExploreArg>>::size(&raw const (*probe).args) {
            return std::ptr::null_mut::<Expression>();
        }
        return literal_for(
            t,
            vector::<ExploreArg, allocator<ExploreArg>>::index(&raw const (*probe).args, i as usize),
        );
    }
    if JsonValue::has(input, string_view::of(c"n")) {
        return {
            rt::temp!(t_2, string);
            JsonValue::get_string(t_2.p(), input, string_view::of(c"n"), string_view::of(c"0"));
            num(t, strtod(string::c_str(t_2.live()), std::ptr::null_mut::<*mut i8>())) as *mut Expression
        };
    }
    if JsonValue::has(input, string_view::of(c"s")) {
        return {
            rt::temp!(t_2, string);
            JsonValue::get_string(
                t_2.p(),
                input,
                string_view::of(c"s"),
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            );
            str_(t, string::to_string_view(t_2.live())) as *mut Expression
        };
    }
    if JsonValue::has(input, string_view::of(c"bi")) {
        return {
            rt::temp!(t_2, string);
            JsonValue::get_string(t_2.p(), input, string_view::of(c"bi"), string_view::of(c"0"));
            bigint(t, string::to_string_view(t_2.live())) as *mut Expression
        };
    }
    if JsonValue::has(input, string_view::of(c"b")) {
        return bool_(t, JsonValue::get_bool(input, string_view::of(c"b"), false)) as *mut Expression;
    }
    if JsonValue::has(input, string_view::of(c"f")) {
        let p0 = Builder::fresh_name(b, string_view::of(c"p"));
        let p1 = Builder::fresh_name(b, string_view::of(c"p"));
        return arrow_expr(
            t,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[p0, p1]),
            ))
            .0,
            id(t, p0) as *mut Expression,
            false,
        ) as *mut Expression;
    }
    undefined(t) as *mut Expression
}

pub unsafe fn op_from_text_binary_op(text: *const string, out: *mut BinaryOp, first: BinaryOp, last: BinaryOp) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = BinaryOp::from_raw(i as u8);
        if eq_str(text, operator_text_binary_op(op)) {
            *out = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn op_from_text_logical_op(
    text: *const string,
    out: *mut LogicalOp,
    first: LogicalOp,
    last: LogicalOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = LogicalOp::from_raw(i as u8);
        if eq_str(text, operator_text_logical_op(op)) {
            *out = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn op_from_text_unary_op(text: *const string, out: *mut UnaryOp, first: UnaryOp, last: UnaryOp) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = UnaryOp::from_raw(i as u8);
        if eq_str(text, operator_text(op)) {
            *out = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn access(t: *mut Tree, object: *mut Expression, name: *const string) -> *mut Expression {
    if is_identifier_name(string::to_string_view(name)) {
        return member(t, object, string::to_string_view(name)) as *mut Expression;
    }
    index(t, object, str_(t, string::to_string_view(name)) as *mut Expression) as *mut Expression
}

/// Builds the statements for `action` on `probe.variable`; empty if the
/// action cannot be expressed (malformed or not applicable).
pub unsafe fn statements_for(
    ret: *mut vector<*mut Statement, allocator<*mut Statement>>,
    b: *mut Builder,
    probe: *const ExploreProbe,
    action: *const Action,
    describe: *mut string,
) {
    let t = Builder::tree(b);
    *ret = vector::<*mut Statement, allocator<*mut Statement>>::new();
    let _out = rt::guard(ret);
    let var = move || id(t, string::to_string_view(&raw const (*probe).variable));
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    for a in rt::each(
        vector::<JsonValue, allocator<JsonValue>>::begin(&raw const (*action).args).__i,
        vector::<JsonValue, allocator<JsonValue>>::end(&raw const (*action).args).__i,
    ) {
        let e = expression_for(b, probe, a);
        if e.is_null() {
            core::mem::forget(_out);
            return;
        }
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(&raw mut args, e);
    }
    let result = move |value: *mut Expression| {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            let_(t, Builder::fresh_name(b, string_view::of(c"r")), value) as *mut Statement,
        );
    };
    let op = &raw const (*action).op;
    {
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_copy(
            t_3.p(),
            {
                add_copy_copy_str(t_2.p(), &raw const (*probe).variable, c" ".as_ptr());
                t_2.live()
            },
            op,
        );
        string::assign_move(describe, t_3.live());
    }
    if eq_str(op, c"callMethod".as_ptr()) || eq_str(op, c"constructMethod".as_ptr()) {
        if string::empty(&raw const (*action).name) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_3, string);
            add_str_copy(t_3.p(), c" ".as_ptr(), &raw const (*action).name);
            string::add_assign(describe, t_3.live());
        }
        let callee = access(t, var() as *mut Expression, &raw const (*action).name);
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            result(if eq_str(op, c"callMethod".as_ptr()) {
                *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args);
                call(t, callee, t_2.live()) as *mut Expression
            } else {
                *t_3.p() = vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args);
                make(t, callee, t_3.live()) as *mut Expression
            });
        }
    } else if eq_str(op, c"getProp".as_ptr()) {
        if string::empty(&raw const (*action).name) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, string);
            add_str_copy(t_2.p(), c" ".as_ptr(), &raw const (*action).name);
            string::add_assign(describe, t_2.live());
        }
        result(access(t, var() as *mut Expression, &raw const (*action).name));
    } else if eq_str(op, c"setProp".as_ptr()) {
        if string::empty(&raw const (*action).name)
            || vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const args) != 1
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, string);
            add_str_copy(t_2.p(), c" ".as_ptr(), &raw const (*action).name);
            string::add_assign(describe, t_2.live());
        }
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            expr_stmt(
                t,
                assign(
                    t,
                    access(t, var() as *mut Expression, &raw const (*action).name),
                    *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(&raw mut args, 0),
                    AssignOp::Assign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    } else if eq_str(op, c"getElem".as_ptr()) || eq_str(op, c"setElem".as_ptr()) {
        let index = expression_for(b, probe, &raw const (*action).index);
        if index.is_null() {
            core::mem::forget(_out);
            return;
        }
        if eq_str(op, c"getElem".as_ptr()) {
            result(ast_builder::index(t, var() as *mut Expression, index) as *mut Expression);
        } else {
            if vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const args) != 1 {
                core::mem::forget(_out);
                return;
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                ret,
                expr_stmt(
                    t,
                    assign(
                        t,
                        ast_builder::index(t, var() as *mut Expression, index) as *mut Expression,
                        *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(&raw mut args, 0),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ) as *mut Statement,
            );
        }
    } else if eq_str(op, c"call".as_ptr()) {
        result(call(
            t,
            var() as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression);
    } else if eq_str(op, c"construct".as_ptr()) {
        result(make(
            t,
            var() as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression);
    } else if eq_str(op, c"binary".as_ptr()) || eq_str(op, c"compare".as_ptr()) {
        let mut bop = BinaryOp::Eq;
        if vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const args) != 1
            || !op_from_text_binary_op(&raw const (*action).op_text, &raw mut bop, BinaryOp::Eq, BinaryOp::Instanceof)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, string);
            add_str_copy(t_2.p(), c" ".as_ptr(), &raw const (*action).op_text);
            string::add_assign(describe, t_2.live());
        }
        result(binary(
            t,
            bop,
            var() as *mut Expression,
            *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(&raw mut args, 0),
        ) as *mut Expression);
    } else if eq_str(op, c"logical".as_ptr()) {
        let mut lop = LogicalOp::Or;
        if vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const args) != 1
            || !op_from_text_logical_op(&raw const (*action).op_text, &raw mut lop, LogicalOp::Or, LogicalOp::Nullish)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, string);
            add_str_copy(t_2.p(), c" ".as_ptr(), &raw const (*action).op_text);
            string::add_assign(describe, t_2.live());
        }
        result(logical(
            t,
            lop,
            var() as *mut Expression,
            *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(&raw mut args, 0),
        ) as *mut Expression);
    } else if eq_str(op, c"unary".as_ptr()) {
        let mut uop = UnaryOp::Minus;
        if !op_from_text_unary_op(&raw const (*action).op_text, &raw mut uop, UnaryOp::Minus, UnaryOp::Delete) {
            core::mem::forget(_out);
            return;
        }
        if matches!(uop, UnaryOp::Delete) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, string);
            add_str_copy(t_2.p(), c" ".as_ptr(), &raw const (*action).op_text);
            string::add_assign(describe, t_2.live());
        }
        result(unary(t, uop, var() as *mut Expression) as *mut Expression);
    } else if eq_str(op, c"update".as_ptr()) {
        let mut uop: UpdateOp = if eq_str(&raw const (*action).op_text, c"--".as_ptr()) {
            UpdateOp::Decrement
        } else {
            UpdateOp::Increment
        };
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            expr_stmt(t, update(t, uop, /* prefix= */ false, var() as *mut Expression) as *mut Expression)
                as *mut Statement,
        );
    } else if eq_str(op, c"iterate".as_ptr()) {
        let counter = Builder::fresh_name(b, string_view::of(c"r"));
        let element = Builder::fresh_name(b, string_view::of(c"e"));
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement,
        );
        let guard = if_(
            t,
            binary(
                t,
                BinaryOp::GreaterThan,
                update(t, UpdateOp::Increment, /* prefix= */ true, id(t, counter) as *mut Expression)
                    as *mut Expression,
                num(t, 1e02) as *mut Expression,
            ) as *mut Expression,
            break_(t, string_view::new()) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement;
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            for_of(
                t,
                VariableKind::Const,
                element,
                var() as *mut Expression,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[guard]),
                    ))
                    .0,
                ) as *mut Statement,
                false,
            ) as *mut Statement,
        );
    } else if eq_str(op, c"keys".as_ptr()) {
        let keys = Builder::fresh_name(b, string_view::of(c"r"));
        let key = Builder::fresh_name(b, string_view::of(c"k"));
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            let_(
                t,
                keys,
                array(t, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0)
                    as *mut Expression,
            ) as *mut Statement,
        );
        let body = expr_stmt(
            t,
            call_method(
                t,
                id(t, keys) as *mut Expression,
                string_view::of(c"push"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, key) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ) as *mut Statement;
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            ret,
            for_in(
                t,
                VariableKind::Const,
                key,
                var() as *mut Expression,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[body]),
                    ))
                    .0,
                ) as *mut Statement,
            ) as *mut Statement,
        );
    } else if eq_str(op, c"await".as_ptr()) {
        if !(*probe).can_await {
            core::mem::forget(_out);
            return;
        }
        result(await_(t, var() as *mut Expression) as *mut Expression);
    } else {
        core::mem::forget(_out);
        return;
    }
    core::mem::forget(_out);
}

impl RuntimeAssistedMutator {
    /// The statement `try { function("id", v, extra...); } catch (e) {}`.
    pub unsafe fn make_probe(
        t: *mut Tree,
        function: string_view,
        probe: *const ExploreProbe,
        extra: *const vector<*mut Expression, allocator<*mut Expression>>,
    ) -> *mut Statement {
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args =
                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::of(&[
                    str_(t, string::to_string_view(&raw const (*probe).id)) as *mut Expression,
                    id(t, string::to_string_view(&raw const (*probe).variable)) as *mut Expression
                ]))
        );
        for e in rt::values(
            vector::<*mut Expression, allocator<*mut Expression>>::begin(extra).__i,
            vector::<*mut Expression, allocator<*mut Expression>>::end(extra).__i,
        ) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(&raw mut args, e);
        }
        let call = ast_builder::call(
            t,
            id(t, function) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        );
        try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[expr_stmt(t, call as *mut Expression) as *mut Statement]),
            ))
            .0,
            string_view::of(c"e"),
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement
    }

    /// Finds the probe statement for `id` (the try statement wrapping the call
    /// of `function`), or nullptr.
    pub unsafe fn find_probe(b: *mut Builder, mut function: string_view, id: *const string) -> *mut Statement {
        rt::local!(calls, vector<*mut Node, allocator<*mut Node>>);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<FindProbeClosure>(
                t.p(),
                FindProbeClosure { function: &raw mut function, id },
            );
            Builder::collect(calls, b, t.live());
        }
        let _calls = rt::guard(calls);
        if vector::<*mut Node, allocator<*mut Node>>::empty(calls) {
            return std::ptr::null_mut::<Statement>();
        }
        let statement =
            Builder::enclosing_statement(b, *vector::<*mut Node, allocator<*mut Node>>::index_mut(calls, 0));
        if statement.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        let block = Builder::parent_of(b, statement as *mut Node);
        let try_statement: *mut Node =
            if !block.is_null() { Builder::parent_of(b, block) } else { std::ptr::null_mut::<Node>() };
        if !try_statement.is_null() && (*try_statement).is::<{ TryStatement::KIND as u8 }>() {
            return Node::cast_mut::<TryStatement>(try_statement) as *mut Statement;
        }
        statement
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindProbeClosure {
    pub function: *mut string_view,
    pub id: *const string,
}

impl FindProbeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let call = Node::as_mut::<CallExpression, { CallExpression::KIND as u8 }>(n);
        if call.is_null() || vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const (*call).arguments)
        {
            return false;
        }
        let callee = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*call).callee as *mut Node);
        if callee.is_null() || !eq((*callee).name, *(*this).function) {
            return false;
        }
        let literal = Node::as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>(*vector::<
            *mut Expression,
            allocator<*mut Expression>,
        >::index_mut(
            &raw mut (*call).arguments, 0
        ) as *mut Node);
        !literal.is_null() && crate::lib::string::eq(&raw const (*literal).value, (*this).id)
    }
}

rt::forward!(FindProbeClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

impl ExploreMutator {
    pub unsafe fn construct(this: *mut Self) {
        RuntimeAssistedMutator::construct(
            this as *mut RuntimeAssistedMutator,
            &mut rt::scoped(string::with_s(c"Explore".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"inspects variables at runtime and performs an action fitting their actual value"),
            3.0,
            false,
            1,
        );
        *(this as *mut *const rt::Table) = rt::table!(EXPLORE_MUTATOR_VTABLE);
    }
}

rt::forward!(ExploreMutator as Construct: construct(this: *mut Self) = Self::construct);

impl ExploreMutator {
    pub unsafe fn runtime(this: *const Self) -> string_view { string_view::from_s(EXPLORE_RUNTIME.p() as *const i8) }

    pub unsafe fn apply(
        this: *mut Self,
        builder: *mut Builder,
        probes: *const vector<ExploreProbe, allocator<ExploreProbe>>,
        fuzzout: *const string,
        p4: *mut MutationContext,
        detail: *mut string,
    ) -> i32 {
        apply_explore_actions(builder, probes, fuzzout, detail)
    }

    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        vector::<ExploreProbe, allocator<ExploreProbe>>::clear_2(&raw mut (*ctx).probes);
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::insertion_slots(b));
        if vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots) {
            return false;
        }
        let wanted: i32 = 1i32.wrapping_add(Random::small_count(r, MAX_PROBES - 1, 0.5));
        let seed = Random::next(r) as u32;
        rt::scoped!(VectorBuilderSlot, insertions = VectorBuilderSlot::new());
        rt::scoped!(vector<string, allocator<string>>, explored = vector::<string, allocator<string>>::new());
        let mut attempt: i32 = 0;
        while attempt < 4i32.wrapping_mul(wanted)
            && (vector::<ExploreProbe, allocator<ExploreProbe>>::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot = vector::<BuilderSlot, allocator<BuilderSlot>>::index_mut(
                    slots,
                    Random::index(r, vector::<BuilderSlot, allocator<BuilderSlot>>::size(slots)),
                ) as *const BuilderSlot;
                rt::object!(BuilderContext, syntax = Builder::context_at_slot(b, slot));
                if (*syntax).in_class_field {
                    break 'next;
                }
                rt::object!(vector<Variable, allocator<Variable>>, visible = Builder::visible_at_slot(b, slot));
                rt::scoped!(
                    vector<*const Variable, allocator<*const Variable>>,
                    candidates = vector::<*const Variable, allocator<*const Variable>>::new()
                );
                rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::new());
                for v in rt::each(
                    vector::<Variable, allocator<Variable>>::begin_mut(visible).__i,
                    vector::<Variable, allocator<Variable>>::end_mut(visible).__i,
                ) {
                    if is_boring(v) {
                        continue;
                    }
                    if !eq_wrap_iter::<string>(
                        find_wrap_iter_2::<string, string>(
                            vector::<string, allocator<string>>::begin_mut(&raw mut explored),
                            vector::<string, allocator<string>>::end_mut(&raw mut explored),
                            &rt::scoped(string::with_t((*v).name, rt::zeroed!(allocator<i8>))).0,
                        ),
                        vector::<string, allocator<string>>::end_mut(&raw mut explored),
                    ) {
                        continue;
                    }
                    vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut candidates, v);
                    vector::<f64, allocator<f64>>::push_back_move(&raw mut weights, explore_weight(v));
                }
                if vector::<*const Variable, allocator<*const Variable>>::empty(&raw const candidates) {
                    break 'next;
                }
                let target = *vector::<*const Variable, allocator<*const Variable>>::index_mut(
                    &raw mut candidates,
                    Random::weighted(r, &raw const weights),
                );
                rt::scoped!(ExploreProbe, probe = ExploreProbe::new());
                {
                    rt::temp!(t, string);
                    string_printf(t.p(), c"e%u".as_ptr(), rt::va!((Random::next(r) % 100000) as u32));
                    string::assign_move(&raw mut probe.id, t.live());
                }
                string::assign_move(
                    &raw mut probe.variable,
                    &mut rt::scoped(string::with_t((*target).name, rt::zeroed!(allocator<i8>))).0,
                );
                probe.can_await = (*syntax).in_async && !(*syntax).in_static_block;
                // Up to 4 other visible variables plus a literal or two as arguments.
                rt::scoped!(
                    vector<*const Variable, allocator<*const Variable>>,
                    others = vector::<*const Variable, allocator<*const Variable>>::new()
                );
                for v in rt::each(
                    vector::<Variable, allocator<Variable>>::begin_mut(visible).__i,
                    vector::<Variable, allocator<Variable>>::end_mut(visible).__i,
                ) {
                    if !eq((*v).name, (*target).name) && !is_boring(v) {
                        vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut others, v);
                    }
                }
                let mut i: i32 = 0;
                while i < 4 && !vector::<*const Variable, allocator<*const Variable>>::empty(&raw const others) {
                    {
                        let index = Random::index(
                            r,
                            vector::<*const Variable, allocator<*const Variable>>::size(&raw const others),
                        );
                        rt::scoped!(ExploreArg, arg = ExploreArg::new());
                        arg.kind = ExploreArgKind::Variable;
                        string::assign_move(
                            &raw mut arg.text,
                            &mut rt::scoped(string::with_t(
                                (**vector::<*const Variable, allocator<*const Variable>>::index_mut(
                                    &raw mut others,
                                    index,
                                ))
                                .name,
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        );
                        vector::<ExploreArg, allocator<ExploreArg>>::push_back_copy_3(
                            &raw mut probe.args,
                            &raw const arg,
                        );
                        vector::<*const Variable, allocator<*const Variable>>::erase_ptr(
                            &raw mut others,
                            __wrap_iter::<*const *const Variable>::from_ptr(
                                vector::<*const Variable, allocator<*const Variable>>::begin_mut(&raw mut others)
                                    .add(index as isize),
                            ),
                        );
                    }
                    i += 1;
                }
                {
                    rt::scoped!(ExploreArg, arg = ExploreArg::new());
                    arg.kind = ExploreArgKind::Number;
                    let numbers = Environment::numbers((*ctx).env);
                    let n = *vector::<f64, allocator<f64>>::index(
                        numbers,
                        Random::index(r, vector::<f64, allocator<f64>>::size(numbers)),
                    );
                    {
                        rt::temp!(t, string);
                        string_printf(t.p(), c"%.17g".as_ptr(), rt::va!(n));
                        string::assign_move(&raw mut arg.text, t.live());
                    }
                    if string::find_str(&raw const arg.text, c"nan".as_ptr(), 0) != usize::MAX
                        || string::find_str(&raw const arg.text, c"inf".as_ptr(), 0) != usize::MAX
                    {
                        string::assign_str_2(&raw mut arg.text, c"0".as_ptr());
                    }
                    vector::<ExploreArg, allocator<ExploreArg>>::push_back_copy_3(&raw mut probe.args, &raw const arg);
                }
                if Random::coin(r) {
                    rt::scoped!(ExploreArg, arg = ExploreArg::new());
                    arg.kind = ExploreArgKind::String;
                    let strings = Environment::strings((*ctx).env);
                    {
                        let t: allocator<i8> = rt::zeroed!(allocator<i8>);
                        string::assign_move(
                            &raw mut arg.text,
                            &mut rt::scoped(string::with_t(
                                *vector::<string_view, allocator<string_view>>::index(
                                    strings,
                                    Random::index(r, vector::<string_view, allocator<string_view>>::size(strings)),
                                ),
                                t,
                            ))
                            .0,
                        );
                    }
                    vector::<ExploreArg, allocator<ExploreArg>>::push_back_copy_3(&raw mut probe.args, &raw const arg);
                }
                let statement = make_explore_probe(Builder::tree(b), &raw const probe, !(*target).is_constant, seed);
                VectorBuilderSlot::emplace_back::<
                    *const BuilderSlot,
                    *mut Statement,
                    *const BuilderSlot,
                    *mut *mut Statement,
                >(&raw mut insertions, slot, statement);
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut explored,
                    &raw const probe.variable,
                );
                vector::<ExploreProbe, allocator<ExploreProbe>>::push_back_move_6(
                    &raw mut (*ctx).probes,
                    &raw mut probe,
                );
            }
            attempt += 1;
        }
        if vector::<ExploreProbe, allocator<ExploreProbe>>::empty(&raw const (*ctx).probes) {
            return false;
        }
        // Insert back to front within each list so that earlier slot indices stay
        // valid; different lists do not interfere.
        stable_sort::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, ExploreMutatorMutateClosure, 0>(
            VectorBuilderSlot::begin_mut(&raw mut insertions),
            VectorBuilderSlot::end_mut(&raw mut insertions),
            ExploreMutatorMutateClosure { _empty: 0 },
        );
        let mut begin = VectorBuilderSlot::begin_mut(&raw mut insertions);
        let end = VectorBuilderSlot::end_mut(&raw mut insertions);
        while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(begin, end) {
            let parts = begin.deref();
            let slot = &raw mut (*parts).first;
            let statement = &raw mut (*parts).second;
            Builder::insert(b, slot, *statement);
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut begin);
        }
        string::assign_str_2(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            vector::<ExploreProbe, allocator<ExploreProbe>>::begin_mut(&raw mut (*ctx).probes).__i,
            vector::<ExploreProbe, allocator<ExploreProbe>>::end_mut(&raw mut (*ctx).probes).__i,
        ) {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c" ".as_ptr(), &raw const (*p).variable);
                string::add_assign(&raw mut (*ctx).detail, t.live());
            }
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
        this: *const Self,
        x: *const pair<BuilderSlot, *mut Statement>,
        y: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        (*x).first.index > (*y).first.index
    }
}

rt::forward!(ExploreMutatorMutateClosure as CallWithOps<*const pair<BuilderSlot, *mut Statement>, *const pair<BuilderSlot, *mut Statement>, bool, pair<BuilderSlot, *mut Statement>, pair<BuilderSlot, *mut Statement>, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, x: *const pair<BuilderSlot, *mut Statement>, y: *const pair<BuilderSlot, *mut Statement>) -> bool = Self::call);

/// Rewrites the probes in `builder`'s tree according to the actions in the
/// target's fuzzout output (see ExploreMutator::Apply).
pub unsafe fn apply_explore_actions(
    b: *mut Builder,
    probes: *const vector<ExploreProbe, allocator<ExploreProbe>>,
    fuzzout: *const string,
    detail: *mut string,
) -> i32 {
    rt::scoped!(UnorderedMapAction, actions = UnorderedMapAction::new());
    let mut start: usize = 0;
    while start < string::size(fuzzout) {
        let mut nl = string::find_2(fuzzout, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = string::size(fuzzout);
        }
        let line = string_view::with_s(string::data(fuzzout).add(start), nl.wrapping_sub(start));
        start = nl.wrapping_add(1);
        if !line.starts_with_2(*APPLY_EXPLORE_ACTIONS_ACTION.p()) {
            continue;
        }
        rt::scoped!(JsonValue, json = JsonValue::new());
        rt::scoped!(string, error = string::new());
        if !JsonValue::parse(line.substr_i8(16, usize::MAX), &raw mut json, &raw mut error) {
            log(
                LogLevel::Verbose,
                c"explore".as_ptr(),
                c"unparsable action: %s".as_ptr(),
                rt::va!(string::c_str(&raw const error)),
            );
            continue;
        }
        rt::object!(action = Action::construct());
        if parse_action(&raw const json, action) {
            Action::assign_move(UnorderedMapAction::index_copy(&raw mut actions, &raw const (*action).id), action);
        }
    }
    let mut applied: i32 = 0;
    rt::scoped!(string, description = string::new());
    for probe in rt::each(
        vector::<ExploreProbe, allocator<ExploreProbe>>::begin(probes).__i,
        vector::<ExploreProbe, allocator<ExploreProbe>>::end(probes).__i,
    ) {
        let statement = RuntimeAssistedMutator::find_probe(b, *PROBE_FUNCTION.p(), &raw const (*probe).id);
        if statement.is_null() {
            continue;
        }
        let slot = Builder::slot_of(b, statement);
        if !BuilderSlot::valid(&raw const slot) {
            continue;
        }
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            replacement = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let it = UnorderedMapAction::find_mut(&raw mut actions, &raw const (*probe).id);
        if !unordered_map::eq::<string, Action>(it, UnorderedMapAction::end_mut(&raw mut actions)) {
            rt::scoped!(string, describe = string::new());
            {
                rt::temp!(t, vector<*mut Statement, allocator<*mut Statement>>);
                statements_for(t.p(), b, probe, &raw const (*it.arrow()).second, &raw mut describe);
                vector::<*mut Statement, allocator<*mut Statement>>::assign_move(&raw mut replacement, t.live());
            }
            if !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const replacement) {
                applied = applied.wrapping_add(1);
                if !string::empty(&raw const description) {
                    string::add_assign_2(&raw mut description, c"; ".as_ptr());
                }
                string::add_assign(&raw mut description, &raw const describe);
            }
        }
        Builder::remove(b, &raw const slot);
        if !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const replacement) {
            Builder::insert_all(b, &raw const slot, &raw const replacement);
        }
    }
    if !detail.is_null() {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"explored ".as_ptr(), &raw const description);
            string::assign_move(detail, t.live());
        }
    }
    applied
}

pub static APPLY_EXPLORE_ACTIONS_ACTION: rt::Const<string_view> = rt::Const::new(string_view::of(c"EXPLORE_ACTION: "));
