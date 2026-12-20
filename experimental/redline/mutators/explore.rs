// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/explore.cc, experimental/redline/mutators/explore.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::copies::lib::__algorithm::stable_sort::stable_sort_779f;
use crate::experimental::redline::core_::ast_builder::{
    Array, ArrowExpr, Assign, Await, BigInt, Binary, Block, Bool, Break, Call, CallMethod, ExprStmt, ForIn, ForOf, Id,
    If, Index, Let, Logical, Member, New, Null, Num, Str, Try, Unary, Undefined, Update,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Context, Builder_Slot, Variable, js_type};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::fast::ast::{
    BinaryOp, CallExpression, Expression, Identifier, LogicalOp, Node, OperatorText, OperatorText_BinaryOp,
    OperatorText_LogicalOp, Statement, StringLiteral, TryStatement, UnaryOp, UpdateOp, assign_op, binary_op,
    logical_op, unary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::IsIdentifierName;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::imports::strtod;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_pair_Slot_Statement_ptr_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_598_ee0ff, __Cr_get_T_598_fcd71, pair};
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Slot_60d2d,
    __Cr_vector_Statement_ptr_35b77, vector_ExploreArg, vector_ExploreProbe, vector_JsonValue, vector_Variable,
    vector_const_Variable_ptr, vector_f64, vector_pair_Slot_Statement_ptr, vector_string, vector_string_view,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_string_Action};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;

/// ---------------------------------------------------------------------------
/// The runtime side. Everything the helper needs from the builtins is
/// captured up front because the program under test may have replaced them.
/// Actions are reported as "EXPLORE_ACTION: <json>" lines on the fuzzout
/// channel (redline('REDLINE_PRINT', ...)). Failures: "EXPLORE_FAILURE:
/// <id>". Argument descriptors: {"a": i} the i-th probe argument, {"n": "7"}
/// a number, {"s": "x"} a string, {"bi": "7"} a bigint, {"b": true},
/// {"u": 1} undefined, {"f": 1} a fresh identity-like callback.
pub static kExploreRuntime: rt::Const<[i8; 14510]> = rt::Const::new(rt::chars(b"const __redline_explore = (function() {\n  const ObjectGetOwnPropertyNames = Object.getOwnPropertyNames;\n  const ObjectGetPrototypeOf = Object.getPrototypeOf;\n  const ObjectPrototype = Object.prototype;\n  const FunctionPrototype = Function.prototype;\n  const ReflectApply = Reflect.apply;\n  const ReflectConstruct = Reflect.construct;\n  const ArrayPush = Array.prototype.push;\n  const JSONStringify = JSON.stringify;\n  const NumberIsInteger = Number.isInteger;\n  const NumberIsFinite = Number.isFinite;\n  const NumberIsNaN = Number.isNaN;\n  const MathFloor = Math.floor;\n  const SymbolIterator = Symbol.iterator;\n  const StringCharCodeAt = String.prototype.charCodeAt;\n  const emit = typeof redline === 'function' ? function(s) { redline('REDLINE_PRINT', s); }\n                                              : function(s) {};\n  function push(a, v) { ReflectApply(ArrayPush, a, [v]); }\n\n  let rngState = 1;\n  function reseed(s) { rngState = (s >>> 0) || 1; }\n  function random() {\n    let x = rngState;\n    x ^= x << 13; x >>>= 0;\n    x ^= x >>> 17;\n    x ^= x << 5; x >>>= 0;\n    rngState = x;\n    return x / 4294967296;\n  }\n  function randomInt(n) { return MathFloor(random() * n); }\n  function pick(a) { return a[randomInt(a.length)]; }\n  function chance(p) { return random() < p; }\n  function hashString(s) {\n    let h = 2166136261;\n    for (let i = 0; i < s.length; i++) {\n      h ^= ReflectApply(StringCharCodeAt, s, [i]);\n      h = (h * 16777619) >>> 0;\n    }\n    return h;\n  }\n\n  const results = {__proto__: null};\n  let exploring = false;\n  let args = [];\n  let canAwait = false;\n  let mutable = false;\n\n  const INTEGERS = [0, 1, -1, 2, 3, 7, 8, 16, 31, 32, 64, 100, 127, 128, 255, 256, 1000,\n                    1023, 1024, 4096, 65535, 65536, 1073741823, 2147483647, 2147483648,\n                    4294967295, 4294967296, 9007199254740991, -2147483648];\n  const NUMBERS = [0.5, -0.0, 1.5, 1e6, 1e-6, 3.14, 1e21, 1e300, NaN, Infinity, -Infinity];\n  const STRINGS = ['', 'a', 'abc', 'length', '0', '1', 'x', 'constructor', 'valueOf', 'toString',\n                   'undefined', '\\u0000', 'ab\\u{1F600}'];\n  const PROPERTY_NAMES = ['a', 'b', 'c', 'x', 'y', 'foo', 'bar', 'length', 'name', 'value',\n                          'valueOf', 'toString', 'then', 'next', 'done', '0', '1', '2', '100',\n                          '-1', '4294967295', 'size', 'key'];\n  const CALLBACK_METHODS = ['map', 'filter', 'forEach', 'reduce', 'reduceRight', 'sort', 'find',\n                            'findIndex', 'findLast', 'findLastIndex', 'some', 'every', 'flatMap',\n                            'then', 'catch', 'finally', 'replace', 'replaceAll', 'toSorted',\n                            'groupBy', 'from', 'register', 'addEventListener', 'take', 'drop'];\n  const ARITHMETIC = ['+', '-', '*', '/', '%', '**'];\n  const BITWISE = ['|', '&', '^', '<<', '>>', '>>>'];\n  const COMPARISONS = ['==', '===', '!=', '!==', '<', '<=', '>', '>='];\n  const UNARY = ['-', '+', '!', '~', 'typeof', 'void'];\n\n  function isObject(v) { return typeof v === 'object' && v !== null; }\n  function isFunction(v) { return typeof v === 'function'; }\n  function includes(a, v) { for (let i = 0; i < a.length; i++) if (a[i] === v) return true; return false; }\n\n  // --- inputs ---------------------------------------------------------------\n  function argInput(i) { return {a: i}; }\n  function randomArgument() {\n    if (args.length === 0) return {u: 1};\n    return argInput(randomInt(args.length));\n  }\n  function findArgument(predicate) {\n    for (let i = 0; i < args.length; i++) {\n      let ok = false;\n      try { ok = predicate(args[i]); } catch (e) {}\n      if (ok) return argInput(i);\n    }\n    return null;\n  }\n  function randomNumberInput() {\n    return findArgument(x => typeof x === 'number') ||\n           (chance(0.7) ? {n: '' + pick(INTEGERS)} : {n: '' + pick(NUMBERS)});\n  }\n  function randomIntegerInput(lo, hi) {\n    return findArgument(x => NumberIsInteger(x) && x >= lo && x < hi) ||\n           {n: '' + (lo + randomInt(hi - lo))};\n  }\n  function randomBigintInput() {\n    return findArgument(x => typeof x === 'bigint') || {bi: '' + pick(INTEGERS)};\n  }\n  function randomStringInput() {\n    return findArgument(x => typeof x === 'string') || {s: pick(STRINGS)};\n  }\n  function anyInput() {\n    const r = random();\n    if (r < 0.6 && args.length > 0) return randomArgument();\n    if (r < 0.75) return {n: '' + pick(INTEGERS)};\n    if (r < 0.85) return {s: pick(STRINGS)};\n    if (r < 0.9) return {b: chance(0.5)};\n    if (r < 0.95) return {f: 1};\n    return {u: 1};\n  }\n  function argumentsFor(name, count) {\n    const inputs = [];\n    const wantsCallback = includes(CALLBACK_METHODS, name);\n    for (let i = 0; i < count; i++) {\n      if (i === 0 && wantsCallback && chance(0.8)) push(inputs, {f: 1});\n      else push(inputs, anyInput());\n    }\n    return inputs;\n  }\n  function valueOf(input) {\n    if ('a' in input) return args[input.a];\n    if ('n' in input) return +input.n;\n    if ('s' in input) return input.s;\n    if ('bi' in input) return BigInt(input.n === undefined ? input.bi : input.n);\n    if ('b' in input) return input.b;\n    if ('f' in input) return function(a, b) { return a; };\n    return undefined;\n  }\n  function valuesOf(inputs) {\n    const out = [];\n    for (let i = 0; i < inputs.length; i++) push(out, valueOf(inputs[i]));\n    return out;\n  }\n\n  // --- introspection -------------------------------------------------------\n  function propertyNames(o, skipOwn) {\n    const names = [];\n    const seen = {__proto__: null};\n    let depth = 0;\n    let p = o;\n    // Large arrays/typed arrays: enumerating every index is slow and\n    // pointless; start at the prototype.\n    if (skipOwn) { try { p = ObjectGetPrototypeOf(o); } catch (e) { return names; } }\n    for (; p !== null && p !== undefined && depth < 6; depth++) {\n      if ((p === ObjectPrototype || p === FunctionPrototype) && !chance(0.15)) break;\n      let own;\n      try { own = ObjectGetOwnPropertyNames(p); } catch (e) { break; }\n      for (let i = 0; i < own.length; i++) {\n        const n = own[i];\n        if (n === '__proto__' || n === 'caller' || n === 'callee' || n === 'arguments') continue;\n        if (n === 'constructor' && !chance(0.1)) continue;\n        if (seen[n]) continue;\n        seen[n] = true;\n        push(names, n);\n      }\n      try { p = ObjectGetPrototypeOf(p); } catch (e) { break; }\n    }\n    return names;\n  }\n  function looksLikeConstructor(f) {\n    let name;\n    try { name = f.name; } catch (e) { return false; }\n    if (typeof name !== 'string' || name.length === 0) return chance(0.1);\n    const c = ReflectApply(StringCharCodeAt, name, [0]);\n    return (c >= 65 && c <= 90) ? chance(0.9) : chance(0.1);\n  }\n  function arity(f) {\n    let n;\n    try { n = f.length; } catch (e) { return 0; }\n    if (!NumberIsInteger(n) || n < 0 || n > 8) return 1;\n    return n;\n  }\n\n  // --- action selection ----------------------------------------------------\n  function exploreObject(o) {\n    const r = random();\n    let length = -1;\n    try { if (NumberIsInteger(o.length) && o.length >= 0) length = o.length; } catch (e) {}\n    if (length > 0 && r < 0.2) {\n      const index = randomIntegerInput(0, length + 1);\n      return chance(0.5) ? {op: 'getElem', index: index}\n                         : {op: 'setElem', index: index, args: [anyInput()]};\n    }\n    let iterable = false;\n    try { iterable = isFunction(o[SymbolIterator]); } catch (e) {}\n    if (iterable && r < 0.3) return chance(0.7) ? {op: 'iterate'} : {op: 'keys'};\n    let thenable = false;\n    try { thenable = isFunction(o.then); } catch (e) {}\n    if (thenable && canAwait && r < 0.5) return {op: 'await'};\n    const names = propertyNames(o, length > 200);\n    if (names.length === 0 || r > 0.9) {\n      return {op: 'setProp', name: pick(PROPERTY_NAMES), args: [anyInput()]};\n    }\n    const name = pick(names);\n    let value;\n    try { value = o[name]; } catch (e) { return {op: 'getProp', name: name}; }\n    if (isFunction(value)) {\n      const inputs = argumentsFor(name, arity(value));\n      const construct = looksLikeConstructor(value);\n      return {op: construct ? 'constructMethod' : 'callMethod', name: name, args: inputs};\n    }\n    const r2 = random();\n    if (r2 < 0.55) return {op: 'getProp', name: name};\n    if (r2 < 0.85) return {op: 'setProp', name: name, args: [anyInput()]};\n    return {op: 'setProp', name: pick(PROPERTY_NAMES), args: [anyInput()]};\n  }\n  function exploreFunction(f) {\n    if (chance(0.4)) return exploreObject(f);\n    const inputs = argumentsFor(f.name, arity(f));\n    return {op: looksLikeConstructor(f) ? 'construct' : 'call', args: inputs};\n  }\n  function exploreNumber(n) {\n    const r = random();\n    if (r < 0.15) return exploreObject(new Number(n));\n    if (r < 0.3) {\n      if (NumberIsNaN(n) || !NumberIsFinite(n)) return {op: 'unary', operator: pick(UNARY)};\n      return {op: 'compare', operator: pick(COMPARISONS), args: [randomNumberInput()]};\n    }\n    if (r < 0.45) return {op: 'unary', operator: pick(UNARY)};\n    if (r < 0.55 && mutable) return {op: 'update', operator: chance(0.5) ? '++' : '--'};\n    if (r < 0.75) return {op: 'binary', operator: pick(BITWISE), args: [randomIntegerInput(0, 64)]};\n    return {op: 'binary', operator: pick(ARITHMETIC), args: [randomNumberInput()]};\n  }\n  function exploreBigint(b) {\n    const r = random();\n    if (r < 0.15) return exploreObject(Object(b));\n    if (r < 0.35) return {op: 'compare', operator: pick(COMPARISONS), args: [randomBigintInput()]};\n    if (r < 0.5) return {op: 'unary', operator: chance(0.5) ? '-' : '~'};\n    const ops = ['+', '-', '*', '/', '%', '**', '|', '&', '^', '<<', '>>'];\n    return {op: 'binary', operator: pick(ops), args: [randomBigintInput()]};\n  }\n  function exploreString(s) {\n    const r = random();\n    if (r < 0.1) return {op: 'compare', operator: pick(['==', '===', '<', '>']), args: [randomStringInput()]};\n    if (r < 0.2) return {op: 'binary', operator: '+', args: [anyInput()]};\n    if (r < 0.3 && s.length > 0) return {op: 'getElem', index: randomIntegerInput(0, s.length)};\n    return exploreObject(new String(s));\n  }\n  function exploreBoolean(b) {\n    const r = random();\n    if (r < 0.3) return {op: 'unary', operator: '!'};\n    return {op: 'logical', operator: pick(['&&', '||']), args: [randomArgument()]};\n  }\n  function exploreNullish(v) {\n    return chance(0.7) ? {op: 'logical', operator: '??', args: [randomArgument()]}\n                       : {op: 'compare', operator: pick(['==', '===']), args: [anyInput()]};\n  }\n  function exploreSymbol(s) {\n    return chance(0.5) ? {op: 'getProp', name: 'description'}\n                       : {op: 'callMethod', name: 'toString', args: []};\n  }\n  function chooseAction(v) {\n    if (v === null || v === undefined) return exploreNullish(v);\n    switch (typeof v) {\n      case 'object': return exploreObject(v);\n      case 'function': return exploreFunction(v);\n      case 'number': return exploreNumber(v);\n      case 'bigint': return exploreBigint(v);\n      case 'string': return exploreString(v);\n      case 'boolean': return exploreBoolean(v);\n      case 'symbol': return exploreSymbol(v);\n      default: return exploreObject(Object(v));\n    }\n  }\n\n  // --- action execution (validation) ---------------------------------------\n  function perform(action, v) {\n    const a = action.args ? valuesOf(action.args) : [];\n    switch (action.op) {\n      case 'callMethod': return ReflectApply(v[action.name], v, a);\n      case 'constructMethod': return ReflectConstruct(v[action.name], a);\n      case 'getProp': return v[action.name];\n      case 'setProp': v[action.name] = a[0]; return;\n      case 'getElem': return v[valueOf(action.index)];\n      case 'setElem': v[valueOf(action.index)] = a[0]; return;\n      case 'call': return ReflectApply(v, undefined, a);\n      case 'construct': return ReflectConstruct(v, a);\n      case 'binary':\n        switch (action.operator) {\n          case '+': return v + a[0]; case '-': return v - a[0]; case '*': return v * a[0];\n          case '/': return v / a[0]; case '%': return v % a[0]; case '**': return v ** a[0];\n          case '|': return v | a[0]; case '&': return v & a[0]; case '^': return v ^ a[0];\n          case '<<': return v << a[0]; case '>>': return v >> a[0]; case '>>>': return v >>> a[0];\n        }\n        return;\n      case 'compare':\n        switch (action.operator) {\n          case '==': return v == a[0]; case '===': return v === a[0];\n          case '!=': return v != a[0]; case '!==': return v !== a[0];\n          case '<': return v < a[0]; case '<=': return v <= a[0];\n          case '>': return v > a[0]; case '>=': return v >= a[0];\n        }\n        return;\n      case 'unary':\n        switch (action.operator) {\n          case '-': return -v; case '+': return +v; case '!': return !v; case '~': return ~v;\n          case 'typeof': return typeof v; case 'void': return void v;\n        }\n        return;\n      case 'update': return action.operator === '++' ? v + 1 : v - 1;\n      case 'logical':\n        switch (action.operator) {\n          case '&&': return v && a[0]; case '||': return v || a[0]; case '??': return v ?? a[0];\n        }\n        return;\n      case 'iterate': { let n = 0; for (const x of v) { if (++n > 100) break; } return; }\n      case 'keys': { let n = 0; for (const k in v) { if (++n > 100) break; } return; }\n      case 'await': return;\n    }\n  }\n\n  function explore(id, v, probeArgs, flags, seed) {\n    if (exploring) return;\n    exploring = true;\n    try {\n      args = probeArgs;\n      canAwait = (flags & 1) !== 0;\n      mutable = (flags & 2) !== 0;\n      let action = results[id];\n      if (action === undefined) {\n        reseed(hashString(id) ^ seed);\n        for (let attempt = 0; attempt < 4 && action === undefined; attempt++) {\n          const candidate = chooseAction(v);\n          let ok = true;\n          try { perform(candidate, v); } catch (e) { ok = false; }\n          if (ok) action = candidate;\n        }\n        if (action === undefined) {\n          results[id] = null;\n          emit('EXPLORE_FAILURE: ' + id);\n        } else {\n          action.id = id;\n          results[id] = action;\n          emit('EXPLORE_ACTION: ' + JSONStringify(action));\n        }\n      } else if (action !== null) {\n        try { perform(action, v); } catch (e) {}\n      }\n    } catch (e) {\n      try { emit('EXPLORE_ERROR: ' + id + ' ' + e); } catch (e2) {}\n    }\n    exploring = false;\n  }\n  return explore;\n})();\ntry { %NeverOptimizeFunction(__redline_explore); } catch (e) {}\n"));

pub const kMaxProbes: i32 = 3;

pub unsafe fn IsBoring(v: *const Variable) -> bool {
    // Exploring `arguments`/`undefined`-like names makes little sense.
    op_eq_i8_char_traits_i8_1(
        (*v).name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"arguments".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        (*v).name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"undefined".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        (*v).name,
        basic_string_view::<i8, char_traits_i8> { __data_: c"NaN".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        (*v).name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Infinity".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    )
}

/// Prefers variables whose static type is unknown or object-like: those are
/// the ones where runtime inspection adds the most information.
pub unsafe fn ExploreWeight(v: *const Variable) -> f64 {
    match (*v).type_ {
        js_type::kUnknown | js_type::kObject | js_type::kClass | js_type::kFunction => 4.0,
        js_type::kArray
        | js_type::kTypedArray
        | js_type::kMap
        | js_type::kSet
        | js_type::kPromise
        | js_type::kRegExp
        | js_type::kArrayBuffer
        | js_type::kDate
        | js_type::kError
        | js_type::kDataView
        | js_type::kSharedArrayBuffer
        | js_type::kWeakMap
        | js_type::kWeakSet
        | js_type::kWeakRef
        | js_type::kFinalizationRegistry
        | js_type::kIterator
        | js_type::kDisposableStack
        | js_type::kAsyncDisposableStack
        | js_type::kTemporalInstant
        | js_type::kTemporalDuration
        | js_type::kTemporalPlainDate
        | js_type::kTemporalPlainTime
        | js_type::kTemporalPlainDateTime
        | js_type::kTemporalPlainYearMonth
        | js_type::kTemporalPlainMonthDay
        | js_type::kTemporalZonedDateTime
        | js_type::kIntlLocale => 2.0,
        _ => 1.0,
    }
}

pub unsafe fn LiteralFor(t: *mut Tree, arg: *const ExploreArg) -> *mut Expression {
    match (*arg).kind {
        explore_arg_kind::kVariable => {
            return Id(t, <basic_string<i8>>::to_string_view(&raw const (*arg).text)) as *mut Expression;
        }
        explore_arg_kind::kNumber => {
            return Num(
                t,
                strtod(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*arg).text),
                    std::ptr::null_mut::<*mut i8>(),
                ),
            ) as *mut Expression;
        }
        explore_arg_kind::kString => {
            return Str(t, <basic_string<i8>>::to_string_view(&raw const (*arg).text)) as *mut Expression;
        }
        explore_arg_kind::kBoolean => return Bool(t, (*arg).flag) as *mut Expression,
        explore_arg_kind::kBigInt => {
            return BigInt(t, <basic_string<i8>>::to_string_view(&raw const (*arg).text)) as *mut Expression;
        }
        explore_arg_kind::kNull => return Null(t) as *mut Expression,
        explore_arg_kind::kUndefined => return Undefined(t) as *mut Expression,
        _ => {}
    }
    Undefined(t) as *mut Expression
}

/// The statement `try { __redline_explore("id", v, [args], flags, seed); } catch
/// (e) {}`.
pub unsafe fn MakeExploreProbe(
    t: *mut Tree,
    probe: *const ExploreProbe,
    mutable_variable: bool,
    seed: u32,
) -> *mut Statement {
    let mut args = __Cr_vector_Expression_ptr_1a37f::new();
    let _args = rt::guard(&raw mut args);
    __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(
        &raw mut args,
        vector_ExploreArg::size(&raw const (*probe).args),
    );
    for arg in rt::each(
        vector_ExploreArg::begin_const(&raw const (*probe).args).__i_,
        vector_ExploreArg::end_const(&raw const (*probe).args).__i_,
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, LiteralFor(t, arg));
    }
    let flags: i32 = if (*probe).can_await { 1 } else { 0 } | if mutable_variable { 2 } else { 0 };
    {
        rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
        let mut t_3 = rt::room!([*mut Expression; 3]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        RuntimeAssistedMutator::MakeProbe(t, *ExploreMutator_kProbeFunction.p(), probe, {
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        *t_2.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args);
                        t_3 = [
                            Array(t, t_2.live()) as *mut Expression,
                            Num(t, flags as f64) as *mut Expression,
                            Num(t, seed as f64) as *mut Expression,
                        ];
                        &raw const t_3
                    } as *const *mut Expression,
                    __size_: 3,
                },
            );
            t_1.live()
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
    pub args: vector_JsonValue,
}

impl rt::Destroy for Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action) { Action::dtor(this) }
}

impl Action {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).id);
        <basic_string<i8>>::ctor(&raw mut (*this).op);
        <basic_string<i8>>::ctor(&raw mut (*this).name);
        <basic_string<i8>>::ctor(&raw mut (*this).op_text);
        JsonValue::ctor(&raw mut (*this).index);
        (*this).args = vector_JsonValue::new();
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).id, &raw mut (*p1).id);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).op, &raw mut (*p1).op);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).op_text, &raw mut (*p1).op_text);
        JsonValue::redline_op_assign_JsonValue_ref_7f82a(&raw mut (*this).index, &raw mut (*p1).index);
        vector_JsonValue::__Cr_op_assign_vector_JsonValue_ref_79121(&raw mut (*this).args, &raw mut (*p1).args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsonValue::__Cr_dtor_e9a72(&raw mut (*this).args);
        JsonValue::dtor(&raw mut (*this).index);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).op_text);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).op);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).id);
    }
}

pub unsafe fn ParseAction(json: *const JsonValue, action: *mut Action) -> bool {
    if !JsonValue::is_object(json) {
        return false;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        JsonValue::GetString(
            t_1.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"id".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*action).id, t_1.live());
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        JsonValue::GetString(
            t_2.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"op".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*action).op, t_2.live());
    }
    {
        rt::temp!(t_3, basic_string<i8>);
        JsonValue::GetString(
            t_3.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*action).name, t_3.live());
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        JsonValue::GetString(
            t_4.p(),
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"operator".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*action).op_text, t_4.live());
    }
    JsonValue::redline_op_assign_JsonValue_ref_4cc56(
        &raw mut (*action).index,
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"index".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ),
    );
    let args = JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"args".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_array(args) {
        let range_1 = JsonValue::as_array(args);
        for a in rt::each(vector_JsonValue::begin_const(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
            vector_JsonValue::__Cr_push_back_JsonValue_ref_b6407(&raw mut (*action).args, a);
        }
    }
    !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*action).id)
        && !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*action).op)
}

/// Maps an argument descriptor to an expression; nullptr if malformed.
pub unsafe fn ExpressionFor(b: *mut Builder, probe: *const ExploreProbe, input: *const JsonValue) -> *mut Expression {
    let t = Builder::tree(b);
    if !JsonValue::is_object(input) {
        return std::ptr::null_mut::<Expression>();
    }
    if JsonValue::Has(
        input,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ) {
        let i = JsonValue::GetInt(
            input,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            -1,
        );
        if i < 0 || i as usize >= vector_ExploreArg::size(&raw const (*probe).args) {
            return std::ptr::null_mut::<Expression>();
        }
        return LiteralFor(t, vector_ExploreArg::op_index_const(&raw const (*probe).args, i as usize));
    }
    if JsonValue::Has(
        input,
        basic_string_view::<i8, char_traits_i8> { __data_: c"n".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ) {
        return {
            rt::temp!(t_1, basic_string<i8>);
            JsonValue::GetString(
                t_1.p(),
                input,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"n".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"0".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            Num(t, strtod(<basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()), std::ptr::null_mut::<*mut i8>()))
                as *mut Expression
        };
    }
    if JsonValue::Has(
        input,
        basic_string_view::<i8, char_traits_i8> { __data_: c"s".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::GetString(
                t_2.p(),
                input,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"s".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
            );
            Str(t, <basic_string<i8>>::to_string_view(t_2.live())) as *mut Expression
        };
    }
    if JsonValue::Has(
        input,
        basic_string_view::<i8, char_traits_i8> { __data_: c"bi".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) {
        return {
            rt::temp!(t_3, basic_string<i8>);
            JsonValue::GetString(
                t_3.p(),
                input,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"bi".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"0".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            BigInt(t, <basic_string<i8>>::to_string_view(t_3.live())) as *mut Expression
        };
    }
    if JsonValue::Has(
        input,
        basic_string_view::<i8, char_traits_i8> { __data_: c"b".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ) {
        return Bool(
            t,
            JsonValue::GetBool(
                input,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"b".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                false,
            ),
        ) as *mut Expression;
    }
    if JsonValue::Has(
        input,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ) {
        let p0 = Builder::FreshName(
            b,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let p1 = Builder::FreshName(
            b,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        return {
            let mut t_5 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_4, vector_string_view);
            vector_string_view::__Cr_ctor_T_494ed(
                t_4.p(),
                initializer_list_string_view {
                    __begin_: {
                        t_5 = [p0, p1];
                        &raw const t_5
                    } as *const basic_string_view<i8, char_traits_i8>,
                    __size_: 2,
                },
            );
            ArrowExpr(t, t_4.live(), Id(t, p0) as *mut Expression, false) as *mut Expression
        };
    }
    Undefined(t) as *mut Expression
}

pub unsafe fn OpFromText_BinaryOp(
    text: *const basic_string<i8>,
    out: *mut BinaryOp,
    first: BinaryOp,
    last: BinaryOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = i as BinaryOp;
        if op_eq_i8_char_traits_i8_allocator_i8(text, OperatorText_BinaryOp(op)) {
            *out = op;
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn OpFromText_LogicalOp(
    text: *const basic_string<i8>,
    out: *mut LogicalOp,
    first: LogicalOp,
    last: LogicalOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = i as LogicalOp;
        if op_eq_i8_char_traits_i8_allocator_i8(text, OperatorText_LogicalOp(op)) {
            *out = op;
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn OpFromText_UnaryOp(
    text: *const basic_string<i8>,
    out: *mut UnaryOp,
    first: UnaryOp,
    last: UnaryOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = i as UnaryOp;
        if op_eq_i8_char_traits_i8_allocator_i8(text, OperatorText(op)) {
            *out = op;
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn Access(t: *mut Tree, object: *mut Expression, name: *const basic_string<i8>) -> *mut Expression {
    if IsIdentifierName(<basic_string<i8>>::to_string_view(name)) {
        return Member(t, object, <basic_string<i8>>::to_string_view(name)) as *mut Expression;
    }
    Index(t, object, Str(t, <basic_string<i8>>::to_string_view(name)) as *mut Expression) as *mut Expression
}

/// Builds the statements for `action` on `probe.variable`; empty if the
/// action cannot be expressed (malformed or not applicable).
pub unsafe fn StatementsFor(
    ret: *mut __Cr_vector_Statement_ptr_35b77,
    b: *mut Builder,
    probe: *const ExploreProbe,
    action: *const Action,
    describe: *mut basic_string<i8>,
) {
    let mut t = Builder::tree(b);
    *ret = __Cr_vector_Statement_ptr_35b77::new();
    let _out = rt::guard(ret);
    let var = StatementsFor_Lambda_551 { t: &raw mut t, probe };
    let mut args = __Cr_vector_Expression_ptr_1a37f::new();
    let _args = rt::guard(&raw mut args);
    for a in rt::each(
        vector_JsonValue::begin_const(&raw const (*action).args).__i_,
        vector_JsonValue::end_const(&raw const (*action).args).__i_,
    ) {
        let e = ExpressionFor(b, probe, a);
        if e.is_null() {
            core::mem::forget(_out);
            return;
        }
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut args, e);
    }
    let result = StatementsFor_Lambda_560 { out: ret, t: &raw mut t, b };
    let op = &raw const (*action).op;
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_2.p(),
                    &raw const (*probe).variable,
                    c" ".as_ptr(),
                );
                t_2.live()
            },
            op,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(describe, t_1.live());
    }
    if op_eq_i8_char_traits_i8_allocator_i8(op, c"callMethod".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(op, c"constructMethod".as_ptr())
    {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*action).name) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c" ".as_ptr(), &raw const (*action).name);
            <basic_string<i8>>::op_add_assign_string_ref(describe, t_3.live());
        }
        let callee =
            Access(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, &raw const (*action).name);
        {
            rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            StatementsFor_Lambda_560::call(
                &raw const result,
                if op_eq_i8_char_traits_i8_allocator_i8(op, c"callMethod".as_ptr()) {
                    Call(t, callee, {
                        *t_4.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args);
                        t_4.live()
                    }) as *mut Expression
                } else {
                    New(t, callee, {
                        *t_5.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args);
                        t_5.live()
                    }) as *mut Expression
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"getProp".as_ptr()) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*action).name) {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c" ".as_ptr(), &raw const (*action).name);
            <basic_string<i8>>::op_add_assign_string_ref(describe, t_6.live());
        }
        StatementsFor_Lambda_560::call(
            &raw const result,
            Access(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, &raw const (*action).name),
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"setProp".as_ptr()) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*action).name)
            || __Cr_vector_Expression_ptr_1a37f::size(&raw const args) != 1
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_7.p(), c" ".as_ptr(), &raw const (*action).name);
            <basic_string<i8>>::op_add_assign_string_ref(describe, t_7.live());
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            ret,
            ExprStmt(
                t,
                Assign(
                    t,
                    Access(
                        t,
                        StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                        &raw const (*action).name,
                    ),
                    *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut args, 0),
                    assign_op::kAssign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"getElem".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(op, c"setElem".as_ptr())
    {
        let index = ExpressionFor(b, probe, &raw const (*action).index);
        if index.is_null() {
            core::mem::forget(_out);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(op, c"getElem".as_ptr()) {
            StatementsFor_Lambda_560::call(
                &raw const result,
                Index(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, index) as *mut Expression,
            );
        } else {
            if __Cr_vector_Expression_ptr_1a37f::size(&raw const args) != 1 {
                core::mem::forget(_out);
                return;
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                ret,
                ExprStmt(
                    t,
                    Assign(
                        t,
                        Index(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, index)
                            as *mut Expression,
                        *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut args, 0),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ) as *mut Statement,
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"call".as_ptr()) {
        StatementsFor_Lambda_560::call(
            &raw const result,
            Call(
                t,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"construct".as_ptr()) {
        StatementsFor_Lambda_560::call(
            &raw const result,
            New(
                t,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"binary".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(op, c"compare".as_ptr())
    {
        let mut bop: BinaryOp = 0;
        if __Cr_vector_Expression_ptr_1a37f::size(&raw const args) != 1
            || !OpFromText_BinaryOp(&raw const (*action).op_text, &raw mut bop, binary_op::kEq, binary_op::kInstanceof)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_8.p(), c" ".as_ptr(), &raw const (*action).op_text);
            <basic_string<i8>>::op_add_assign_string_ref(describe, t_8.live());
        }
        StatementsFor_Lambda_560::call(
            &raw const result,
            Binary(
                t,
                bop,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut args, 0),
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"logical".as_ptr()) {
        let mut lop: LogicalOp = 0;
        if __Cr_vector_Expression_ptr_1a37f::size(&raw const args) != 1
            || !OpFromText_LogicalOp(&raw const (*action).op_text, &raw mut lop, logical_op::kOr, logical_op::kNullish)
        {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_9.p(), c" ".as_ptr(), &raw const (*action).op_text);
            <basic_string<i8>>::op_add_assign_string_ref(describe, t_9.live());
        }
        StatementsFor_Lambda_560::call(
            &raw const result,
            Logical(
                t,
                lop,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut args, 0),
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"unary".as_ptr()) {
        let mut uop: UnaryOp = 0;
        if !OpFromText_UnaryOp(&raw const (*action).op_text, &raw mut uop, unary_op::kMinus, unary_op::kDelete) {
            core::mem::forget(_out);
            return;
        }
        if uop == unary_op::kDelete {
            core::mem::forget(_out);
            return;
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_10.p(), c" ".as_ptr(), &raw const (*action).op_text);
            <basic_string<i8>>::op_add_assign_string_ref(describe, t_10.live());
        }
        StatementsFor_Lambda_560::call(
            &raw const result,
            Unary(t, uop, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"update".as_ptr()) {
        let mut uop: UpdateOp = if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*action).op_text, c"--".as_ptr()) {
            update_op::kDecrement
        } else {
            update_op::kIncrement
        };
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            ret,
            ExprStmt(
                t,
                Update(
                    t,
                    uop,
                    /* prefix= */ false,
                    StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"iterate".as_ptr()) {
        let counter = Builder::FreshName(
            b,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let element = Builder::FreshName(
            b,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"e".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            ret,
            Let(t, counter, Num(t, 0.0) as *mut Expression) as *mut Statement,
        );
        let guard = If(
            t,
            Binary(
                t,
                binary_op::kGreaterThan,
                Update(t, update_op::kIncrement, /* prefix= */ true, Id(t, counter) as *mut Expression)
                    as *mut Expression,
                Num(t, 1e02) as *mut Expression,
            ) as *mut Expression,
            Break(t, basic_string_view::<i8, char_traits_i8>::new()) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement;
        {
            let mut t_12 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_11, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                ret,
                ForOf(
                    t,
                    variable_kind::kConst,
                    element,
                    StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                    Block(t, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_11.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_12 = [guard];
                                    &raw const t_12
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_11.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"keys".as_ptr()) {
        let keys = Builder::FreshName(
            b,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let key = Builder::FreshName(
            b,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"k".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            ret,
            Let(t, keys, Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0) as *mut Expression)
                as *mut Statement,
        );
        let body: *mut Statement = {
            let mut t_14 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
            ExprStmt(
                t,
                CallMethod(
                    t,
                    Id(t, keys) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"push".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_13.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_14 = [Id(t, key) as *mut Expression];
                                    &raw const t_14
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_13.live()
                    },
                ) as *mut Expression,
            ) as *mut Statement
        };
        {
            let mut t_16 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_15, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                ret,
                ForIn(
                    t,
                    variable_kind::kConst,
                    key,
                    StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                    Block(t, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_15.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_16 = [body];
                                    &raw const t_16
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_15.live()
                    }) as *mut Statement,
                ) as *mut Statement,
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"await".as_ptr()) {
        if !(*probe).can_await {
            core::mem::forget(_out);
            return;
        }
        StatementsFor_Lambda_560::call(
            &raw const result,
            Await(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression) as *mut Expression,
        );
    } else {
        core::mem::forget(_out);
        return;
    }
    core::mem::forget(_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementsFor_Lambda_551 {
    pub t: *mut *mut Tree,
    pub probe: *const ExploreProbe,
}

impl StatementsFor_Lambda_551 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Identifier {
        Id(*(*this).t, <basic_string<i8>>::to_string_view(&raw const (*(*this).probe).variable))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementsFor_Lambda_560 {
    pub out: *mut __Cr_vector_Statement_ptr_35b77,
    pub t: *mut *mut Tree,
    pub b: *mut Builder,
}

impl StatementsFor_Lambda_560 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut Expression) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            (*this).out,
            Let(
                *(*this).t,
                Builder::FreshName(
                    (*this).b,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"r".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                value,
            ) as *mut Statement,
        );
    }
}

impl RuntimeAssistedMutator {
    /// The statement `try { function("id", v, extra...); } catch (e) {}`.
    pub unsafe fn MakeProbe(
        t: *mut Tree,
        function: basic_string_view<i8, char_traits_i8>,
        probe: *const ExploreProbe,
        extra: *const __Cr_vector_Expression_ptr_1a37f,
    ) -> *mut Statement {
        rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
            args,
            initializer_list::<*mut Expression> {
                __begin_: &[
                    Str(t, <basic_string<i8>>::to_string_view(&raw const (*probe).id)) as *mut Expression,
                    Id(t, <basic_string<i8>>::to_string_view(&raw const (*probe).variable)) as *mut Expression,
                ] as *const [*mut Expression; 2] as *const *mut Expression,
                __size_: 2,
            },
        );
        let _args = rt::guard(args);
        for e in rt::values(
            __Cr_vector_Expression_ptr_1a37f::begin_const(extra).__i_,
            __Cr_vector_Expression_ptr_1a37f::end_const(extra).__i_,
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(args, e);
        }
        let call = Call(
            t,
            Id(t, function) as *mut Expression,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
        );
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Statement> {
                    __begin_: {
                        t_2 = [ExprStmt(t, call as *mut Expression) as *mut Statement];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Try(
                t,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_3.p() = __Cr_vector_Statement_ptr_35b77::new();
                    t_3.live()
                },
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            ) as *mut Statement
        }
    }

    /// Finds the probe statement for `id` (the try statement wrapping the call
    /// of `function`), or nullptr.
    pub unsafe fn FindProbe(
        b: *mut Builder,
        mut function: basic_string_view<i8, char_traits_i8>,
        id: *const basic_string<i8>,
    ) -> *mut Statement {
        rt::local!(calls, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_09347(
                t_1.p(),
                RuntimeAssistedMutator_FindProbe_Lambda { function: &raw mut function, id },
            );
            Builder::Collect(calls, b, t_1.live());
        }
        let _calls = rt::guard(calls);
        if __Cr_vector_Node_ptr_bfb49::empty(calls) {
            return std::ptr::null_mut::<Statement>();
        }
        let statement = Builder::EnclosingStatement(b, *__Cr_vector_Node_ptr_bfb49::op_index(calls, 0));
        if statement.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        let block = Builder::ParentOf(b, statement as *mut Node);
        let try_statement: *mut Node =
            if !block.is_null() { Builder::ParentOf(b, block) } else { std::ptr::null_mut::<Node>() };
        if !try_statement.is_null() && (*try_statement).Is::<{ TryStatement::kKind }>() {
            return Node::Cast::<TryStatement>(try_statement) as *mut Statement;
        }
        statement
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutator_FindProbe_Lambda {
    pub function: *mut basic_string_view<i8, char_traits_i8>,
    pub id: *const basic_string<i8>,
}

impl RuntimeAssistedMutator_FindProbe_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let call = Node::As::<CallExpression, { CallExpression::kKind }>(n);
        if call.is_null() || __Cr_vector_Expression_ptr_1a37f::empty(&raw const (*call).arguments) {
            return false;
        }
        let callee = Node::As::<Identifier, { Identifier::kKind }>((*call).callee as *mut Node);
        if callee.is_null() || !op_eq_i8_char_traits_i8_1((*callee).name, *(*this).function) {
            return false;
        }
        let literal = Node::As::<StringLiteral, { StringLiteral::kKind }>(*__Cr_vector_Expression_ptr_1a37f::op_index(
            &raw mut (*call).arguments,
            0,
        ) as *mut Node);
        !literal.is_null() && op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*literal).value, (*this).id)
    }
}

impl ExploreMutator {
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Explore".as_ptr(), rt::zeroed!(allocator<i8>));
            RuntimeAssistedMutator::ctor(
                this as *mut RuntimeAssistedMutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"inspects variables at runtime and performs an action fitting their actual value"
                        .as_ptr(),
                    __size_: 79,
                    _of: std::marker::PhantomData,
                },
                3.0,
                false,
                1,
            );
        }
        *(this as *mut *const rt::Table) = &raw const ExploreMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn runtime(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(kExploreRuntime.p() as *const i8)
    }

    pub unsafe fn Apply(
        this: *mut Self,
        builder: *mut Builder,
        probes: *const vector_ExploreProbe,
        fuzzout: *const basic_string<i8>,
        p4: *mut MutationContext,
        detail: *mut basic_string<i8>,
    ) -> i32 {
        ApplyExploreActions(builder, probes, fuzzout, detail)
    }

    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        vector_ExploreProbe::__Cr_clear_a3dc7(&raw mut (*ctx).probes);
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Builder::InsertionSlots(slots, b);
        let _slots = rt::guard(slots);
        if __Cr_vector_Slot_60d2d::empty(slots) {
            return false;
        }
        let wanted: i32 = 1i32.wrapping_add(Random::SmallCount(r, kMaxProbes - 1, 0.5));
        let seed = Random::Next(r) as u32;
        let mut insertions = vector_pair_Slot_Statement_ptr::new();
        let _insertions = rt::guard(&raw mut insertions);
        let mut explored = vector_string::new();
        let _explored = rt::guard(&raw mut explored);
        let mut attempt: i32 = 0;
        while attempt < 4i32.wrapping_mul(wanted)
            && (vector_ExploreProbe::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot =
                    __Cr_vector_Slot_60d2d::op_index(slots, Random::Index(r, __Cr_vector_Slot_60d2d::size(slots)))
                        as *const Builder_Slot;
                rt::local!(syntax, Builder_Context);
                Builder::ContextAtSlot(syntax, b, slot);
                let _syntax = rt::guard(syntax);
                if (*syntax).in_class_field {
                    break 'next;
                }
                rt::local!(visible, vector_Variable);
                Builder::VisibleAtSlot(visible, b, slot);
                let _visible = rt::guard(visible);
                let mut candidates = vector_const_Variable_ptr::new();
                let _candidates = rt::guard(&raw mut candidates);
                let mut weights = vector_f64::new();
                let _weights = rt::guard(&raw mut weights);
                for v in rt::each(vector_Variable::begin(visible).__i_, vector_Variable::end(visible).__i_) {
                    if IsBoring(v) {
                        continue;
                    }
                    if {
                        rt::temp!(t_1, basic_string<i8>);
                        !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                            find___wrap_iter_string_ptr_string(
                                vector_string::begin(&raw mut explored),
                                vector_string::end(&raw mut explored),
                                {
                                    <basic_string<i8>>::ctor_string_view_0(
                                        t_1.p(),
                                        (*v).name,
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_1.live()
                                },
                            ),
                            vector_string::end(&raw mut explored),
                        )
                    } {
                        continue;
                    }
                    vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
                    vector_f64::__Cr_push_back_T_780bf(&raw mut weights, ExploreWeight(v));
                }
                if vector_const_Variable_ptr::empty(&raw const candidates) {
                    break 'next;
                }
                let target =
                    *vector_const_Variable_ptr::op_index(&raw mut candidates, Random::Weighted(r, &raw const weights));
                rt::local!(probe, ExploreProbe);
                ExploreProbe::ctor(probe);
                let _probe = rt::guard(probe);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    StringPrintf(t_2.p(), c"e%u".as_ptr(), rt::va!((Random::Next(r) % 100000) as u32));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*probe).id, t_2.live());
                }
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(t_3.p(), (*target).name, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*probe).variable, t_3.live());
                }
                (*probe).can_await = (*syntax).in_async && !(*syntax).in_static_block;
                // Up to 4 other visible variables plus a literal or two as arguments.
                let mut others = vector_const_Variable_ptr::new();
                let _others = rt::guard(&raw mut others);
                for v in rt::each(vector_Variable::begin(visible).__i_, vector_Variable::end(visible).__i_) {
                    if !op_eq_i8_char_traits_i8_1((*v).name, (*target).name) && !IsBoring(v) {
                        vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut others, v);
                    }
                }
                let mut i: i32 = 0;
                while i < 4 && !vector_const_Variable_ptr::empty(&raw const others) {
                    {
                        let index = Random::Index(r, vector_const_Variable_ptr::size(&raw const others));
                        rt::local!(arg, ExploreArg);
                        ExploreArg::ctor(arg);
                        let _arg = rt::guard(arg);
                        (*arg).kind = explore_arg_kind::kVariable;
                        {
                            rt::temp!(t_4, basic_string<i8>);
                            <basic_string<i8>>::ctor_string_view_0(
                                t_4.p(),
                                (**vector_const_Variable_ptr::op_index(&raw mut others, index)).name,
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*arg).text, t_4.live());
                        }
                        vector_ExploreArg::push_back_ExploreArg_ref(&raw mut (*probe).args, arg);
                        vector_const_Variable_ptr::__Cr_erase_T_95407(
                            &raw mut others,
                            __wrap_iter::<*const *const Variable>::new_T_56(
                                vector_const_Variable_ptr::begin(&raw mut others)
                                    .__Cr_op_add_isize_const_972f5(index as isize),
                            ),
                        );
                    }
                    i = i.wrapping_add(1);
                }
                {
                    rt::local!(arg, ExploreArg);
                    ExploreArg::ctor(arg);
                    let _arg_2 = rt::guard(arg);
                    (*arg).kind = explore_arg_kind::kNumber;
                    let numbers = Environment::numbers((*ctx).env);
                    let n = *vector_f64::op_index_const(numbers, Random::Index(r, vector_f64::size(numbers)));
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        StringPrintf(t_5.p(), c"%.17g".as_ptr(), rt::va!(n));
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*arg).text, t_5.live());
                    }
                    if <basic_string<i8>>::find_i8_ptr_usize_const(&raw const (*arg).text, c"nan".as_ptr(), 0)
                        != usize::MAX
                        || <basic_string<i8>>::find_i8_ptr_usize_const(&raw const (*arg).text, c"inf".as_ptr(), 0)
                            != usize::MAX
                    {
                        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*arg).text, c"0".as_ptr());
                    }
                    vector_ExploreArg::push_back_ExploreArg_ref(&raw mut (*probe).args, arg);
                }
                if Random::Coin(r) {
                    rt::local!(arg, ExploreArg);
                    ExploreArg::ctor(arg);
                    let _arg_3 = rt::guard(arg);
                    (*arg).kind = explore_arg_kind::kString;
                    let strings = Environment::strings((*ctx).env);
                    {
                        let t_9: allocator<i8> = rt::zeroed!(allocator<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        let p_7 = vector_string_view::op_index_const(
                            strings,
                            Random::Index(r, vector_string_view::size(strings)),
                        );
                        <basic_string<i8>>::ctor_string_view_0(t_6.p(), *p_7, t_9);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*arg).text, t_6.live());
                    }
                    vector_ExploreArg::push_back_ExploreArg_ref(&raw mut (*probe).args, arg);
                }
                let statement = MakeExploreProbe(Builder::tree(b), probe, !(*target).is_constant, seed);
                vector_pair_Slot_Statement_ptr::emplace_back_Slot_ref(&raw mut insertions, slot, statement);
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut explored, &raw const (*probe).variable);
                vector_ExploreProbe::push_back_ExploreProbe_ref(&raw mut (*ctx).probes, probe);
            }
            attempt = attempt.wrapping_add(1);
        }
        if vector_ExploreProbe::empty(&raw const (*ctx).probes) {
            return false;
        }
        // Insert back to front within each list so that earlier slot indices stay
        // valid; different lists do not interfere.
        stable_sort_779f(
            vector_pair_Slot_Statement_ptr::begin(&raw mut insertions),
            vector_pair_Slot_Statement_ptr::end(&raw mut insertions),
            ExploreMutator_Mutate_Lambda { _empty: 0 },
        );
        let mut begin_3 = vector_pair_Slot_Statement_ptr::begin(&raw mut insertions);
        let end_3 = vector_pair_Slot_Statement_ptr::end(&raw mut insertions);
        while !__Cr_op_eq_T_T_bc68b::<pair<Builder_Slot, *mut Statement>>(begin_3, end_3) {
            let parts = begin_3.op_deref();
            let slot = __Cr_get_T_598_fcd71::<Builder_Slot, *mut Statement>(parts);
            let statement = __Cr_get_T_598_ee0ff::<Builder_Slot, *mut Statement>(parts);
            Builder::Insert(b, slot, *statement);
            __wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut begin_3);
        }
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            vector_ExploreProbe::begin(&raw mut (*ctx).probes).__i_,
            vector_ExploreProbe::end(&raw mut (*ctx).probes).__i_,
        ) {
            {
                rt::temp!(t_10, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_10.p(), c" ".as_ptr(), &raw const (*p).variable);
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*ctx).detail, t_10.live());
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutator_Mutate_Lambda {
    pub _empty: u8,
}

impl ExploreMutator_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_ed11(
        this: *const Self,
        x: *const pair<Builder_Slot, *mut Statement>,
        y: *const pair<Builder_Slot, *mut Statement>,
    ) -> bool {
        (*x).first.index > (*y).first.index
    }
}

/// Rewrites the probes in `builder`'s tree according to the actions in the
/// target's fuzzout output (see ExploreMutator::Apply).
pub unsafe fn ApplyExploreActions(
    b: *mut Builder,
    probes: *const vector_ExploreProbe,
    fuzzout: *const basic_string<i8>,
    detail: *mut basic_string<i8>,
) -> i32 {
    let mut actions = unordered_map_string_Action::new();
    let _actions = rt::guard(&raw mut actions);
    let mut start: usize = 0;
    while start < <basic_string<i8>>::__Cr_size_const_a6eef(fuzzout) {
        let mut nl = <basic_string<i8>>::find(fuzzout, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = <basic_string<i8>>::__Cr_size_const_a6eef(fuzzout);
        }
        let line = basic_string_view::<i8, char_traits_i8>::new_T(
            <basic_string<i8>>::__Cr_data_const_40dc9(fuzzout).add(start),
            nl.wrapping_sub(start),
        );
        start = nl.wrapping_add(1);
        if !line.__Cr_starts_with_string_view_const_5617b(*ApplyExploreActions_kAction.p()) {
            continue;
        }
        rt::local!(json, JsonValue);
        JsonValue::ctor(json);
        let _json = rt::guard(json);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !JsonValue::Parse(line.__Cr_substr_usize_usize_const_620df(16, usize::MAX), json, error) {
            Log(
                log_level::kVerbose,
                c"explore".as_ptr(),
                c"unparsable action: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            continue;
        }
        rt::local!(action, Action);
        Action::ctor(action);
        let _action = rt::guard(action);
        if ParseAction(json, action) {
            Action::op_assign(
                unordered_map_string_Action::__Cr_op_index_string_ref_37014(&raw mut actions, &raw const (*action).id),
                action,
            );
        }
    }
    let mut applied: i32 = 0;
    rt::local!(description, basic_string<i8>);
    <basic_string<i8>>::ctor(description);
    let _description = rt::guard(description);
    for probe in rt::each(vector_ExploreProbe::begin_const(probes).__i_, vector_ExploreProbe::end_const(probes).__i_) {
        let statement =
            RuntimeAssistedMutator::FindProbe(b, *ExploreMutator_kProbeFunction.p(), &raw const (*probe).id);
        if statement.is_null() {
            continue;
        }
        let slot = Builder::SlotOf(b, statement);
        if !Builder_Slot::valid(&raw const slot) {
            continue;
        }
        let mut replacement = __Cr_vector_Statement_ptr_35b77::new();
        let _replacement = rt::guard(&raw mut replacement);
        let it = unordered_map_string_Action::__Cr_find_string_ref_58c91(&raw mut actions, &raw const (*probe).id);
        if !__Cr_op_eq_T_T_95895::<basic_string<i8>, Action>(it, unordered_map_string_Action::end(&raw mut actions)) {
            rt::local!(describe, basic_string<i8>);
            <basic_string<i8>>::ctor(describe);
            let _describe = rt::guard(describe);
            {
                rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
                StatementsFor(t_2.p(), b, probe, &raw const (*it.op_arrow()).second, describe);
                __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut replacement, t_2.live());
            }
            if !__Cr_vector_Statement_ptr_35b77::empty(&raw const replacement) {
                applied = applied.wrapping_add(1);
                if !<basic_string<i8>>::__Cr_empty_const_672c8(description) {
                    <basic_string<i8>>::op_add_assign_i8_ptr(description, c"; ".as_ptr());
                }
                <basic_string<i8>>::op_add_assign_string_ref(description, describe);
            }
        }
        Builder::Remove(b, &raw const slot);
        if !__Cr_vector_Statement_ptr_35b77::empty(&raw const replacement) {
            Builder::InsertAll(b, &raw const slot, &raw const replacement);
        }
    }
    if !detail.is_null() {
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"explored ".as_ptr(), description);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(detail, t_3.live());
        }
    }
    applied
}

pub static ApplyExploreActions_kAction: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"EXPLORE_ACTION: ".as_ptr(),
        __size_: 16,
        _of: std::marker::PhantomData,
    });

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
    pub kind: ExploreArg_Kind,
    /// variable name, number/bigint digits or string value
    pub text: basic_string<i8>,
    /// boolean value
    pub flag: bool,
}

impl rt::Destroy for ExploreArg {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreArg) { ExploreArg::dtor(this) }
}

impl ExploreArg {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).kind = explore_arg_kind::kUndefined;
        <basic_string<i8>>::ctor(&raw mut (*this).text);
        (*this).flag = false;
    }

    #[inline]
    pub unsafe fn redline_ctor_ExploreArg_ref_0c687(this: *mut Self, p1: *const Self) {
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).text, &raw const (*p1).text);
        (*this).flag = (*p1).flag;
    }

    #[inline]
    pub unsafe fn redline_ctor_ExploreArg_ref_cf0e3(this: *mut Self, p1: *mut Self) {
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).text, &raw mut (*p1).text);
        (*this).flag = (*p1).flag;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).text); }
}

pub type ExploreArg_Kind = i32;
pub mod explore_arg_kind {
    pub const kVariable: i32 = 0;
    pub const kNumber: i32 = 1;
    pub const kString: i32 = 2;
    pub const kBoolean: i32 = 3;
    pub const kBigInt: i32 = 4;
    pub const kUndefined: i32 = 5;
    pub const kNull: i32 = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreProbe {
    /// "e<N>"/"p<N>", unique within the program
    pub id: basic_string<i8>,
    /// explored/probed variable
    pub variable: basic_string<i8>,
    pub args: vector_ExploreArg,
    /// the probe sits in an async function
    pub can_await: bool,
}

impl rt::Destroy for ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreProbe) { ExploreProbe::dtor(this) }
}

impl ExploreProbe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).id);
        <basic_string<i8>>::ctor(&raw mut (*this).variable);
        (*this).args = vector_ExploreArg::new();
        (*this).can_await = false;
    }

    #[inline]
    pub unsafe fn ctor_ExploreProbe_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).id, &raw mut (*p1).id);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).variable, &raw mut (*p1).variable);
        (*this).args = vector_ExploreArg::__Cr_new_T_8c437(&raw mut (*p1).args);
        (*this).can_await = (*p1).can_await;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ExploreArg::__Cr_dtor_3cb7c(&raw mut (*this).args);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).variable);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).id);
    }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutator_vtable {
    pub destroy: unsafe fn(*mut RuntimeAssistedMutator),
    pub delete: unsafe fn(*mut RuntimeAssistedMutator),
    pub description: unsafe fn(*const RuntimeAssistedMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut RuntimeAssistedMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const RuntimeAssistedMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut RuntimeAssistedMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const RuntimeAssistedMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Apply: unsafe fn(
        *mut RuntimeAssistedMutator,
        *mut Builder,
        *const vector_ExploreProbe,
        *const basic_string<i8>,
        *mut MutationContext,
        *mut basic_string<i8>,
    ) -> i32,
}

pub static RuntimeAssistedMutator_VTABLE: rt::Const<(rt::VTable<RuntimeAssistedMutator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RuntimeAssistedMutator_vtable {
            destroy: RuntimeAssistedMutator::dtor,
            delete: |p0| unsafe {
                RuntimeAssistedMutator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
            Mutate: |p0, p1, p2| rt::pure_virtual(),
            runtime_assisted: RuntimeAssistedMutator::runtime_assisted,
            SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
            runtime: |p0| rt::pure_virtual(),
            Apply: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        },
    },));

impl RuntimeAssistedMutator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: *mut basic_string<i8>,
        p2: basic_string_view<i8, char_traits_i8>,
        p3: f64,
        p4: bool,
        p5: i32,
    ) {
        Mutator::ctor(this as *mut Mutator, p1, p2, p3, p4, p5);
        (*this).base.base.vptr = &raw const RuntimeAssistedMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    #[inline]
    pub unsafe fn runtime_assisted(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutator {
    pub base: RuntimeAssistedMutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreMutator_vtable {
    pub destroy: unsafe fn(*mut ExploreMutator),
    pub delete: unsafe fn(*mut ExploreMutator),
    pub description: unsafe fn(*const ExploreMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut ExploreMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ExploreMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut ExploreMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ExploreMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Apply: unsafe fn(
        *mut ExploreMutator,
        *mut Builder,
        *const vector_ExploreProbe,
        *const basic_string<i8>,
        *mut MutationContext,
        *mut basic_string<i8>,
    ) -> i32,
}

pub static ExploreMutator_VTABLE: rt::Const<(rt::VTable<ExploreMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExploreMutator_vtable {
        destroy: ExploreMutator::dtor,
        delete: |p0| unsafe {
            ExploreMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: ExploreMutator::Mutate,
        runtime_assisted: |p0| unsafe { RuntimeAssistedMutator::runtime_assisted(p0 as *const RuntimeAssistedMutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
        runtime: ExploreMutator::runtime,
        Apply: ExploreMutator::Apply,
    },
},));

impl ExploreMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RuntimeAssistedMutator::dtor(this as *mut RuntimeAssistedMutator); }
}

/// Name of the runtime helper function the probes call.
pub static ExploreMutator_kProbeFunction: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"__redline_explore".as_ptr(),
        __size_: 17,
        _of: std::marker::PhantomData,
    });
