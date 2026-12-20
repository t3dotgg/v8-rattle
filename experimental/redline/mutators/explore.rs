// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/explore.cc, experimental/redline/mutators/explore.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy, JsonValue};
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::core_::builder::{BuilderContext, JsType};
use crate::imports::strtod;
use crate::lib::{string, unordered_map};
use crate::lib::algorithm::{find_ptr___wrap_iter_4, stable_sort};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move, add_str, add_str_string, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorF64Allocator, VectorJsonValue, VectorStringAllocator, VectorStringViewAllocator};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::mutators::explore::{
    op_from_text_binary_op, op_from_text_logical_op, op_from_text_unary_op,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder::{
    array, arrow_expr, assign, await_, bigint, binary, block, bool_, break_, call, call_method, expr_stmt, for_in,
    for_of, id, if_, index, let_, logical, make, member, null, num, str_, try_, unary, undefined, update,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{Builder, BuilderSlot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::Environment;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, CallExpression, Expression, Identifier, LogicalOp, Node, Statement, StringLiteral,
    TryStatement, UnaryOp, UpdateOp, VariableKind,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::is_identifier_name;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
#[cfg(feature = "redline")]
use crate::lib::iterator::WrapIterBuilderSlot;
#[cfg(feature = "redline")]
use crate::lib::unordered_map::UnorderedMapAction;
#[cfg(feature = "redline")]
use crate::lib::vector::{
    VectorBuilderSlotAllocator, VectorBuilderSlotPairAllocator, VectorExploreArg, VectorExploreProbe,
    VectorExpressionPtrAllocator, VectorNodePtrAllocator, VectorStatementPtrAllocator, VectorVariableAllocator,
    VectorVariablePtrAllocator,
};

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
    pub text: basic_string<i8>,
    /// boolean value
    pub flag: bool,
}

impl ExploreArg {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).kind = ExploreArgKind::Undefined;
        <basic_string<i8>>::construct(&raw mut (*this).text);
        (*this).flag = false;
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::construct_copy(&raw mut (*this).text, &raw const (*p1).text);
        (*this).flag = (*p1).flag;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::construct_move(&raw mut (*this).text, &raw mut (*p1).text);
        (*this).flag = (*p1).flag;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).text); }
}

impl ConstructCopy<*const ExploreArg, 0, (), (), (), (), (), (), (), (), (), (), 0> for ExploreArg {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ExploreArg::construct_copy(this, p1) }
}

impl ConstructCopy<*mut ExploreArg, 0, (), (), (), (), (), (), (), (), (), (), 0> for ExploreArg {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ExploreArg::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ExploreArg {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ExploreArg::destroy(this) }
}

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

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreProbe {
    /// "e<N>"/"p<N>", unique within the program
    pub id: basic_string<i8>,
    /// explored/probed variable
    pub variable: basic_string<i8>,
    pub args: VectorExploreArg,
    /// the probe sits in an async function
    pub can_await: bool,
}

#[cfg(feature = "redline")]
impl ExploreProbe {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).id);
        <basic_string<i8>>::construct(&raw mut (*this).variable);
        (*this).args = VectorExploreArg::new();
        (*this).can_await = false;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).id, &raw mut (*p1).id);
        <basic_string<i8>>::construct_move(&raw mut (*this).variable, &raw mut (*p1).variable);
        (*this).args = VectorExploreArg::new_move(&raw mut (*p1).args);
        (*this).can_await = (*p1).can_await;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorExploreArg::destroy_2(&raw mut (*this).args);
        <basic_string<i8>>::destroy(&raw mut (*this).variable);
        <basic_string<i8>>::destroy(&raw mut (*this).id);
    }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*mut ExploreProbe, 0, (), (), (), (), (), (), (), (), (), (), 0> for ExploreProbe {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ExploreProbe::construct_move(this, p1) }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ExploreProbe::destroy(this) }
}

#[cfg(feature = "redline")]
impl rt::Destroy for ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreProbe) { ExploreProbe::destroy(this) }
}

/// A mutator in two halves: Mutate() only instruments the tree (and fills
/// MutationContext::probes); the worker runs the instrumented program with
/// runtime() prepended and hands the target's fuzzout to Apply(), which
/// turns the probes into ordinary code.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutator {
    pub base: Mutator,
}

#[cfg(feature = "redline")]
impl RuntimeAssistedMutator {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: *mut basic_string<i8>,
        p2: basic_string_view<i8, CharTraitsI8>,
        p3: f64,
        p4: bool,
        p5: i32,
    ) {
        Mutator::construct(this as *mut Mutator, p1, p2, p3, p4, p5);
        (*this).base.base.vptr = &raw const RUNTIME_ASSISTED_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    #[inline]
    pub unsafe fn runtime_assisted(this: *const Self) -> bool { true }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutatorVtable {
    pub destroy: unsafe fn(*mut RuntimeAssistedMutator),
    pub delete: unsafe fn(*mut RuntimeAssistedMutator),
    pub description: unsafe fn(*const RuntimeAssistedMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut RuntimeAssistedMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const RuntimeAssistedMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut RuntimeAssistedMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const RuntimeAssistedMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub apply: unsafe fn(
        *mut RuntimeAssistedMutator,
        *mut Builder,
        *const VectorExploreProbe,
        *const basic_string<i8>,
        *mut MutationContext,
        *mut basic_string<i8>,
    ) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutator {
    pub base: RuntimeAssistedMutator,
}

#[cfg(feature = "redline")]
impl ExploreMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RuntimeAssistedMutator::destroy(this as *mut RuntimeAssistedMutator); }
}

/// Name of the runtime helper function the probes call.
pub static PROBE_FUNCTION: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"__redline_explore".as_ptr(),
        __size: 17,
        _of: std::marker::PhantomData,
    });

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutatorVtable {
    pub destroy: unsafe fn(*mut ExploreMutator),
    pub delete: unsafe fn(*mut ExploreMutator),
    pub description: unsafe fn(*const ExploreMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut ExploreMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ExploreMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut ExploreMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ExploreMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub apply: unsafe fn(
        *mut ExploreMutator,
        *mut Builder,
        *const VectorExploreProbe,
        *const basic_string<i8>,
        *mut MutationContext,
        *mut basic_string<i8>,
    ) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
pub unsafe fn is_boring(v: *const Variable) -> bool {
    // Exploring `arguments`/`undefined`-like names makes little sense.
    eq(
        (*v).name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"arguments".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        (*v).name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"undefined".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        (*v).name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"NaN".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) || eq(
        (*v).name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Infinity".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    )
}

/// Prefers variables whose static type is unknown or object-like: those are
/// the ones where runtime inspection adds the most information.
#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
pub unsafe fn literal_for(t: *mut Tree, arg: *const ExploreArg) -> *mut Expression {
    match (*arg).kind {
        ExploreArgKind::Variable => {
            id(t, <basic_string<i8>>::to_string_view(&raw const (*arg).text)) as *mut Expression
        }
        ExploreArgKind::Number => {
            num(t, strtod(<basic_string<i8>>::c_str(&raw const (*arg).text), std::ptr::null_mut::<*mut i8>()))
                as *mut Expression
        }
        ExploreArgKind::String => {
            str_(t, <basic_string<i8>>::to_string_view(&raw const (*arg).text)) as *mut Expression
        }
        ExploreArgKind::Boolean => bool_(t, (*arg).flag) as *mut Expression,
        ExploreArgKind::BigInt => {
            bigint(t, <basic_string<i8>>::to_string_view(&raw const (*arg).text)) as *mut Expression
        }
        ExploreArgKind::Null => null(t) as *mut Expression,
        ExploreArgKind::Undefined => undefined(t) as *mut Expression,
    }
}

/// The statement `try { __redline_explore("id", v, [args], flags, seed); } catch
/// (e) {}`.
#[cfg(feature = "redline")]
pub unsafe fn make_explore_probe(
    t: *mut Tree,
    probe: *const ExploreProbe,
    mutable_variable: bool,
    seed: u32,
) -> *mut Statement {
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    VectorExpressionPtrAllocator::reserve(&raw mut args, VectorExploreArg::size(&raw const (*probe).args));
    for arg in rt::each(
        VectorExploreArg::begin_const(&raw const (*probe).args).__i,
        VectorExploreArg::end_const(&raw const (*probe).args).__i,
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, literal_for(t, arg));
    }
    let flags: i32 = if (*probe).can_await { 1 } else { 0 } | if mutable_variable { 2 } else { 0 };
    {
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 3]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        RuntimeAssistedMutator::make_probe(t, *PROBE_FUNCTION.p(), probe, {
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut args);
                        t_3 = [
                            array(t, t_2.live()) as *mut Expression,
                            num(t, flags as f64) as *mut Expression,
                            num(t, seed as f64) as *mut Expression,
                        ];
                        &raw const t_3
                    } as *const *mut Expression,
                    __size: 3,
                },
            );
            t_4.live()
        })
    }
}

// --- applying actions -------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action {
    pub id: basic_string<i8>,
    pub op: basic_string<i8>,
    pub name: basic_string<i8>,
    /// operator
    pub op_text: basic_string<i8>,
    pub index: JsonValue,
    pub args: VectorJsonValue,
}

impl Action {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).id);
        <basic_string<i8>>::construct(&raw mut (*this).op);
        <basic_string<i8>>::construct(&raw mut (*this).name);
        <basic_string<i8>>::construct(&raw mut (*this).op_text);
        JsonValue::construct(&raw mut (*this).index);
        (*this).args = VectorJsonValue::new();
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).id, &raw mut (*p1).id);
        <basic_string<i8>>::assign_move(&raw mut (*this).op, &raw mut (*p1).op);
        <basic_string<i8>>::assign_move(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::assign_move(&raw mut (*this).op_text, &raw mut (*p1).op_text);
        JsonValue::assign_move(&raw mut (*this).index, &raw mut (*p1).index);
        VectorJsonValue::assign_move_move(&raw mut (*this).args, &raw mut (*p1).args);
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorJsonValue::destroy_2(&raw mut (*this).args);
        JsonValue::destroy(&raw mut (*this).index);
        <basic_string<i8>>::destroy(&raw mut (*this).op_text);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        <basic_string<i8>>::destroy(&raw mut (*this).op);
        <basic_string<i8>>::destroy(&raw mut (*this).id);
    }
}

#[cfg(feature = "redline")]
impl Construct for Action {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Action::construct(this) }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Action::destroy(this) }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action) { Action::destroy(this) }
}

#[cfg(feature = "redline")]
pub unsafe fn parse_action(json: *const JsonValue, action: *mut Action) -> bool {
    if !JsonValue::is_object(json) {
        return false;
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*action).id, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> { __data: c"op".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*action).op, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"name".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*action).name, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"operator".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*action).op_text, t.live());
    }
    JsonValue::assign(
        &raw mut (*action).index,
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"index".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ),
    );
    let args = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"args".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    if JsonValue::is_array(args) {
        let range = JsonValue::as_array(args);
        for a in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            VectorJsonValue::push_back_2(&raw mut (*action).args, a);
        }
    }
    !<basic_string<i8>>::empty(&raw const (*action).id) && !<basic_string<i8>>::empty(&raw const (*action).op)
}

/// Maps an argument descriptor to an expression; nullptr if malformed.
#[cfg(feature = "redline")]
pub unsafe fn expression_for(b: *mut Builder, probe: *const ExploreProbe, input: *const JsonValue) -> *mut Expression {
    let t = Builder::tree(b);
    if !JsonValue::is_object(input) {
        return std::ptr::null_mut::<Expression>();
    }
    if JsonValue::has(
        input,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ) {
        let i = JsonValue::get_int(
            input,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            -1,
        );
        if i < 0 || i as usize >= VectorExploreArg::size(&raw const (*probe).args) {
            return std::ptr::null_mut::<Expression>();
        }
        return literal_for(t, VectorExploreArg::index_const(&raw const (*probe).args, i as usize));
    }
    if JsonValue::has(
        input,
        basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::get_string(
                t_2.p(),
                input,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"0".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            num(t, strtod(<basic_string<i8>>::c_str(t_2.live()), std::ptr::null_mut::<*mut i8>())) as *mut Expression
        };
    }
    if JsonValue::has(
        input,
        basic_string_view::<i8, CharTraitsI8> { __data: c"s".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::get_string(
                t_2.p(),
                input,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"s".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
            );
            str_(t, <basic_string<i8>>::to_string_view(t_2.live())) as *mut Expression
        };
    }
    if JsonValue::has(
        input,
        basic_string_view::<i8, CharTraitsI8> { __data: c"bi".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::get_string(
                t_2.p(),
                input,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"bi".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"0".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            bigint(t, <basic_string<i8>>::to_string_view(t_2.live())) as *mut Expression
        };
    }
    if JsonValue::has(
        input,
        basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ) {
        return bool_(
            t,
            JsonValue::get_bool(
                input,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"b".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                false,
            ),
        ) as *mut Expression;
    }
    if JsonValue::has(
        input,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ) {
        let p0 = Builder::fresh_name(
            b,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let p1 = Builder::fresh_name(
            b,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        return {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_3, VectorStringViewAllocator);
            VectorStringViewAllocator::construct_from_initializer_list(
                t_3.p(),
                InitializerListStringView {
                    __begin: {
                        t_2 = [p0, p1];
                        &raw const t_2
                    } as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 2,
                },
            );
            arrow_expr(t, t_3.live(), id(t, p0) as *mut Expression, false) as *mut Expression
        };
    }
    undefined(t) as *mut Expression
}

#[cfg(feature = "redline")]
pub unsafe fn access(t: *mut Tree, object: *mut Expression, name: *const basic_string<i8>) -> *mut Expression {
    if is_identifier_name(<basic_string<i8>>::to_string_view(name)) {
        return member(t, object, <basic_string<i8>>::to_string_view(name)) as *mut Expression;
    }
    index(t, object, str_(t, <basic_string<i8>>::to_string_view(name)) as *mut Expression) as *mut Expression
}

/// Builds the statements for `action` on `probe.variable`; empty if the
/// action cannot be expressed (malformed or not applicable).
#[cfg(feature = "redline")]
pub unsafe fn statements_for(
    ret: *mut VectorStatementPtrAllocator,
    b: *mut Builder,
    probe: *const ExploreProbe,
    action: *const Action,
    describe: *mut basic_string<i8>,
) {
    let mut t = Builder::tree(b);
    *ret = VectorStatementPtrAllocator::new();
    let _out = rt::guard(ret);
    let var = StatementsForClosure { t: &raw mut t, probe };
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    for a in rt::each(
        VectorJsonValue::begin_const(&raw const (*action).args).__i,
        VectorJsonValue::end_const(&raw const (*action).args).__i,
    ) {
        let e = expression_for(b, probe, a);
        if e.is_null() {
            core::mem::forget(_out);
            return;
        }
        VectorExpressionPtrAllocator::push_back(&raw mut args, e);
    }
    let result = StatementsForClosure_2 { out: ret, t: &raw mut t, b };
    let op = &raw const (*action).op;
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        add_move(
            t_3.p(),
            {
                add_str_string(t_2.p(), &raw const (*probe).variable, c" ".as_ptr());
                t_2.live()
            },
            op,
        );
        <basic_string<i8>>::assign_move(describe, t_3.live());
    }
    if eq_str(op, c"callMethod".as_ptr()) || eq_str(op, c"constructMethod".as_ptr()) {
        if <basic_string<i8>>::empty(&raw const (*action).name) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            add_str(t_3.p(), c" ".as_ptr(), &raw const (*action).name);
            <basic_string<i8>>::add_assign(describe, t_3.live());
        }
        let callee =
            access(t, StatementsForClosure::call(&raw const var) as *mut Expression, &raw const (*action).name);
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            StatementsForClosure_2::call(
                &raw const result,
                if eq_str(op, c"callMethod".as_ptr()) {
                    call(t, callee, {
                        *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut args);
                        t_2.live()
                    }) as *mut Expression
                } else {
                    make(t, callee, {
                        *t_3.p() = VectorExpressionPtrAllocator::new_move(&raw mut args);
                        t_3.live()
                    }) as *mut Expression
                },
            );
        }
    } else if eq_str(op, c"getProp".as_ptr()) {
        if <basic_string<i8>>::empty(&raw const (*action).name) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            add_str(t_2.p(), c" ".as_ptr(), &raw const (*action).name);
            <basic_string<i8>>::add_assign(describe, t_2.live());
        }
        StatementsForClosure_2::call(
            &raw const result,
            access(t, StatementsForClosure::call(&raw const var) as *mut Expression, &raw const (*action).name),
        );
    } else if eq_str(op, c"setProp".as_ptr()) {
        if <basic_string<i8>>::empty(&raw const (*action).name)
            || VectorExpressionPtrAllocator::size(&raw const args) != 1
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            add_str(t_2.p(), c" ".as_ptr(), &raw const (*action).name);
            <basic_string<i8>>::add_assign(describe, t_2.live());
        }
        VectorStatementPtrAllocator::push_back_move_move(
            ret,
            expr_stmt(
                t,
                assign(
                    t,
                    access(t, StatementsForClosure::call(&raw const var) as *mut Expression, &raw const (*action).name),
                    *VectorExpressionPtrAllocator::index(&raw mut args, 0),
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
            StatementsForClosure_2::call(
                &raw const result,
                ast_builder::index(t, StatementsForClosure::call(&raw const var) as *mut Expression, index)
                    as *mut Expression,
            );
        } else {
            if VectorExpressionPtrAllocator::size(&raw const args) != 1 {
                core::mem::forget(_out);
                return;
            }
            VectorStatementPtrAllocator::push_back_move_move(
                ret,
                expr_stmt(
                    t,
                    assign(
                        t,
                        ast_builder::index(t, StatementsForClosure::call(&raw const var) as *mut Expression, index)
                            as *mut Expression,
                        *VectorExpressionPtrAllocator::index(&raw mut args, 0),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ) as *mut Statement,
            );
        }
    } else if eq_str(op, c"call".as_ptr()) {
        StatementsForClosure_2::call(
            &raw const result,
            call(
                t,
                StatementsForClosure::call(&raw const var) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression,
        );
    } else if eq_str(op, c"construct".as_ptr()) {
        StatementsForClosure_2::call(
            &raw const result,
            make(
                t,
                StatementsForClosure::call(&raw const var) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression,
        );
    } else if eq_str(op, c"binary".as_ptr()) || eq_str(op, c"compare".as_ptr()) {
        let mut bop = BinaryOp::Eq;
        if VectorExpressionPtrAllocator::size(&raw const args) != 1
            || !op_from_text_binary_op(&raw const (*action).op_text, &raw mut bop, BinaryOp::Eq, BinaryOp::Instanceof)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            add_str(t_2.p(), c" ".as_ptr(), &raw const (*action).op_text);
            <basic_string<i8>>::add_assign(describe, t_2.live());
        }
        StatementsForClosure_2::call(
            &raw const result,
            binary(
                t,
                bop,
                StatementsForClosure::call(&raw const var) as *mut Expression,
                *VectorExpressionPtrAllocator::index(&raw mut args, 0),
            ) as *mut Expression,
        );
    } else if eq_str(op, c"logical".as_ptr()) {
        let mut lop = LogicalOp::Or;
        if VectorExpressionPtrAllocator::size(&raw const args) != 1
            || !op_from_text_logical_op(&raw const (*action).op_text, &raw mut lop, LogicalOp::Or, LogicalOp::Nullish)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            add_str(t_2.p(), c" ".as_ptr(), &raw const (*action).op_text);
            <basic_string<i8>>::add_assign(describe, t_2.live());
        }
        StatementsForClosure_2::call(
            &raw const result,
            logical(
                t,
                lop,
                StatementsForClosure::call(&raw const var) as *mut Expression,
                *VectorExpressionPtrAllocator::index(&raw mut args, 0),
            ) as *mut Expression,
        );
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
            rt::temp!(t_2, basic_string<i8>);
            add_str(t_2.p(), c" ".as_ptr(), &raw const (*action).op_text);
            <basic_string<i8>>::add_assign(describe, t_2.live());
        }
        StatementsForClosure_2::call(
            &raw const result,
            unary(t, uop, StatementsForClosure::call(&raw const var) as *mut Expression) as *mut Expression,
        );
    } else if eq_str(op, c"update".as_ptr()) {
        let mut uop: UpdateOp = if eq_str(&raw const (*action).op_text, c"--".as_ptr()) {
            UpdateOp::Decrement
        } else {
            UpdateOp::Increment
        };
        VectorStatementPtrAllocator::push_back_move_move(
            ret,
            expr_stmt(
                t,
                update(t, uop, /* prefix= */ false, StatementsForClosure::call(&raw const var) as *mut Expression)
                    as *mut Expression,
            ) as *mut Statement,
        );
    } else if eq_str(op, c"iterate".as_ptr()) {
        let counter = Builder::fresh_name(
            b,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let element = Builder::fresh_name(
            b,
            basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        VectorStatementPtrAllocator::push_back_move_move(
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
            break_(t, basic_string_view::<i8, CharTraitsI8>::new()) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement;
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                ret,
                for_of(
                    t,
                    VariableKind::Const,
                    element,
                    StatementsForClosure::call(&raw const var) as *mut Expression,
                    block(t, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_2 = [guard];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
    } else if eq_str(op, c"keys".as_ptr()) {
        let keys = Builder::fresh_name(
            b,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let key = Builder::fresh_name(
            b,
            basic_string_view::<i8, CharTraitsI8> { __data: c"k".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        VectorStatementPtrAllocator::push_back_move_move(
            ret,
            let_(t, keys, array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression)
                as *mut Statement,
        );
        let body: *mut Statement = {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            expr_stmt(
                t,
                call_method(
                    t,
                    id(t, keys) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"push".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, key) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ) as *mut Statement
        };
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                ret,
                for_in(
                    t,
                    VariableKind::Const,
                    key,
                    StatementsForClosure::call(&raw const var) as *mut Expression,
                    block(t, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_2 = [body];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Statement,
                ) as *mut Statement,
            );
        }
    } else if eq_str(op, c"await".as_ptr()) {
        if !(*probe).can_await {
            core::mem::forget(_out);
            return;
        }
        StatementsForClosure_2::call(
            &raw const result,
            await_(t, StatementsForClosure::call(&raw const var) as *mut Expression) as *mut Expression,
        );
    } else {
        core::mem::forget(_out);
        return;
    }
    core::mem::forget(_out);
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementsForClosure {
    pub t: *mut *mut Tree,
    pub probe: *const ExploreProbe,
}

#[cfg(feature = "redline")]
impl StatementsForClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Identifier {
        id(*(*this).t, <basic_string<i8>>::to_string_view(&raw const (*(*this).probe).variable))
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementsForClosure_2 {
    pub out: *mut VectorStatementPtrAllocator,
    pub t: *mut *mut Tree,
    pub b: *mut Builder,
}

#[cfg(feature = "redline")]
impl StatementsForClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut Expression) {
        VectorStatementPtrAllocator::push_back_move_move(
            (*this).out,
            let_(
                *(*this).t,
                Builder::fresh_name(
                    (*this).b,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"r".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                value,
            ) as *mut Statement,
        );
    }
}

#[cfg(feature = "redline")]
impl RuntimeAssistedMutator {
    /// The statement `try { function("id", v, extra...); } catch (e) {}`.
    pub unsafe fn make_probe(
        t: *mut Tree,
        function: basic_string_view<i8, CharTraitsI8>,
        probe: *const ExploreProbe,
        extra: *const VectorExpressionPtrAllocator,
    ) -> *mut Statement {
        rt::object!(
            args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Expression> {
                __begin: &[
                    str_(t, <basic_string<i8>>::to_string_view(&raw const (*probe).id)) as *mut Expression,
                    id(t, <basic_string<i8>>::to_string_view(&raw const (*probe).variable)) as *mut Expression
                ] as *const [*mut Expression; 2] as *const *mut Expression,
                __size: 2
            })
        );
        for e in rt::values(
            VectorExpressionPtrAllocator::begin_const(extra).__i,
            VectorExpressionPtrAllocator::end_const(extra).__i,
        ) {
            VectorExpressionPtrAllocator::push_back(args, e);
        }
        let call = ast_builder::call(
            t,
            id(t, function) as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
        );
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [expr_stmt(t, call as *mut Expression) as *mut Statement];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            try_(
                t,
                t_4.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"e".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_3.p() = VectorStatementPtrAllocator::new();
                    t_3.live()
                },
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement
        }
    }

    /// Finds the probe statement for `id` (the try statement wrapping the call
    /// of `function`), or nullptr.
    pub unsafe fn find_probe(
        b: *mut Builder,
        mut function: basic_string_view<i8, CharTraitsI8>,
        id: *const basic_string<i8>,
    ) -> *mut Statement {
        rt::local!(calls, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<FindProbeClosure>(
                t.p(),
                FindProbeClosure { function: &raw mut function, id },
            );
            Builder::collect(calls, b, t.live());
        }
        let _calls = rt::guard(calls);
        if VectorNodePtrAllocator::empty(calls) {
            return std::ptr::null_mut::<Statement>();
        }
        let statement = Builder::enclosing_statement(b, *VectorNodePtrAllocator::index(calls, 0));
        if statement.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        let block = Builder::parent_of(b, statement as *mut Node);
        let try_statement: *mut Node =
            if !block.is_null() { Builder::parent_of(b, block) } else { std::ptr::null_mut::<Node>() };
        if !try_statement.is_null() && (*try_statement).is::<{ TryStatement::KIND as u8 }>() {
            return Node::cast::<TryStatement>(try_statement) as *mut Statement;
        }
        statement
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindProbeClosure {
    pub function: *mut basic_string_view<i8, CharTraitsI8>,
    pub id: *const basic_string<i8>,
}

impl FindProbeClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let call = Node::as_::<CallExpression, { CallExpression::KIND as u8 }>(n);
        if call.is_null() || VectorExpressionPtrAllocator::empty(&raw const (*call).arguments) {
            return false;
        }
        let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*call).callee as *mut Node);
        if callee.is_null() || !eq((*callee).name, *(*this).function) {
            return false;
        }
        let literal = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(*VectorExpressionPtrAllocator::index(
            &raw mut (*call).arguments,
            0,
        ) as *mut Node);
        !literal.is_null() && string::eq(&raw const (*literal).value, (*this).id)
    }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*mut Node, bool, 0, (), 0> for FindProbeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { FindProbeClosure::call(this, n) }
}

#[cfg(feature = "redline")]
impl ExploreMutator {
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Explore".as_ptr(), rt::zeroed!(allocator<i8>));
            RuntimeAssistedMutator::construct(
                this as *mut RuntimeAssistedMutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"inspects variables at runtime and performs an action fitting their actual value".as_ptr(),
                    __size: 79,
                    _of: std::marker::PhantomData,
                },
                3.0,
                false,
                1,
            );
        }
        *(this as *mut *const rt::Table) = &raw const EXPLORE_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "redline")]
impl Construct for ExploreMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ExploreMutator::construct(this) }
}

#[cfg(feature = "redline")]
impl ExploreMutator {
    pub unsafe fn runtime(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8>::from_s(EXPLORE_RUNTIME.p() as *const i8)
    }

    pub unsafe fn apply(
        this: *mut Self,
        builder: *mut Builder,
        probes: *const VectorExploreProbe,
        fuzzout: *const basic_string<i8>,
        p4: *mut MutationContext,
        detail: *mut basic_string<i8>,
    ) -> i32 {
        apply_explore_actions(builder, probes, fuzzout, detail)
    }

    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        VectorExploreProbe::clear_2(&raw mut (*ctx).probes);
        rt::object!(VectorBuilderSlotAllocator, slots = Builder::insertion_slots(b));
        if VectorBuilderSlotAllocator::empty(slots) {
            return false;
        }
        let wanted: i32 = 1i32.wrapping_add(Random::small_count(r, MAX_PROBES - 1, 0.5));
        let seed = Random::next(r) as u32;
        rt::scoped!(VectorBuilderSlotPairAllocator, insertions = VectorBuilderSlotPairAllocator::new());
        rt::scoped!(VectorStringAllocator, explored = VectorStringAllocator::new());
        let mut attempt: i32 = 0;
        while attempt < 4i32.wrapping_mul(wanted)
            && (VectorExploreProbe::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot =
                    VectorBuilderSlotAllocator::index(slots, Random::index(r, VectorBuilderSlotAllocator::size(slots)))
                        as *const BuilderSlot;
                rt::object!(BuilderContext, syntax = Builder::context_at_slot(b, slot));
                if (*syntax).in_class_field {
                    break 'next;
                }
                rt::object!(VectorVariableAllocator, visible = Builder::visible_at_slot(b, slot));
                rt::scoped!(VectorVariablePtrAllocator, candidates = VectorVariablePtrAllocator::new());
                rt::scoped!(VectorF64Allocator, weights = VectorF64Allocator::new());
                for v in
                    rt::each(VectorVariableAllocator::begin(visible).__i, VectorVariableAllocator::end(visible).__i)
                {
                    if is_boring(v) {
                        continue;
                    }
                    if {
                        rt::temp!(t, basic_string<i8>);
                        !eq_wrap_iter::<basic_string<i8>>(
                            find_ptr___wrap_iter_4::<*mut basic_string<i8>, basic_string<i8>>(
                                VectorStringAllocator::begin(&raw mut explored),
                                VectorStringAllocator::end(&raw mut explored),
                                {
                                    <basic_string<i8>>::construct_with_t(t.p(), (*v).name, rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                            ),
                            VectorStringAllocator::end(&raw mut explored),
                        )
                    } {
                        continue;
                    }
                    VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
                    VectorF64Allocator::push_back_move_move(&raw mut weights, explore_weight(v));
                }
                if VectorVariablePtrAllocator::empty(&raw const candidates) {
                    break 'next;
                }
                let target =
                    *VectorVariablePtrAllocator::index(&raw mut candidates, Random::weighted(r, &raw const weights));
                rt::object!(probe = ExploreProbe::construct());
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(t.p(), c"e%u".as_ptr(), rt::va!((Random::next(r) % 100000) as u32));
                    <basic_string<i8>>::assign_move(&raw mut (*probe).id, t.live());
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(t.p(), (*target).name, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::assign_move(&raw mut (*probe).variable, t.live());
                }
                (*probe).can_await = (*syntax).in_async && !(*syntax).in_static_block;
                // Up to 4 other visible variables plus a literal or two as arguments.
                rt::scoped!(VectorVariablePtrAllocator, others = VectorVariablePtrAllocator::new());
                for v in
                    rt::each(VectorVariableAllocator::begin(visible).__i, VectorVariableAllocator::end(visible).__i)
                {
                    if !eq((*v).name, (*target).name) && !is_boring(v) {
                        VectorVariablePtrAllocator::push_back_move_move(&raw mut others, v);
                    }
                }
                let mut i: i32 = 0;
                while i < 4 && !VectorVariablePtrAllocator::empty(&raw const others) {
                    {
                        let index = Random::index(r, VectorVariablePtrAllocator::size(&raw const others));
                        rt::object!(arg = ExploreArg::construct());
                        (*arg).kind = ExploreArgKind::Variable;
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_t(
                                t.p(),
                                (**VectorVariablePtrAllocator::index(&raw mut others, index)).name,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::assign_move(&raw mut (*arg).text, t.live());
                        }
                        VectorExploreArg::push_back_2(&raw mut (*probe).args, arg);
                        VectorVariablePtrAllocator::erase_ptr___wrap_iter(
                            &raw mut others,
                            __wrap_iter::<*const *const Variable>::from_ptr(
                                VectorVariablePtrAllocator::begin(&raw mut others).add(index as isize),
                            ),
                        );
                    }
                    i += 1;
                }
                {
                    rt::object!(arg = ExploreArg::construct());
                    (*arg).kind = ExploreArgKind::Number;
                    let numbers = Environment::numbers((*ctx).env);
                    let n =
                        *VectorF64Allocator::index_const(numbers, Random::index(r, VectorF64Allocator::size(numbers)));
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(t.p(), c"%.17g".as_ptr(), rt::va!(n));
                        <basic_string<i8>>::assign_move(&raw mut (*arg).text, t.live());
                    }
                    if <basic_string<i8>>::find_str(&raw const (*arg).text, c"nan".as_ptr(), 0) != usize::MAX
                        || <basic_string<i8>>::find_str(&raw const (*arg).text, c"inf".as_ptr(), 0) != usize::MAX
                    {
                        <basic_string<i8>>::assign_str_2(&raw mut (*arg).text, c"0".as_ptr());
                    }
                    VectorExploreArg::push_back_2(&raw mut (*probe).args, arg);
                }
                if Random::coin(r) {
                    rt::object!(arg = ExploreArg::construct());
                    (*arg).kind = ExploreArgKind::String;
                    let strings = Environment::strings((*ctx).env);
                    {
                        let t: allocator<i8> = rt::zeroed!(allocator<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        let p = VectorStringViewAllocator::index_const(
                            strings,
                            Random::index(r, VectorStringViewAllocator::size(strings)),
                        );
                        <basic_string<i8>>::construct_with_t(t_2.p(), *p, t);
                        <basic_string<i8>>::assign_move(&raw mut (*arg).text, t_2.live());
                    }
                    VectorExploreArg::push_back_2(&raw mut (*probe).args, arg);
                }
                let statement = make_explore_probe(Builder::tree(b), probe, !(*target).is_constant, seed);
                VectorBuilderSlotPairAllocator::emplace_back::<
                    *const BuilderSlot,
                    *mut Statement,
                    *const BuilderSlot,
                    *mut *mut Statement,
                >(&raw mut insertions, slot, statement);
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut explored, &raw const (*probe).variable);
                VectorExploreProbe::push_back_move_move_3(&raw mut (*ctx).probes, probe);
            }
            attempt += 1;
        }
        if VectorExploreProbe::empty(&raw const (*ctx).probes) {
            return false;
        }
        // Insert back to front within each list so that earlier slot indices stay
        // valid; different lists do not interfere.
        stable_sort::<WrapIterBuilderSlot, ExploreMutatorMutateClosure, 0>(
            VectorBuilderSlotPairAllocator::begin(&raw mut insertions),
            VectorBuilderSlotPairAllocator::end(&raw mut insertions),
            ExploreMutatorMutateClosure { _empty: 0 },
        );
        let mut begin = VectorBuilderSlotPairAllocator::begin(&raw mut insertions);
        let end = VectorBuilderSlotPairAllocator::end(&raw mut insertions);
        while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(begin, end) {
            let parts = begin.deref();
            let slot = &raw mut (*parts).first;
            let statement = &raw mut (*parts).second;
            Builder::insert(b, slot, *statement);
            WrapIterBuilderSlot::inc_2(&raw mut begin);
        }
        <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            VectorExploreProbe::begin(&raw mut (*ctx).probes).__i,
            VectorExploreProbe::end(&raw mut (*ctx).probes).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c" ".as_ptr(), &raw const (*p).variable);
                <basic_string<i8>>::add_assign(&raw mut (*ctx).detail, t.live());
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

pub trait Call<
    T,
    U,
    V,
    ops_auto0,
    ops_auto1,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>: Sized
{
    unsafe fn call(this: *const Self, ops: T, ops_2: U) -> V;
}

#[cfg(feature = "redline")]
impl
    Call<
        *const pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        pair<BuilderSlot, *mut Statement>,
        pair<BuilderSlot, *mut Statement>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for ExploreMutatorMutateClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        x: *const pair<BuilderSlot, *mut Statement>,
        y: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        ExploreMutatorMutateClosure::call(this, x, y)
    }
}

/// Rewrites the probes in `builder`'s tree according to the actions in the
/// target's fuzzout output (see ExploreMutator::Apply).
#[cfg(feature = "redline")]
pub unsafe fn apply_explore_actions(
    b: *mut Builder,
    probes: *const VectorExploreProbe,
    fuzzout: *const basic_string<i8>,
    detail: *mut basic_string<i8>,
) -> i32 {
    rt::scoped!(UnorderedMapAction, actions = UnorderedMapAction::new());
    let mut start: usize = 0;
    while start < <basic_string<i8>>::size(fuzzout) {
        let mut nl = <basic_string<i8>>::find_2(fuzzout, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = <basic_string<i8>>::size(fuzzout);
        }
        let line = basic_string_view::<i8, CharTraitsI8>::with_s(
            <basic_string<i8>>::data(fuzzout).add(start),
            nl.wrapping_sub(start),
        );
        start = nl.wrapping_add(1);
        if !line.starts_with_2(*APPLY_EXPLORE_ACTIONS_ACTION.p()) {
            continue;
        }
        rt::object!(json = JsonValue::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !JsonValue::parse(line.substr_i8(16, usize::MAX), json, error) {
            log(
                LogLevel::Verbose,
                c"explore".as_ptr(),
                c"unparsable action: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(error)),
            );
            continue;
        }
        rt::object!(action = Action::construct());
        if parse_action(json, action) {
            Action::assign_move(UnorderedMapAction::index(&raw mut actions, &raw const (*action).id), action);
        }
    }
    let mut applied: i32 = 0;
    rt::object!(basic_string<i8>, description = <basic_string<i8>>::construct());
    for probe in rt::each(VectorExploreProbe::begin_const(probes).__i, VectorExploreProbe::end_const(probes).__i) {
        let statement = RuntimeAssistedMutator::find_probe(b, *PROBE_FUNCTION.p(), &raw const (*probe).id);
        if statement.is_null() {
            continue;
        }
        let slot = Builder::slot_of(b, statement);
        if !BuilderSlot::valid(&raw const slot) {
            continue;
        }
        rt::scoped!(VectorStatementPtrAllocator, replacement = VectorStatementPtrAllocator::new());
        let it = UnorderedMapAction::find(&raw mut actions, &raw const (*probe).id);
        if !unordered_map::eq::<basic_string<i8>, Action>(it, UnorderedMapAction::end(&raw mut actions)) {
            rt::object!(basic_string<i8>, describe = <basic_string<i8>>::construct());
            {
                rt::temp!(t, VectorStatementPtrAllocator);
                statements_for(t.p(), b, probe, &raw const (*it.arrow()).second, describe);
                VectorStatementPtrAllocator::assign_move(&raw mut replacement, t.live());
            }
            if !VectorStatementPtrAllocator::empty(&raw const replacement) {
                applied = applied.wrapping_add(1);
                if !<basic_string<i8>>::empty(description) {
                    <basic_string<i8>>::add_assign_2(description, c"; ".as_ptr());
                }
                <basic_string<i8>>::add_assign(description, describe);
            }
        }
        Builder::remove(b, &raw const slot);
        if !VectorStatementPtrAllocator::empty(&raw const replacement) {
            Builder::insert_all(b, &raw const slot, &raw const replacement);
        }
    }
    if !detail.is_null() {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"explored ".as_ptr(), description);
            <basic_string<i8>>::assign_move(detail, t.live());
        }
    }
    applied
}

pub static APPLY_EXPLORE_ACTIONS_ACTION: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"EXPLORE_ACTION: ".as_ptr(),
        __size: 16,
        _of: std::marker::PhantomData,
    });
