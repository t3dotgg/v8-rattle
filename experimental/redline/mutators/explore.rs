// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/explore.cc, experimental/redline/mutators/explore.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::copies::lib::__algorithm::stable_sort::stable_sort_779f;
use crate::experimental::redline::copies::lib::__functional::function::__Cr_function_fn_9df7b;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Variable_ptr_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
    op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    get_0_Slot_Statement_ptr, get_1_Slot_Statement_ptr, pair_Slot_Statement_ptr,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    __Cr_vector_Slot_60d2d, vector_ExploreArg, vector_ExploreProbe, vector_Expression_ptr, vector_JsonValue,
    vector_Node_ptr, vector_Statement_ptr, vector_Variable, vector_const_Variable_ptr, vector_pair_Slot_Statement_ptr,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_Expression_ptr, initializer_list_Statement_ptr,
};
use crate::experimental::redline::copies::lib::unordered_map::{
    op_eq___hash_map_iterator_c268_ref, unordered_map_string_Action,
};
use crate::experimental::redline::core_::ast_builder::{
    Array, ArrowExpr, Assign, Await, BigInt, Binary, Block, Bool, Break, Call, CallMethod, ExprStmt, ForIn, ForOf, Id,
    If, Index, Let, Logical, Member, New, Null, Num, Str, Try, Unary, Undefined, Update,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Context, Builder_Slot, Variable, js_type};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::fast::ast::{
    BinaryOp, Expression, Identifier, LogicalOp, Node, OperatorText, OperatorText_BinaryOp, OperatorText_LogicalOp,
    Statement, UnaryOp, UpdateOp, assign_op, binary_op, logical_op, unary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::IsIdentifierName;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator};
use crate::imports::strtod;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_string_ptr_ref;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_string_view};

// ---------------------------------------------------------------------------
// The runtime side. Everything the helper needs from the builtins is
// captured up front because the program under test may have replaced them.
// Actions are reported as "EXPLORE_ACTION: <json>" lines on the fuzzout
// channel (redline('REDLINE_PRINT', ...)). Failures: "EXPLORE_FAILURE:
// <id>". Argument descriptors: {"a": i} the i-th probe argument, {"n": "7"}
// a number, {"s": "x"} a string, {"bi": "7"} a bigint, {"b": true},
// {"u": 1} undefined, {"f": 1} a fresh identity-like callback.
pub static kExploreRuntime: rt::Const<[i8; 14510]> = rt::Const::new(rt::chars(b"const __redline_explore = (function() {\n  const ObjectGetOwnPropertyNames = Object.getOwnPropertyNames;\n  const ObjectGetPrototypeOf = Object.getPrototypeOf;\n  const ObjectPrototype = Object.prototype;\n  const FunctionPrototype = Function.prototype;\n  const ReflectApply = Reflect.apply;\n  const ReflectConstruct = Reflect.construct;\n  const ArrayPush = Array.prototype.push;\n  const JSONStringify = JSON.stringify;\n  const NumberIsInteger = Number.isInteger;\n  const NumberIsFinite = Number.isFinite;\n  const NumberIsNaN = Number.isNaN;\n  const MathFloor = Math.floor;\n  const SymbolIterator = Symbol.iterator;\n  const StringCharCodeAt = String.prototype.charCodeAt;\n  const emit = typeof redline === 'function' ? function(s) { redline('REDLINE_PRINT', s); }\n                                              : function(s) {};\n  function push(a, v) { ReflectApply(ArrayPush, a, [v]); }\n\n  let rngState = 1;\n  function reseed(s) { rngState = (s >>> 0) || 1; }\n  function random() {\n    let x = rngState;\n    x ^= x << 13; x >>>= 0;\n    x ^= x >>> 17;\n    x ^= x << 5; x >>>= 0;\n    rngState = x;\n    return x / 4294967296;\n  }\n  function randomInt(n) { return MathFloor(random() * n); }\n  function pick(a) { return a[randomInt(a.length)]; }\n  function chance(p) { return random() < p; }\n  function hashString(s) {\n    let h = 2166136261;\n    for (let i = 0; i < s.length; i++) {\n      h ^= ReflectApply(StringCharCodeAt, s, [i]);\n      h = (h * 16777619) >>> 0;\n    }\n    return h;\n  }\n\n  const results = {__proto__: null};\n  let exploring = false;\n  let args = [];\n  let canAwait = false;\n  let mutable = false;\n\n  const INTEGERS = [0, 1, -1, 2, 3, 7, 8, 16, 31, 32, 64, 100, 127, 128, 255, 256, 1000,\n                    1023, 1024, 4096, 65535, 65536, 1073741823, 2147483647, 2147483648,\n                    4294967295, 4294967296, 9007199254740991, -2147483648];\n  const NUMBERS = [0.5, -0.0, 1.5, 1e6, 1e-6, 3.14, 1e21, 1e300, NaN, Infinity, -Infinity];\n  const STRINGS = ['', 'a', 'abc', 'length', '0', '1', 'x', 'constructor', 'valueOf', 'toString',\n                   'undefined', '\\u0000', 'ab\\u{1F600}'];\n  const PROPERTY_NAMES = ['a', 'b', 'c', 'x', 'y', 'foo', 'bar', 'length', 'name', 'value',\n                          'valueOf', 'toString', 'then', 'next', 'done', '0', '1', '2', '100',\n                          '-1', '4294967295', 'size', 'key'];\n  const CALLBACK_METHODS = ['map', 'filter', 'forEach', 'reduce', 'reduceRight', 'sort', 'find',\n                            'findIndex', 'findLast', 'findLastIndex', 'some', 'every', 'flatMap',\n                            'then', 'catch', 'finally', 'replace', 'replaceAll', 'toSorted',\n                            'groupBy', 'from', 'register', 'addEventListener', 'take', 'drop'];\n  const ARITHMETIC = ['+', '-', '*', '/', '%', '**'];\n  const BITWISE = ['|', '&', '^', '<<', '>>', '>>>'];\n  const COMPARISONS = ['==', '===', '!=', '!==', '<', '<=', '>', '>='];\n  const UNARY = ['-', '+', '!', '~', 'typeof', 'void'];\n\n  function isObject(v) { return typeof v === 'object' && v !== null; }\n  function isFunction(v) { return typeof v === 'function'; }\n  function includes(a, v) { for (let i = 0; i < a.length; i++) if (a[i] === v) return true; return false; }\n\n  // --- inputs ---------------------------------------------------------------\n  function argInput(i) { return {a: i}; }\n  function randomArgument() {\n    if (args.length === 0) return {u: 1};\n    return argInput(randomInt(args.length));\n  }\n  function findArgument(predicate) {\n    for (let i = 0; i < args.length; i++) {\n      let ok = false;\n      try { ok = predicate(args[i]); } catch (e) {}\n      if (ok) return argInput(i);\n    }\n    return null;\n  }\n  function randomNumberInput() {\n    return findArgument(x => typeof x === 'number') ||\n           (chance(0.7) ? {n: '' + pick(INTEGERS)} : {n: '' + pick(NUMBERS)});\n  }\n  function randomIntegerInput(lo, hi) {\n    return findArgument(x => NumberIsInteger(x) && x >= lo && x < hi) ||\n           {n: '' + (lo + randomInt(hi - lo))};\n  }\n  function randomBigintInput() {\n    return findArgument(x => typeof x === 'bigint') || {bi: '' + pick(INTEGERS)};\n  }\n  function randomStringInput() {\n    return findArgument(x => typeof x === 'string') || {s: pick(STRINGS)};\n  }\n  function anyInput() {\n    const r = random();\n    if (r < 0.6 && args.length > 0) return randomArgument();\n    if (r < 0.75) return {n: '' + pick(INTEGERS)};\n    if (r < 0.85) return {s: pick(STRINGS)};\n    if (r < 0.9) return {b: chance(0.5)};\n    if (r < 0.95) return {f: 1};\n    return {u: 1};\n  }\n  function argumentsFor(name, count) {\n    const inputs = [];\n    const wantsCallback = includes(CALLBACK_METHODS, name);\n    for (let i = 0; i < count; i++) {\n      if (i === 0 && wantsCallback && chance(0.8)) push(inputs, {f: 1});\n      else push(inputs, anyInput());\n    }\n    return inputs;\n  }\n  function valueOf(input) {\n    if ('a' in input) return args[input.a];\n    if ('n' in input) return +input.n;\n    if ('s' in input) return input.s;\n    if ('bi' in input) return BigInt(input.n === undefined ? input.bi : input.n);\n    if ('b' in input) return input.b;\n    if ('f' in input) return function(a, b) { return a; };\n    return undefined;\n  }\n  function valuesOf(inputs) {\n    const out = [];\n    for (let i = 0; i < inputs.length; i++) push(out, valueOf(inputs[i]));\n    return out;\n  }\n\n  // --- introspection -------------------------------------------------------\n  function propertyNames(o, skipOwn) {\n    const names = [];\n    const seen = {__proto__: null};\n    let depth = 0;\n    let p = o;\n    // Large arrays/typed arrays: enumerating every index is slow and\n    // pointless; start at the prototype.\n    if (skipOwn) { try { p = ObjectGetPrototypeOf(o); } catch (e) { return names; } }\n    for (; p !== null && p !== undefined && depth < 6; depth++) {\n      if ((p === ObjectPrototype || p === FunctionPrototype) && !chance(0.15)) break;\n      let own;\n      try { own = ObjectGetOwnPropertyNames(p); } catch (e) { break; }\n      for (let i = 0; i < own.length; i++) {\n        const n = own[i];\n        if (n === '__proto__' || n === 'caller' || n === 'callee' || n === 'arguments') continue;\n        if (n === 'constructor' && !chance(0.1)) continue;\n        if (seen[n]) continue;\n        seen[n] = true;\n        push(names, n);\n      }\n      try { p = ObjectGetPrototypeOf(p); } catch (e) { break; }\n    }\n    return names;\n  }\n  function looksLikeConstructor(f) {\n    let name;\n    try { name = f.name; } catch (e) { return false; }\n    if (typeof name !== 'string' || name.length === 0) return chance(0.1);\n    const c = ReflectApply(StringCharCodeAt, name, [0]);\n    return (c >= 65 && c <= 90) ? chance(0.9) : chance(0.1);\n  }\n  function arity(f) {\n    let n;\n    try { n = f.length; } catch (e) { return 0; }\n    if (!NumberIsInteger(n) || n < 0 || n > 8) return 1;\n    return n;\n  }\n\n  // --- action selection ----------------------------------------------------\n  function exploreObject(o) {\n    const r = random();\n    let length = -1;\n    try { if (NumberIsInteger(o.length) && o.length >= 0) length = o.length; } catch (e) {}\n    if (length > 0 && r < 0.2) {\n      const index = randomIntegerInput(0, length + 1);\n      return chance(0.5) ? {op: 'getElem', index: index}\n                         : {op: 'setElem', index: index, args: [anyInput()]};\n    }\n    let iterable = false;\n    try { iterable = isFunction(o[SymbolIterator]); } catch (e) {}\n    if (iterable && r < 0.3) return chance(0.7) ? {op: 'iterate'} : {op: 'keys'};\n    let thenable = false;\n    try { thenable = isFunction(o.then); } catch (e) {}\n    if (thenable && canAwait && r < 0.5) return {op: 'await'};\n    const names = propertyNames(o, length > 200);\n    if (names.length === 0 || r > 0.9) {\n      return {op: 'setProp', name: pick(PROPERTY_NAMES), args: [anyInput()]};\n    }\n    const name = pick(names);\n    let value;\n    try { value = o[name]; } catch (e) { return {op: 'getProp', name: name}; }\n    if (isFunction(value)) {\n      const inputs = argumentsFor(name, arity(value));\n      const construct = looksLikeConstructor(value);\n      return {op: construct ? 'constructMethod' : 'callMethod', name: name, args: inputs};\n    }\n    const r2 = random();\n    if (r2 < 0.55) return {op: 'getProp', name: name};\n    if (r2 < 0.85) return {op: 'setProp', name: name, args: [anyInput()]};\n    return {op: 'setProp', name: pick(PROPERTY_NAMES), args: [anyInput()]};\n  }\n  function exploreFunction(f) {\n    if (chance(0.4)) return exploreObject(f);\n    const inputs = argumentsFor(f.name, arity(f));\n    return {op: looksLikeConstructor(f) ? 'construct' : 'call', args: inputs};\n  }\n  function exploreNumber(n) {\n    const r = random();\n    if (r < 0.15) return exploreObject(new Number(n));\n    if (r < 0.3) {\n      if (NumberIsNaN(n) || !NumberIsFinite(n)) return {op: 'unary', operator: pick(UNARY)};\n      return {op: 'compare', operator: pick(COMPARISONS), args: [randomNumberInput()]};\n    }\n    if (r < 0.45) return {op: 'unary', operator: pick(UNARY)};\n    if (r < 0.55 && mutable) return {op: 'update', operator: chance(0.5) ? '++' : '--'};\n    if (r < 0.75) return {op: 'binary', operator: pick(BITWISE), args: [randomIntegerInput(0, 64)]};\n    return {op: 'binary', operator: pick(ARITHMETIC), args: [randomNumberInput()]};\n  }\n  function exploreBigint(b) {\n    const r = random();\n    if (r < 0.15) return exploreObject(Object(b));\n    if (r < 0.35) return {op: 'compare', operator: pick(COMPARISONS), args: [randomBigintInput()]};\n    if (r < 0.5) return {op: 'unary', operator: chance(0.5) ? '-' : '~'};\n    const ops = ['+', '-', '*', '/', '%', '**', '|', '&', '^', '<<', '>>'];\n    return {op: 'binary', operator: pick(ops), args: [randomBigintInput()]};\n  }\n  function exploreString(s) {\n    const r = random();\n    if (r < 0.1) return {op: 'compare', operator: pick(['==', '===', '<', '>']), args: [randomStringInput()]};\n    if (r < 0.2) return {op: 'binary', operator: '+', args: [anyInput()]};\n    if (r < 0.3 && s.length > 0) return {op: 'getElem', index: randomIntegerInput(0, s.length)};\n    return exploreObject(new String(s));\n  }\n  function exploreBoolean(b) {\n    const r = random();\n    if (r < 0.3) return {op: 'unary', operator: '!'};\n    return {op: 'logical', operator: pick(['&&', '||']), args: [randomArgument()]};\n  }\n  function exploreNullish(v) {\n    return chance(0.7) ? {op: 'logical', operator: '??', args: [randomArgument()]}\n                       : {op: 'compare', operator: pick(['==', '===']), args: [anyInput()]};\n  }\n  function exploreSymbol(s) {\n    return chance(0.5) ? {op: 'getProp', name: 'description'}\n                       : {op: 'callMethod', name: 'toString', args: []};\n  }\n  function chooseAction(v) {\n    if (v === null || v === undefined) return exploreNullish(v);\n    switch (typeof v) {\n      case 'object': return exploreObject(v);\n      case 'function': return exploreFunction(v);\n      case 'number': return exploreNumber(v);\n      case 'bigint': return exploreBigint(v);\n      case 'string': return exploreString(v);\n      case 'boolean': return exploreBoolean(v);\n      case 'symbol': return exploreSymbol(v);\n      default: return exploreObject(Object(v));\n    }\n  }\n\n  // --- action execution (validation) ---------------------------------------\n  function perform(action, v) {\n    const a = action.args ? valuesOf(action.args) : [];\n    switch (action.op) {\n      case 'callMethod': return ReflectApply(v[action.name], v, a);\n      case 'constructMethod': return ReflectConstruct(v[action.name], a);\n      case 'getProp': return v[action.name];\n      case 'setProp': v[action.name] = a[0]; return;\n      case 'getElem': return v[valueOf(action.index)];\n      case 'setElem': v[valueOf(action.index)] = a[0]; return;\n      case 'call': return ReflectApply(v, undefined, a);\n      case 'construct': return ReflectConstruct(v, a);\n      case 'binary':\n        switch (action.operator) {\n          case '+': return v + a[0]; case '-': return v - a[0]; case '*': return v * a[0];\n          case '/': return v / a[0]; case '%': return v % a[0]; case '**': return v ** a[0];\n          case '|': return v | a[0]; case '&': return v & a[0]; case '^': return v ^ a[0];\n          case '<<': return v << a[0]; case '>>': return v >> a[0]; case '>>>': return v >>> a[0];\n        }\n        return;\n      case 'compare':\n        switch (action.operator) {\n          case '==': return v == a[0]; case '===': return v === a[0];\n          case '!=': return v != a[0]; case '!==': return v !== a[0];\n          case '<': return v < a[0]; case '<=': return v <= a[0];\n          case '>': return v > a[0]; case '>=': return v >= a[0];\n        }\n        return;\n      case 'unary':\n        switch (action.operator) {\n          case '-': return -v; case '+': return +v; case '!': return !v; case '~': return ~v;\n          case 'typeof': return typeof v; case 'void': return void v;\n        }\n        return;\n      case 'update': return action.operator === '++' ? v + 1 : v - 1;\n      case 'logical':\n        switch (action.operator) {\n          case '&&': return v && a[0]; case '||': return v || a[0]; case '??': return v ?? a[0];\n        }\n        return;\n      case 'iterate': { let n = 0; for (const x of v) { if (++n > 100) break; } return; }\n      case 'keys': { let n = 0; for (const k in v) { if (++n > 100) break; } return; }\n      case 'await': return;\n    }\n  }\n\n  function explore(id, v, probeArgs, flags, seed) {\n    if (exploring) return;\n    exploring = true;\n    try {\n      args = probeArgs;\n      canAwait = (flags & 1) !== 0;\n      mutable = (flags & 2) !== 0;\n      let action = results[id];\n      if (action === undefined) {\n        reseed(hashString(id) ^ seed);\n        for (let attempt = 0; attempt < 4 && action === undefined; attempt++) {\n          const candidate = chooseAction(v);\n          let ok = true;\n          try { perform(candidate, v); } catch (e) { ok = false; }\n          if (ok) action = candidate;\n        }\n        if (action === undefined) {\n          results[id] = null;\n          emit('EXPLORE_FAILURE: ' + id);\n        } else {\n          action.id = id;\n          results[id] = action;\n          emit('EXPLORE_ACTION: ' + JSONStringify(action));\n        }\n      } else if (action !== null) {\n        try { perform(action, v); } catch (e) {}\n      }\n    } catch (e) {\n      try { emit('EXPLORE_ERROR: ' + id + ' ' + e); } catch (e2) {}\n    }\n    exploring = false;\n  }\n  return explore;\n})();\ntry { %NeverOptimizeFunction(__redline_explore); } catch (e) {}\n"));

pub const kMaxProbes: i32 = 3;

pub unsafe fn IsBoring(v: *const Variable) -> bool {
    // Exploring `arguments`/`undefined`-like names makes little sense.
    op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"arguments".as_ptr(), __size_: 9 })
        || op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"undefined".as_ptr(), __size_: 9 })
        || op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"NaN".as_ptr(), __size_: 3 })
        || op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"Infinity".as_ptr(), __size_: 8 })
}

// Prefers variables whose static type is unknown or object-like: those are
// the ones where runtime inspection adds the most information.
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
        explore_arg_kind::kVariable => return Id(t, string::to_string_view(&raw const (*arg).text)) as *mut Expression,
        explore_arg_kind::kNumber => {
            return Num(t, strtod(string::c_str(&raw const (*arg).text), std::ptr::null_mut::<*mut i8>()))
                as *mut Expression;
        }
        explore_arg_kind::kString => return Str(t, string::to_string_view(&raw const (*arg).text)) as *mut Expression,
        explore_arg_kind::kBoolean => return Bool(t, (*arg).flag) as *mut Expression,
        explore_arg_kind::kBigInt => {
            return BigInt(t, string::to_string_view(&raw const (*arg).text)) as *mut Expression;
        }
        explore_arg_kind::kNull => return Null(t) as *mut Expression,
        explore_arg_kind::kUndefined => return Undefined(t) as *mut Expression,
        _ => {}
    }
    Undefined(t) as *mut Expression
}

// The statement `try { __redline_explore("id", v, [args], flags, seed); } catch
// (e) {}`.
pub unsafe fn MakeExploreProbe(
    t: *mut Tree,
    probe: *const ExploreProbe,
    mutable_variable: bool,
    seed: u32,
) -> *mut Statement {
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    vector_Expression_ptr::reserve(&raw mut args, vector_ExploreArg::size(&raw const (*probe).args));
    for arg in rt::each(
        vector_ExploreArg::begin(&raw const (*probe).args).__i_,
        vector_ExploreArg::end_const(&raw const (*probe).args).__i_,
    ) {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut LiteralFor(t, arg));
    }
    let flags: i32 = if (*probe).can_await { 1 } else { 0 } | if mutable_variable { 2 } else { 0 };
    {
        rt::temp!(t_2, vector_Expression_ptr);
        let mut t_3 = rt::room!([*mut Expression; 3]);
        rt::temp!(t_1, vector_Expression_ptr);
        RuntimeAssistedMutator::MakeProbe(t, *ExploreMutator_kProbeFunction.p(), probe, {
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_1.p(),
                initializer_list_Expression_ptr {
                    __begin_: {
                        *t_2.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action {
    pub id: string,
    pub op: string,
    pub name: string,
    pub op_text: string,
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
        string::ctor(&raw mut (*this).id);
        string::ctor(&raw mut (*this).op);
        string::ctor(&raw mut (*this).name);
        string::ctor(&raw mut (*this).op_text);
        JsonValue::ctor(&raw mut (*this).index);
        (*this).args = vector_JsonValue::new();
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).id, &raw mut (*p1).id);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).op, &raw mut (*p1).op);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).op_text, &raw mut (*p1).op_text);
        JsonValue::redline_op_assign_JsonValue_ref_7f82a(&raw mut (*this).index, &raw mut (*p1).index);
        vector_JsonValue::__Cr_op_assign_vector_JsonValue_ref_79121(&raw mut (*this).args, &raw mut (*p1).args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsonValue::dtor(&raw mut (*this).args);
        JsonValue::dtor(&raw mut (*this).index);
        string::dtor(&raw mut (*this).op_text);
        string::dtor(&raw mut (*this).name);
        string::dtor(&raw mut (*this).op);
        string::dtor(&raw mut (*this).id);
    }
}

pub unsafe fn ParseAction(json: *const JsonValue, action: *mut Action) -> bool {
    if !JsonValue::is_object(json) {
        return false;
    }
    {
        rt::temp!(t_1, string);
        JsonValue::GetString(
            t_1.p(),
            json,
            string_view { __data_: c"id".as_ptr(), __size_: 2 },
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        );
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*action).id, t_1.live())
    };
    {
        rt::temp!(t_2, string);
        JsonValue::GetString(
            t_2.p(),
            json,
            string_view { __data_: c"op".as_ptr(), __size_: 2 },
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        );
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*action).op, t_2.live())
    };
    {
        rt::temp!(t_3, string);
        JsonValue::GetString(
            t_3.p(),
            json,
            string_view { __data_: c"name".as_ptr(), __size_: 4 },
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        );
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*action).name, t_3.live())
    };
    {
        rt::temp!(t_4, string);
        JsonValue::GetString(
            t_4.p(),
            json,
            string_view { __data_: c"operator".as_ptr(), __size_: 8 },
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        );
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*action).op_text, t_4.live())
    };
    JsonValue::redline_op_assign_JsonValue_ref_4cc56(
        &raw mut (*action).index,
        JsonValue::Get(json, string_view { __data_: c"index".as_ptr(), __size_: 5 }),
    );
    let args: *const JsonValue = JsonValue::Get(json, string_view { __data_: c"args".as_ptr(), __size_: 4 });
    if JsonValue::is_array(args) {
        let range_1: *const vector_JsonValue = JsonValue::as_array(args);
        for a in rt::each(vector_JsonValue::begin(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
            vector_JsonValue::push_back(&raw mut (*action).args, a);
        }
    }
    !string::empty(&raw const (*action).id) && !string::empty(&raw const (*action).op)
}

// Maps an argument descriptor to an expression; nullptr if malformed.
pub unsafe fn ExpressionFor(b: *mut Builder, probe: *const ExploreProbe, input: *const JsonValue) -> *mut Expression {
    let t = Builder::tree(b);
    if !JsonValue::is_object(input) {
        return std::ptr::null_mut::<Expression>();
    }
    if JsonValue::Has(input, string_view { __data_: c"a".as_ptr(), __size_: 1 }) {
        let i = JsonValue::GetInt(input, string_view { __data_: c"a".as_ptr(), __size_: 1 }, -1);
        if i < 0 || i as usize >= vector_ExploreArg::size(&raw const (*probe).args) {
            return std::ptr::null_mut::<Expression>();
        }
        return LiteralFor(t, vector_ExploreArg::op_index(&raw const (*probe).args, i as usize));
    }
    if JsonValue::Has(input, string_view { __data_: c"n".as_ptr(), __size_: 1 }) {
        return {
            rt::temp!(t_1, string);
            JsonValue::GetString(
                t_1.p(),
                input,
                string_view { __data_: c"n".as_ptr(), __size_: 1 },
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
            );
            Num(t, strtod(string::c_str(t_1.live()), std::ptr::null_mut::<*mut i8>())) as *mut Expression
        };
    }
    if JsonValue::Has(input, string_view { __data_: c"s".as_ptr(), __size_: 1 }) {
        return {
            rt::temp!(t_2, string);
            JsonValue::GetString(
                t_2.p(),
                input,
                string_view { __data_: c"s".as_ptr(), __size_: 1 },
                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            );
            Str(t, string::to_string_view(t_2.live())) as *mut Expression
        };
    }
    if JsonValue::Has(input, string_view { __data_: c"bi".as_ptr(), __size_: 2 }) {
        return {
            rt::temp!(t_3, string);
            JsonValue::GetString(
                t_3.p(),
                input,
                string_view { __data_: c"bi".as_ptr(), __size_: 2 },
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
            );
            BigInt(t, string::to_string_view(t_3.live())) as *mut Expression
        };
    }
    if JsonValue::Has(input, string_view { __data_: c"b".as_ptr(), __size_: 1 }) {
        return Bool(t, JsonValue::GetBool(input, string_view { __data_: c"b".as_ptr(), __size_: 1 }, false))
            as *mut Expression;
    }
    if JsonValue::Has(input, string_view { __data_: c"f".as_ptr(), __size_: 1 }) {
        let p0 = Builder::FreshName(b, string_view { __data_: c"p".as_ptr(), __size_: 1 });
        let p1 = Builder::FreshName(b, string_view { __data_: c"p".as_ptr(), __size_: 1 });
        return {
            let mut t_5 = rt::room!([string_view; 2]);
            rt::temp!(t_4, vector_string_view);
            vector_string_view::ctor_initializer_list_string_view(
                t_4.p(),
                initializer_list_string_view {
                    __begin_: {
                        t_5 = [p0, p1];
                        &raw const t_5
                    } as *const string_view,
                    __size_: 2,
                },
            );
            ArrowExpr(t, t_4.live(), Id(t, p0) as *mut Expression, false) as *mut Expression
        };
    }
    Undefined(t) as *mut Expression
}

pub unsafe fn OpFromText_BinaryOp(text: *const string, out: *mut BinaryOp, first: BinaryOp, last: BinaryOp) -> bool {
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
    text: *const string,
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

pub unsafe fn OpFromText_UnaryOp(text: *const string, out: *mut UnaryOp, first: UnaryOp, last: UnaryOp) -> bool {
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

pub unsafe fn Access(t: *mut Tree, object: *mut Expression, name: *const string) -> *mut Expression {
    if IsIdentifierName(string::to_string_view(name)) {
        return Member(t, object, string::to_string_view(name)) as *mut Expression;
    }
    Index(t, object, Str(t, string::to_string_view(name)) as *mut Expression) as *mut Expression
}

// Builds the statements for `action` on `probe.variable`; empty if the
// action cannot be expressed (malformed or not applicable).
pub unsafe fn StatementsFor(
    ret: *mut vector_Statement_ptr,
    b: *mut Builder,
    probe: *const ExploreProbe,
    action: *const Action,
    describe: *mut string,
) {
    let mut t = Builder::tree(b);
    *ret = vector_Statement_ptr::new();
    let _out = rt::guard(ret);
    let var = StatementsFor_Lambda_551 { t: &raw mut t, probe };
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    for a in rt::each(
        vector_JsonValue::begin(&raw const (*action).args).__i_,
        vector_JsonValue::end_const(&raw const (*action).args).__i_,
    ) {
        let e = ExpressionFor(b, probe, a);
        if e.is_null() {
            _out.forget();
            return;
        }
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_0c8e0(&raw mut args, &raw const e);
    }
    let result = StatementsFor_Lambda_560 { out: ret, t: &raw mut t, b };
    let op: *const string = &raw const (*action).op;
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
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
        string::__Cr_op_assign_string_ref_7549b(describe, t_1.live())
    };
    if op_eq_i8_char_traits_i8_allocator_i8(op, c"callMethod".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(op, c"constructMethod".as_ptr())
    {
        if string::empty(&raw const (*action).name) {
            _out.forget();
            return;
        }
        {
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c" ".as_ptr(), &raw const (*action).name);
            string::op_add_assign_string_ref(describe, t_3.live())
        };
        let callee =
            Access(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, &raw const (*action).name);
        {
            rt::temp!(t_4, vector_Expression_ptr);
            rt::temp!(t_5, vector_Expression_ptr);
            StatementsFor_Lambda_560::call(
                &raw const result,
                if op_eq_i8_char_traits_i8_allocator_i8(op, c"callMethod".as_ptr()) {
                    Call(t, callee, {
                        *t_4.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args);
                        t_4.live()
                    }) as *mut Expression
                } else {
                    New(t, callee, {
                        *t_5.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args);
                        t_5.live()
                    }) as *mut Expression
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"getProp".as_ptr()) {
        if string::empty(&raw const (*action).name) {
            _out.forget();
            return;
        }
        {
            rt::temp!(t_6, string);
            op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c" ".as_ptr(), &raw const (*action).name);
            string::op_add_assign_string_ref(describe, t_6.live())
        };
        StatementsFor_Lambda_560::call(
            &raw const result,
            Access(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, &raw const (*action).name),
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"setProp".as_ptr()) {
        if string::empty(&raw const (*action).name) || vector_Expression_ptr::size(&raw const args) != 1 {
            _out.forget();
            return;
        }
        {
            rt::temp!(t_7, string);
            op_add_i8_char_traits_i8_allocator_i8(t_7.p(), c" ".as_ptr(), &raw const (*action).name);
            string::op_add_assign_string_ref(describe, t_7.live())
        };
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            ret,
            &mut (ExprStmt(
                t,
                Assign(
                    t,
                    Access(
                        t,
                        StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                        &raw const (*action).name,
                    ),
                    *vector_Expression_ptr::op_index(&raw mut args, 0),
                    assign_op::kAssign,
                ) as *mut Expression,
            ) as *mut Statement),
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"getElem".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(op, c"setElem".as_ptr())
    {
        let index = ExpressionFor(b, probe, &raw const (*action).index);
        if index.is_null() {
            _out.forget();
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(op, c"getElem".as_ptr()) {
            StatementsFor_Lambda_560::call(
                &raw const result,
                Index(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, index) as *mut Expression,
            );
        } else {
            if vector_Expression_ptr::size(&raw const args) != 1 {
                _out.forget();
                return;
            }
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                ret,
                &mut (ExprStmt(
                    t,
                    Assign(
                        t,
                        Index(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression, index)
                            as *mut Expression,
                        *vector_Expression_ptr::op_index(&raw mut args, 0),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ) as *mut Statement),
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"call".as_ptr()) {
        StatementsFor_Lambda_560::call(
            &raw const result,
            Call(
                t,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"construct".as_ptr()) {
        StatementsFor_Lambda_560::call(
            &raw const result,
            New(
                t,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"binary".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(op, c"compare".as_ptr())
    {
        let mut bop: BinaryOp = 0;
        if vector_Expression_ptr::size(&raw const args) != 1
            || !OpFromText_BinaryOp(&raw const (*action).op_text, &raw mut bop, binary_op::kEq, binary_op::kInstanceof)
        {
            _out.forget();
            return;
        }
        {
            rt::temp!(t_8, string);
            op_add_i8_char_traits_i8_allocator_i8(t_8.p(), c" ".as_ptr(), &raw const (*action).op_text);
            string::op_add_assign_string_ref(describe, t_8.live())
        };
        StatementsFor_Lambda_560::call(
            &raw const result,
            Binary(
                t,
                bop,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                *vector_Expression_ptr::op_index(&raw mut args, 0),
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"logical".as_ptr()) {
        let mut lop: LogicalOp = 0;
        if vector_Expression_ptr::size(&raw const args) != 1
            || !OpFromText_LogicalOp(&raw const (*action).op_text, &raw mut lop, logical_op::kOr, logical_op::kNullish)
        {
            _out.forget();
            return;
        }
        {
            rt::temp!(t_9, string);
            op_add_i8_char_traits_i8_allocator_i8(t_9.p(), c" ".as_ptr(), &raw const (*action).op_text);
            string::op_add_assign_string_ref(describe, t_9.live())
        };
        StatementsFor_Lambda_560::call(
            &raw const result,
            Logical(
                t,
                lop,
                StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                *vector_Expression_ptr::op_index(&raw mut args, 0),
            ) as *mut Expression,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"unary".as_ptr()) {
        let mut uop: UnaryOp = 0;
        if !OpFromText_UnaryOp(&raw const (*action).op_text, &raw mut uop, unary_op::kMinus, unary_op::kDelete) {
            _out.forget();
            return;
        }
        if uop == unary_op::kDelete {
            _out.forget();
            return;
        }
        {
            rt::temp!(t_10, string);
            op_add_i8_char_traits_i8_allocator_i8(t_10.p(), c" ".as_ptr(), &raw const (*action).op_text);
            string::op_add_assign_string_ref(describe, t_10.live())
        };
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
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            ret,
            &mut (ExprStmt(
                t,
                Update(t, uop, false, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression)
                    as *mut Expression,
            ) as *mut Statement),
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"iterate".as_ptr()) {
        let counter = Builder::FreshName(b, string_view { __data_: c"r".as_ptr(), __size_: 1 });
        let element = Builder::FreshName(b, string_view { __data_: c"e".as_ptr(), __size_: 1 });
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            ret,
            &mut (Let(t, counter, Num(t, 0.0) as *mut Expression) as *mut Statement),
        );
        let guard = If(
            t,
            Binary(
                t,
                binary_op::kGreaterThan,
                Update(t, update_op::kIncrement, true, Id(t, counter) as *mut Expression) as *mut Expression,
                Num(t, 1e02) as *mut Expression,
            ) as *mut Expression,
            Break(t, string_view::__Cr_new_41bb1()) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement;
        {
            let mut t_12 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_11, vector_Statement_ptr);
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                ret,
                &mut (ForOf(
                    t,
                    variable_kind::kConst,
                    element,
                    StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                    Block(t, {
                        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                            t_11.p(),
                            initializer_list_Statement_ptr {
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
                ) as *mut Statement),
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"keys".as_ptr()) {
        let keys = Builder::FreshName(b, string_view { __data_: c"r".as_ptr(), __size_: 1 });
        let key = Builder::FreshName(b, string_view { __data_: c"k".as_ptr(), __size_: 1 });
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            ret,
            &mut (Let(t, keys, Array(t, &mut rt::scoped(vector_Expression_ptr::new()).0) as *mut Expression)
                as *mut Statement),
        );
        let body: *mut Statement = {
            let mut t_14 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_13, vector_Expression_ptr);
            ExprStmt(
                t,
                CallMethod(t, Id(t, keys) as *mut Expression, string_view { __data_: c"push".as_ptr(), __size_: 4 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_13.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_14 = [Id(t, key) as *mut Expression];
                                &raw const t_14
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_13.live()
                }) as *mut Expression,
            ) as *mut Statement
        };
        {
            let mut t_16 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_15, vector_Statement_ptr);
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                ret,
                &mut (ForIn(
                    t,
                    variable_kind::kConst,
                    key,
                    StatementsFor_Lambda_551::call(&raw const var) as *mut Expression,
                    Block(t, {
                        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                            t_15.p(),
                            initializer_list_Statement_ptr {
                                __begin_: {
                                    t_16 = [body];
                                    &raw const t_16
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_15.live()
                    }) as *mut Statement,
                ) as *mut Statement),
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(op, c"await".as_ptr()) {
        if !(*probe).can_await {
            _out.forget();
            return;
        }
        StatementsFor_Lambda_560::call(
            &raw const result,
            Await(t, StatementsFor_Lambda_551::call(&raw const var) as *mut Expression) as *mut Expression,
        );
    } else {
        _out.forget();
        return;
    }
    _out.forget();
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
        Id(*(*this).t, string::to_string_view(&raw const (*(*this).probe).variable))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementsFor_Lambda_560 {
    pub out: *mut vector_Statement_ptr,
    pub t: *mut *mut Tree,
    pub b: *mut Builder,
}

impl StatementsFor_Lambda_560 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut Expression) {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            (*this).out,
            &mut (Let(
                *(*this).t,
                Builder::FreshName((*this).b, string_view { __data_: c"r".as_ptr(), __size_: 1 }),
                value,
            ) as *mut Statement),
        );
    }
}

impl RuntimeAssistedMutator {
    // static
    pub unsafe fn MakeProbe(
        t: *mut Tree,
        function: string_view,
        probe: *const ExploreProbe,
        extra: *const vector_Expression_ptr,
    ) -> *mut Statement {
        let mut args = rt::room!(vector_Expression_ptr);
        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
            &raw mut args,
            initializer_list_Expression_ptr {
                __begin_: &[
                    Str(t, string::to_string_view(&raw const (*probe).id)) as *mut Expression,
                    Id(t, string::to_string_view(&raw const (*probe).variable)) as *mut Expression,
                ] as *const [*mut Expression; 2] as *const *mut Expression,
                __size_: 2,
            },
        );
        let _args = rt::guard(&raw mut args);
        for e in
            rt::values(vector_Expression_ptr::begin_const(extra).__i_, vector_Expression_ptr::end_const(extra).__i_)
        {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_0c8e0(&raw mut args, &raw const e);
        }
        let call = Call(
            t,
            Id(t, function) as *mut Expression,
            &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
        );
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            rt::temp!(t_3, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_1.p(),
                initializer_list_Statement_ptr {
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
                string_view { __data_: c"e".as_ptr(), __size_: 1 },
                {
                    *t_3.p() = vector_Statement_ptr::new();
                    t_3.live()
                },
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement
        }
    }

    // static
    pub unsafe fn FindProbe(b: *mut Builder, mut function: string_view, id: *const string) -> *mut Statement {
        let mut calls = rt::room!(vector_Node_ptr);
        {
            rt::large_temp!(t_1, __Cr_function_fn_9df7b);
            __Cr_function_fn_9df7b::__Cr_ctor_Lambda_void_Lambda_647_09347(
                t_1.p(),
                RuntimeAssistedMutator_FindProbe_Lambda { function: &raw mut function, id },
            );
            Builder::Collect(&raw mut calls, b, t_1.live());
        }
        let _calls = rt::guard(&raw mut calls);
        if vector_Node_ptr::empty(&raw const calls) {
            return std::ptr::null_mut::<Statement>();
        }
        let statement = Builder::EnclosingStatement(b, *vector_Node_ptr::op_index(&raw mut calls, 0));
        if statement.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        let block = Builder::ParentOf(b, statement as *mut Node);
        let try_statement: *mut Node =
            if !block.is_null() { Builder::ParentOf(b, block) } else { std::ptr::null_mut::<Node>() };
        if !try_statement.is_null() && (*try_statement).Is_TryStatement() {
            return Node::Cast_TryStatement(try_statement) as *mut Statement;
        }
        statement
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAssistedMutator_FindProbe_Lambda {
    pub function: *mut string_view,
    pub id: *const string,
}

impl RuntimeAssistedMutator_FindProbe_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let call = Node::As_CallExpression(n);
        if call.is_null() || vector_Expression_ptr::empty(&raw const (*call).arguments) {
            return false;
        }
        let callee = Node::As_Identifier((*call).callee as *mut Node);
        if callee.is_null() || !op_eq_i8_char_traits_i8_1((*callee).name, *(*this).function) {
            return false;
        }
        let literal =
            Node::As_StringLiteral(*vector_Expression_ptr::op_index(&raw mut (*call).arguments, 0) as *mut Node);
        !literal.is_null() && op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*literal).value, (*this).id)
    }
}

impl ExploreMutator {
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Explore".as_ptr(), rt::zeroed!(allocator_i8));
            RuntimeAssistedMutator::ctor(
                this as *mut RuntimeAssistedMutator,
                t_1.live(),
                string_view {
                    __data_: c"inspects variables at runtime and performs an action fitting their actual value"
                        .as_ptr(),
                    __size_: 79,
                },
                3.0,
                false,
                1,
            );
        }
        *(this as *mut *const rt::Table) = &raw const ExploreMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn runtime(this: *const Self) -> string_view {
        string_view::__Cr_new_i8_ptr_1bb49(kExploreRuntime.p() as *const i8)
    }

    pub unsafe fn Apply(
        this: *mut Self,
        builder: *mut Builder,
        probes: *const vector_ExploreProbe,
        fuzzout: *const string,
        p4: *mut MutationContext,
        detail: *mut string,
    ) -> i32 {
        ApplyExploreActions(builder, probes, fuzzout, detail)
    }

    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r: *mut Random = Builder::rng(b);
        vector_ExploreProbe::clear(&raw mut (*ctx).probes);
        let mut slots = rt::room!(__Cr_vector_Slot_60d2d);
        Builder::InsertionSlots(&raw mut slots, b);
        let _slots = rt::guard(&raw mut slots);
        if __Cr_vector_Slot_60d2d::empty(&raw const slots) {
            return false;
        }
        let wanted: i32 = 1i32.wrapping_add(Random::SmallCount(r, kMaxProbes - 1, 0.5));
        let seed = Random::Next(r) as u32;
        let mut insertions = vector_pair_Slot_Statement_ptr::new();
        let _insertions = rt::guard(&raw mut insertions);
        let mut explored = vector_string::__Cr_new_5aa64();
        let _explored = rt::guard(&raw mut explored);
        let mut attempt: i32 = 0;
        while attempt < 4i32.wrapping_mul(wanted)
            && (vector_ExploreProbe::size(&raw const (*ctx).probes) as i32) < wanted
        {
            'next: {
                let slot: *const Builder_Slot = __Cr_vector_Slot_60d2d::op_index(
                    &raw mut slots,
                    Random::Index(r, __Cr_vector_Slot_60d2d::size(&raw const slots)),
                );
                let mut syntax = rt::room!(Builder_Context);
                Builder::ContextAtSlot(&raw mut syntax, b, slot);
                let _syntax = rt::guard(&raw mut syntax);
                if syntax.in_class_field {
                    break 'next;
                }
                let mut visible = rt::room!(vector_Variable);
                Builder::VisibleAtSlot(&raw mut visible, b, slot);
                let _visible = rt::guard(&raw mut visible);
                let mut candidates = vector_const_Variable_ptr::new();
                let _candidates = rt::guard(&raw mut candidates);
                let mut weights = vector_f64::new();
                let _weights = rt::guard(&raw mut weights);
                for v in
                    rt::each(vector_Variable::begin(&raw mut visible).__i_, vector_Variable::end(&raw mut visible).__i_)
                {
                    if IsBoring(v) {
                        continue;
                    }
                    if {
                        rt::temp!(t_1, string);
                        !op_eq___wrap_iter_string_ptr_ref(
                            find___wrap_iter_string_ptr_string(
                                vector_string::__Cr_begin_03773(&raw mut explored),
                                vector_string::__Cr_end_a9b74(&raw mut explored),
                                {
                                    string::ctor_string_view_0(t_1.p(), (*v).name, rt::zeroed!(allocator_i8));
                                    t_1.live()
                                },
                            ),
                            vector_string::__Cr_end_a9b74(&raw mut explored),
                        )
                    } {
                        continue;
                    }
                    vector_const_Variable_ptr::push_back(&raw mut candidates, &mut (v as *const Variable));
                    vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut weights, &mut ExploreWeight(v));
                }
                if vector_const_Variable_ptr::empty(&raw const candidates) {
                    break 'next;
                }
                let target: *const Variable =
                    *vector_const_Variable_ptr::op_index(&raw mut candidates, Random::Weighted(r, &raw const weights));
                let mut probe = rt::room!(ExploreProbe);
                ExploreProbe::ctor(&raw mut probe);
                let _probe = rt::guard(&raw mut probe);
                {
                    rt::temp!(t_2, string);
                    StringPrintf(t_2.p(), c"e%u".as_ptr(), rt::va!((Random::Next(r) % 100000) as u32));
                    string::__Cr_op_assign_string_ref_7549b(&raw mut probe.id, t_2.live())
                };
                {
                    rt::temp!(t_3, string);
                    string::ctor_string_view_0(t_3.p(), (*target).name, rt::zeroed!(allocator_i8));
                    string::__Cr_op_assign_string_ref_7549b(&raw mut probe.variable, t_3.live())
                };
                probe.can_await = syntax.in_async && !syntax.in_static_block;
                // Up to 4 other visible variables plus a literal or two as arguments.
                let mut others = vector_const_Variable_ptr::new();
                let _others = rt::guard(&raw mut others);
                for v in
                    rt::each(vector_Variable::begin(&raw mut visible).__i_, vector_Variable::end(&raw mut visible).__i_)
                {
                    if !op_eq_i8_char_traits_i8_1((*v).name, (*target).name) && !IsBoring(v) {
                        vector_const_Variable_ptr::push_back(&raw mut others, &mut (v as *const Variable));
                    }
                }
                let mut i: i32 = 0;
                while i < 4 && !vector_const_Variable_ptr::empty(&raw const others) {
                    {
                        let index = Random::Index(r, vector_const_Variable_ptr::size(&raw const others));
                        let mut arg = rt::room!(ExploreArg);
                        ExploreArg::ctor(&raw mut arg);
                        let _arg = rt::guard(&raw mut arg);
                        arg.kind = explore_arg_kind::kVariable;
                        {
                            rt::temp!(t_4, string);
                            string::ctor_string_view_0(
                                t_4.p(),
                                (**vector_const_Variable_ptr::op_index(&raw mut others, index)).name,
                                rt::zeroed!(allocator_i8),
                            );
                            string::__Cr_op_assign_string_ref_7549b(&raw mut arg.text, t_4.live())
                        };
                        vector_ExploreArg::push_back(&raw mut probe.args, &raw const arg);
                        vector_const_Variable_ptr::erase(
                            &raw mut others,
                            __wrap_iter_const_Variable_ptr_ptr::new_Variable_ptr_ptr_0(
                                vector_const_Variable_ptr::begin(&raw mut others).op_add(index as isize),
                            ),
                        );
                    }
                    i = i.wrapping_add(1);
                }
                {
                    let mut arg = rt::room!(ExploreArg);
                    ExploreArg::ctor(&raw mut arg);
                    let _arg_2 = rt::guard(&raw mut arg);
                    arg.kind = explore_arg_kind::kNumber;
                    let numbers: *const vector_f64 = Environment::numbers((*ctx).env);
                    let n = *vector_f64::op_index_const(numbers, Random::Index(r, vector_f64::size(numbers)));
                    {
                        rt::temp!(t_5, string);
                        StringPrintf(t_5.p(), c"%.17g".as_ptr(), rt::va!(n));
                        string::__Cr_op_assign_string_ref_7549b(&raw mut arg.text, t_5.live())
                    };
                    if string::find_i8_ptr_usize_const(&raw const arg.text, c"nan".as_ptr(), 0) != usize::MAX
                        || string::find_i8_ptr_usize_const(&raw const arg.text, c"inf".as_ptr(), 0) != usize::MAX
                    {
                        string::op_assign_i8_ptr(&raw mut arg.text, c"0".as_ptr());
                    }
                    vector_ExploreArg::push_back(&raw mut probe.args, &raw const arg);
                }
                if Random::Coin(r) {
                    let mut arg = rt::room!(ExploreArg);
                    ExploreArg::ctor(&raw mut arg);
                    let _arg_3 = rt::guard(&raw mut arg);
                    arg.kind = explore_arg_kind::kString;
                    let strings: *const vector_string_view = Environment::strings((*ctx).env);
                    {
                        let t_9: allocator_i8 = rt::zeroed!(allocator_i8);
                        rt::temp!(t_6, string);
                        let p_7 = vector_string_view::op_index_const(
                            strings,
                            Random::Index(r, vector_string_view::size(strings)),
                        );
                        string::ctor_string_view_0(t_6.p(), *p_7, t_9);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut arg.text, t_6.live())
                    };
                    vector_ExploreArg::push_back(&raw mut probe.args, &raw const arg);
                }
                let mut statement = MakeExploreProbe(Builder::tree(b), &raw const probe, !(*target).is_constant, seed);
                vector_pair_Slot_Statement_ptr::emplace_back_Slot_ref_Statement_ptr_ref(
                    &raw mut insertions,
                    slot,
                    &raw mut statement,
                );
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut explored, &raw const probe.variable);
                vector_ExploreProbe::push_back(&raw mut (*ctx).probes, &raw mut probe);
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
        while !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(begin_3, end_3) {
            let parts: *mut pair_Slot_Statement_ptr = begin_3.op_deref();
            let slot: *mut Builder_Slot = get_0_Slot_Statement_ptr(parts);
            let mut statement: *mut *mut Statement = get_1_Slot_Statement_ptr(parts);
            Builder::Insert(b, slot, *statement);
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut begin_3);
        }
        string::op_assign_i8_ptr(&raw mut (*ctx).detail, c"probing".as_ptr());
        for p in rt::each(
            vector_ExploreProbe::begin(&raw mut (*ctx).probes).__i_,
            vector_ExploreProbe::end(&raw mut (*ctx).probes).__i_,
        ) {
            {
                rt::temp!(t_10, string);
                op_add_i8_char_traits_i8_allocator_i8(t_10.p(), c" ".as_ptr(), &raw const (*p).variable);
                string::op_add_assign_string_ref(&raw mut (*ctx).detail, t_10.live())
            };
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
        x: *const pair_Slot_Statement_ptr,
        y: *const pair_Slot_Statement_ptr,
    ) -> bool {
        (*x).first.index > (*y).first.index
    }
}

pub unsafe fn ApplyExploreActions(
    b: *mut Builder,
    probes: *const vector_ExploreProbe,
    fuzzout: *const string,
    detail: *mut string,
) -> i32 {
    let mut actions = unordered_map_string_Action::new();
    let _actions = rt::guard(&raw mut actions);
    let mut start: usize = 0;
    while start < string::size(fuzzout) {
        let mut nl = string::find(fuzzout, b'\n' as i8, start);
        if nl == usize::MAX {
            nl = string::size(fuzzout);
        }
        let line = string_view::new_i8_ptr_usize(string::data_const(fuzzout).add(start), nl.wrapping_sub(start));
        start = nl.wrapping_add(1);
        if !line.__Cr_starts_with_string_view_const_5617b(*ApplyExploreActions_kAction.p()) {
            continue;
        }
        let mut json = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut json);
        let _json = rt::guard(&raw mut json);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        if !JsonValue::Parse(line.__Cr_substr_usize_usize_const_620df(16, usize::MAX), &raw mut json, &raw mut error) {
            Log(
                log_level::kVerbose,
                c"explore".as_ptr(),
                c"unparsable action: %s".as_ptr(),
                rt::va!(string::c_str(&raw const error)),
            );
            continue;
        }
        rt::large!(action, Action);
        Action::ctor(action);
        let _action = rt::guard(action);
        if ParseAction(&raw const json, action) {
            Action::op_assign(unordered_map_string_Action::op_index(&raw mut actions, &raw const (*action).id), action);
        }
    }
    let mut applied: i32 = 0;
    let mut description = rt::room!(string);
    string::ctor(&raw mut description);
    let _description = rt::guard(&raw mut description);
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
        let mut replacement = vector_Statement_ptr::new();
        let _replacement = rt::guard(&raw mut replacement);
        let it = unordered_map_string_Action::find(&raw mut actions, &raw const (*probe).id);
        if !op_eq___hash_map_iterator_c268_ref(it, unordered_map_string_Action::end(&raw mut actions)) {
            let mut describe = rt::room!(string);
            string::ctor(&raw mut describe);
            let _describe = rt::guard(&raw mut describe);
            {
                rt::temp!(t_2, vector_Statement_ptr);
                StatementsFor(t_2.p(), b, probe, &raw const (*it.op_arrow()).second, &raw mut describe);
                vector_Statement_ptr::op_assign(&raw mut replacement, t_2.live())
            };
            if !vector_Statement_ptr::empty(&raw const replacement) {
                applied = applied.wrapping_add(1);
                if !string::empty(&raw const description) {
                    string::op_add_assign_i8_ptr(&raw mut description, c"; ".as_ptr());
                }
                string::op_add_assign_string_ref(&raw mut description, &raw const describe);
            }
        }
        Builder::Remove(b, &raw const slot);
        if !vector_Statement_ptr::empty(&raw const replacement) {
            Builder::InsertAll(b, &raw const slot, &raw const replacement);
        }
    }
    if !detail.is_null() {
        {
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"explored ".as_ptr(), &raw const description);
            string::__Cr_op_assign_string_ref_7549b(detail, t_3.live())
        };
    }
    applied
}

pub static ApplyExploreActions_kAction: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"EXPLORE_ACTION: ".as_ptr(), __size_: 16 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExploreArg {
    pub kind: ExploreArg_Kind,
    pub text: string,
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
        string::ctor(&raw mut (*this).text);
        (*this).flag = false;
    }

    #[inline]
    pub unsafe fn redline_ctor_ExploreArg_ref_0c687(this: *mut Self, p1: *const Self) {
        (*this).kind = (*p1).kind;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).text, &raw const (*p1).text);
        (*this).flag = (*p1).flag;
    }

    #[inline]
    pub unsafe fn redline_ctor_ExploreArg_ref_cf0e3(this: *mut Self, p1: *mut Self) {
        (*this).kind = (*p1).kind;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).text, &raw mut (*p1).text);
        (*this).flag = (*p1).flag;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).text); }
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
    pub id: string,
    pub variable: string,
    pub args: vector_ExploreArg,
    pub can_await: bool,
}

impl rt::Destroy for ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExploreProbe) { ExploreProbe::dtor(this) }
}

impl ExploreProbe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).id);
        string::ctor(&raw mut (*this).variable);
        (*this).args = vector_ExploreArg::new();
        (*this).can_await = false;
    }

    #[inline]
    pub unsafe fn ctor_ExploreProbe_ref(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).id, &raw mut (*p1).id);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).variable, &raw mut (*p1).variable);
        (*this).args = vector_ExploreArg::new_vector_ExploreArg_ref(&raw mut (*p1).args);
        (*this).can_await = (*p1).can_await;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ExploreArg::dtor(&raw mut (*this).args);
        string::dtor(&raw mut (*this).variable);
        string::dtor(&raw mut (*this).id);
    }
}

// A mutator in two halves: Mutate() only instruments the tree (and fills
// MutationContext::probes); the worker runs the instrumented program with
// runtime() prepended and hands the target's fuzzout to Apply(), which
// turns the probes into ordinary code.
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
    pub description: unsafe fn(*const RuntimeAssistedMutator) -> string_view,
    pub Mutate: unsafe fn(*mut RuntimeAssistedMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const RuntimeAssistedMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut RuntimeAssistedMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const RuntimeAssistedMutator) -> string_view,
    pub Apply: unsafe fn(
        *mut RuntimeAssistedMutator,
        *mut Builder,
        *const vector_ExploreProbe,
        *const string,
        *mut MutationContext,
        *mut string,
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
    pub unsafe fn ctor(this: *mut Self, p1: *mut string, p2: string_view, p3: f64, p4: bool, p5: i32) {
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
    pub description: unsafe fn(*const ExploreMutator) -> string_view,
    pub Mutate: unsafe fn(*mut ExploreMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ExploreMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut ExploreMutator, i32, i32) -> bool,
    pub runtime: unsafe fn(*const ExploreMutator) -> string_view,
    pub Apply: unsafe fn(
        *mut ExploreMutator,
        *mut Builder,
        *const vector_ExploreProbe,
        *const string,
        *mut MutationContext,
        *mut string,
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

// Name of the runtime helper function the probes call.
pub static ExploreMutator_kProbeFunction: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"__redline_explore".as_ptr(), __size_: 17 });
