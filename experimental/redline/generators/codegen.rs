// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen.cc, experimental/redline/generators/codegen.h

use crate::experimental::redline::commands::selftest_selection::Call_2;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, bigint, binary, bool_, call, call_method, cond, declare, expr_stmt, function, id,
    index, let_, logical, make, member, null, num, object, prop, prop_expression, regexp, return_, spread, str_, this_,
    try_, unary, undefined, update, with_default,
};
use crate::experimental::redline::core_::builder::{
    BindingInfo, Builder, BuilderContext, BuilderSlot, JsType, KnownKey, Variable,
};
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, BuiltinGlobal, Environment};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, AssignOp, BinaryOp, CallExpression, Expression, FunctionExpression, Identifier, LogicalOp,
    NewExpression, Node, NumericLiteral, ObjectExpression, Statement, StringLiteral, UnaryExpression, UnaryOp,
    UpdateOp, VariableKind, walk,
};
use crate::experimental::redline::fast::scope::{Binding, BindingKind, Scope, ScopeAnalysis, ScopeKind};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::members;
use crate::experimental::redline::generators::generator::{GenContext, GeneratorSet};
use crate::experimental::redline::generators::members::{
    LiteralMemberSettings, literal_method, literal_prototype, random_known_key, random_member_property_name,
    record_declared_keys,
};
use crate::experimental::redline::generators::shapes_generators::any_iterable;
use crate::experimental::redline::generators::values_generators::maybe_special_value;
use crate::imports::strtod;
use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_move_str, add_str_move, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::{PairStringViewBasicStringViewConstBinding, PairStringViewBasicStringViewStringView};
use crate::lib::vector::{
    VectorBooleanMethodCallCandidate, VectorBuiltinFunction, VectorBuiltinGlobalAllocator,
    VectorBuiltinGlobalPtrAllocator, VectorExpressionPtrAllocator, VectorJsType, VectorNodePtrAllocator,
    VectorStatementPtrAllocator, VectorStringViewAllocator, VectorVariableAllocator, VectorVariablePtrAllocator,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyBase, FlatHashMapPolicyBinding};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeBinding;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne_const_iterator_2, raw_hash_set, raw_hash_set_const_iterator,
};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};

/// Expression and small-statement synthesis shared by all generators and by
/// the expression-level mutators. Everything is typed only by the coarse
/// JsType guesses; the V8 parser remains the validity oracle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGen {
    pub ctx: *mut GenContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExprDepthGuard {
    pub depth: *mut i32,
}

impl ExprDepthGuard {
    #[inline]
    pub unsafe fn new(c: *mut GenContext) -> Self {
        let this = Self { depth: &raw mut (*c).expr_depth };
        *this.depth = (*this.depth).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).depth = (*(*this).depth).wrapping_sub(1); }
}

impl rt::Destroy for ExprDepthGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExprDepthGuard) { ExprDepthGuard::destroy(this) }
}

impl CodeGen {
    #[inline]
    pub unsafe fn new(ctx: *mut GenContext) -> Self { Self { ctx } }

    #[inline]
    pub unsafe fn ctx(this: *mut Self) -> *mut GenContext { (*this).ctx }

    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { GenContext::tree((*this).ctx) }

    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut Random { GenContext::rng((*this).ctx) }

    #[inline]
    pub unsafe fn env(this: *mut Self) -> *const Environment { (*(*this).ctx).env }

    /// Wraps an expression in a statement.
    #[inline]
    pub unsafe fn stmt(this: *mut Self, e: *mut Expression) -> *mut Statement {
        expr_stmt(Self::tree(this), e) as *mut Statement
    }
}

pub unsafe fn is_identifier_start(c: i8) -> bool {
    (c >= b'a' as i8 && c <= b'z' as i8) || (c >= b'A' as i8 && c <= b'Z' as i8) || c as u8 == b'_' || c as u8 == b'$'
}

pub unsafe fn is_identifier_part(c: i8) -> bool { is_identifier_start(c) || (c >= b'0' as i8 && c <= b'9' as i8) }

/// Types for which a literal can be synthesized directly.
pub unsafe fn random_literal_type(rng: *mut Random) -> JsType {
    *(RANDOM_LITERAL_TYPE_TYPES.p() as *const JsType)
        .add(Random::index(rng, size_of::<[JsType; 11]>() / size_of::<JsType>()))
}

pub static RANDOM_LITERAL_TYPE_TYPES: rt::Const<[JsType; 11]> = rt::Const::new([
    JsType::Number,
    JsType::Number,
    JsType::Number,
    JsType::String,
    JsType::String,
    JsType::Boolean,
    JsType::BigInt,
    JsType::RegExp,
    JsType::Nullish,
    JsType::Array,
    JsType::Object,
]);

/// True for names usable as `obj.name` without quoting.
pub unsafe fn is_identifier_name(name: basic_string_view<i8, CharTraitsI8>) -> bool {
    if name.empty() || !is_identifier_start(*name.index(0)) {
        return false;
    }
    for c in rt::values(name.begin().__i, name.end().__i) {
        if !is_identifier_part(c) {
            return false;
        }
    }
    true
}

impl GenContext {
    // --- GenContext
    // ----------------------------------------------------------------

    /// A context for code nested inside a function-like node generated at
    /// this position.
    pub unsafe fn nested(
        ret: *mut Self,
        this: *const Self,
        is_function: bool,
        is_arrow: bool,
        is_async: bool,
        is_generator: bool,
    ) {
        Self::construct(ret, (*this).builder, (*this).generators, (*this).env);
        let _nested = rt::guard(ret);
        (*ret).slot = (*this).slot;
        BuilderContext::assign(&raw mut (*ret).syntax, &raw const (*this).syntax);
        VectorVariableAllocator::assign_x_vector_4::<33>(&raw mut (*ret).visible, &raw const (*this).visible);
        (*ret).depth = (*this).depth.wrapping_add(1);
        (*ret).max_depth = (*this).max_depth;
        (*ret).expr_depth = (*this).expr_depth;
        (*ret).out = std::ptr::null_mut::<VectorStatementPtrAllocator>();
        if is_function {
            (*ret).syntax.in_function = true;
            (*ret).syntax.in_async = is_async;
            (*ret).syntax.in_generator = is_generator;
            (*ret).syntax.in_loop = false;
            (*ret).syntax.in_switch = false;
            VectorStringViewAllocator::clear(&raw mut (*ret).syntax.labels);
            VectorStringViewAllocator::clear(&raw mut (*ret).syntax.loop_labels);
            if !is_arrow {
                (*ret).syntax.in_method = false;
                (*ret).syntax.in_constructor = false;
                (*ret).syntax.has_super_class = false;
                (*ret).syntax.in_static_block = false;
                (*ret).syntax.in_class_field = false;
                (*ret).syntax.static_member = false;
                (*ret).syntax.class_this = false;
                (*ret).syntax.has_this = true;
                (*ret).syntax.has_arguments = true;
            }
        }
        core::mem::forget(_nested);
    }

    /// A context for a loop/switch/block body at this position.
    pub unsafe fn inner(ret: *mut Self, this: *const Self, in_loop: bool, in_switch: bool) {
        Self::construct(ret, (*this).builder, (*this).generators, (*this).env);
        let _inner = rt::guard(ret);
        (*ret).slot = (*this).slot;
        BuilderContext::assign(&raw mut (*ret).syntax, &raw const (*this).syntax);
        VectorVariableAllocator::assign_x_vector_4::<33>(&raw mut (*ret).visible, &raw const (*this).visible);
        (*ret).depth = (*this).depth.wrapping_add(1);
        (*ret).max_depth = (*this).max_depth;
        (*ret).expr_depth = (*this).expr_depth;
        (*ret).out = std::ptr::null_mut::<VectorStatementPtrAllocator>();
        (*ret).cannot_throw = (*this).cannot_throw; // the inner block runs here too
        if in_loop {
            (*ret).syntax.in_loop = true;
        }
        if in_switch {
            (*ret).syntax.in_switch = true;
        }
        core::mem::forget(_inner);
    }
}

// --- leaves
// --------------------------------------------------------------------

pub static LITERAL_SMALL_INT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_small_int_max() {
    Tunable::construct(
        LITERAL_SMALL_INT_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.small_int_max".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of a small random integer literal (0..max)".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEDIUM_INT_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_medium_int_min() {
    Tunable::construct(
        LITERAL_MEDIUM_INT_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.medium_int_min".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        -5.0,
        -1024.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest value of a medium random integer literal".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEDIUM_INT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_medium_int_max() {
    Tunable::construct(
        LITERAL_MEDIUM_INT_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.medium_int_max".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        1e02,
        -1024.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of a medium random integer literal".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_LARGE_INT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_large_int_max() {
    Tunable::construct(
        LITERAL_LARGE_INT_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.large_int_max".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        (1i32 << 16) as f64,
        0.0,
        (1i32 << 30) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of a large random integer literal (0..max)".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// small or interesting integer
    pub unsafe fn integer(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        match Random::index(r, 4) {
            0 => num(Self::tree(this), Random::range(r, 0, Tunable::as_int(LITERAL_SMALL_INT_MAX.p()) as isize) as f64)
                as *mut Expression,
            1 => num(
                Self::tree(this),
                Random::range(
                    r,
                    Tunable::as_int(LITERAL_MEDIUM_INT_MIN.p()) as isize,
                    Tunable::as_int(LITERAL_MEDIUM_INT_MAX.p()) as isize,
                ) as f64,
            ) as *mut Expression,
            2 => {
                let mut v = *Random::pick::<f64>(r, Environment::numbers(Self::env(this)));
                if v != v || v != rt::f64_to_isize(v) as f64 {
                    v = 1.0;
                }
                num(Self::tree(this), v) as *mut Expression
            }
            _ => num(Self::tree(this), Random::range(r, 0, Tunable::as_int(LITERAL_LARGE_INT_MAX.p()) as isize) as f64)
                as *mut Expression,
        }
    }
}

pub static LITERAL_FRACTION_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_fraction_min() {
    Tunable::construct(
        LITERAL_FRACTION_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.fraction_min".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        -1e03,
        -1048576.0,
        1048576.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest numerator of a random fractional number literal (numerator / 8)".as_ptr(),
            __size: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FRACTION_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_fraction_max() {
    Tunable::construct(
        LITERAL_FRACTION_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.fraction_max".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        1e03,
        -1048576.0,
        1048576.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest numerator of a random fractional number literal (numerator / 8)".as_ptr(),
            __size: 71,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn number(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        match Random::index(r, 5) {
            0 | 1 => Self::integer(this),
            2 => {
                num(Self::tree(this), *Random::pick::<f64>(r, Environment::numbers(Self::env(this)))) as *mut Expression
            }
            3 => num(Self::tree(this), Random::double(r) * 10.0 - 5.0) as *mut Expression,
            _ => num(
                Self::tree(this),
                Random::range(
                    r,
                    Tunable::as_int(LITERAL_FRACTION_MIN.p()) as isize,
                    Tunable::as_int(LITERAL_FRACTION_MAX.p()) as isize,
                ) as f64
                    / 8.0,
            ) as *mut Expression,
        }
    }
}

pub static LITERAL_RANDOM_STRING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_random_string_chance() {
    Tunable::construct(
        LITERAL_RANDOM_STRING_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.random_string_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a string literal is a short random ASCII string instead of a corpus string"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_RANDOM_STRING_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_random_string_max_length() {
    Tunable::construct(
        LITERAL_RANDOM_STRING_MAX_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.random_string_max_length".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        6.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most characters in a random ASCII string literal".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_PROPERTY_NAME_STRING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_property_name_string_chance() {
    Tunable::construct(
        LITERAL_PROPERTY_NAME_STRING_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.property_name_string_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a string literal is a property name (useful for computed access)".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn string(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(LITERAL_RANDOM_STRING_CHANCE.p())) {
            // Short random ASCII string.
            rt::object!(basic_string<i8>, s = <basic_string<i8>>::construct());
            let n = Random::range(r, 0, Tunable::as_int(LITERAL_RANDOM_STRING_MAX_LENGTH.p()) as isize) as i32;
            for _ in 0..n {
                <basic_string<i8>>::push_back(s, (b'a' as usize).wrapping_add(Random::index(r, 26)) as i8);
            }
            return str_(Self::tree(this), <basic_string<i8>>::to_string_view(s)) as *mut Expression;
        }
        if Random::chance(r, Tunable::call(LITERAL_PROPERTY_NAME_STRING_CHANCE.p())) {
            // Property name as string (useful for computed access).
            return str_(Self::tree(this), Self::property_name(this)) as *mut Expression;
        }
        str_(
            Self::tree(this),
            *Random::pick::<basic_string_view<i8, CharTraitsI8>>(r, Environment::strings(Self::env(this))),
        ) as *mut Expression
    }

    pub unsafe fn boolean(this: *mut Self) -> *mut Expression {
        bool_(Self::tree(this), Random::coin(Self::rng(this))) as *mut Expression
    }
}

pub static LITERAL_BIGINT_TABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_bigint_table_chance() {
    Tunable::construct(
        LITERAL_BIGINT_TABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.bigint_table_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that a BigInt literal comes from the table of interesting values instead of being random"
                    .as_ptr(),
            __size: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_RANDOM_BIGINT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_random_bigint_max() {
    Tunable::construct(
        LITERAL_RANDOM_BIGINT_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.literal.random_bigint_max".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        1e06,
        0.0,
        (1i32 << 30) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest random BigInt literal (0..max)".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn bigint(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(LITERAL_BIGINT_TABLE_CHANCE.p())) {
            return bigint(
                Self::tree(this),
                basic_string_view::<i8, CharTraitsI8>::from_s(
                    *(BIGINT_BIG.p() as *const *const i8)
                        .add(Random::index(r, size_of::<[*const i8; 10]>() / size_of::<*const i8>())),
                ),
            ) as *mut Expression;
        }
        {
            rt::temp!(t, basic_string<i8>);
            bigint(
                Self::tree(this),
                <basic_string<i8>>::to_string_view({
                    to_string_isize(
                        t.p(),
                        Random::range(r, 0, Tunable::as_int(LITERAL_RANDOM_BIGINT_MAX.p()) as isize),
                    );
                    t.live()
                }),
            ) as *mut Expression
        }
    }
}

pub static BIGINT_BIG: rt::Const<[*const i8; 10]> = rt::Const::new([
    c"0".as_ptr(),
    c"1".as_ptr(),
    c"2".as_ptr(),
    c"255".as_ptr(),
    c"256".as_ptr(),
    c"4294967295".as_ptr(),
    c"9007199254740993".as_ptr(),
    c"18446744073709551615".as_ptr(),
    c"18446744073709551616".as_ptr(),
    c"340282366920938463463374607431768211456".as_ptr(),
]);

pub static REGEXP_GENERATED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_generated_chance() {
    Tunable::construct(REGEXP_GENERATED_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.regexp.generated_chance".as_ptr(), __size: 31, _of: std::marker::PhantomData }, 0.75, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a regexp literal gets a generated pattern rather than one of the environment's fixed ones".as_ptr(), __size: 106, _of: std::marker::PhantomData });
}

pub static REGEXP_MAX_TERMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_max_terms() {
    Tunable::construct(
        REGEXP_MAX_TERMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.regexp.max_terms".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most terms in one alternative of a pattern".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static REGEXP_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_max_depth() {
    Tunable::construct(
        REGEXP_MAX_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.regexp.max_depth".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"deepest group nesting in a pattern".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static REGEXP_FLAG_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_flag_chance() {
    Tunable::construct(
        REGEXP_FLAG_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.regexp.flag_chance".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of each of the flags d, g, i, m, s, y and of one unicode flag (u or v)".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

/// A random regular expression pattern from general building blocks: atoms,
/// escapes, character classes, groups, lookarounds, modifiers, quantifiers,
/// alternatives and backreferences. Valid by construction for its mode
/// (`unicode`: the u or v flag, `sets`: the v flag).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpPatternBuilder {
    pub r: *mut Random,
    pub unicode: bool,
    pub sets: bool,
    pub groups: i32,
    pub names: i32,
}

impl RegExpPatternBuilder {
    #[inline]
    pub unsafe fn new(r: *mut Random, unicode: bool, sets: bool) -> Self {
        Self { r, unicode, sets, groups: 0, names: 0 }
    }

    #[inline]
    pub unsafe fn build(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        Self::disjunction(this, 0, ret);
        core::mem::forget(_out);
    }

    #[inline]
    pub unsafe fn disjunction(this: *mut Self, depth: i32, out: *mut basic_string<i8>) {
        let alternatives: i32 =
            if Random::chance((*this).r, 0.25) { 2i32.wrapping_add(Random::index((*this).r, 2) as i32) } else { 1 };
        for i in 0..alternatives {
            if i > 0 {
                <basic_string<i8>>::add_assign_i8(out, b'|' as i8);
            }
            let terms: i32 =
                1i32.wrapping_add(Random::index((*this).r, Tunable::as_int(REGEXP_MAX_TERMS.p()) as usize) as i32);
            for _ in 0..terms {
                Self::term(this, depth, out);
            }
        }
    }

    #[inline]
    pub unsafe fn term(this: *mut Self, depth: i32, out: *mut basic_string<i8>) {
        let nest = depth < Tunable::as_int(REGEXP_MAX_DEPTH.p());
        match Random::index((*this).r, if nest { 9i32 } else { 6i32 } as usize) {
            0 | 1 => {
                Self::atom(this, out);
                Self::quantifier(this, out);
            }
            2 => {
                Self::class(this, out);
                Self::quantifier(this, out);
            }
            3 => {
                <basic_string<i8>>::add_assign_2(
                    out,
                    Random::pick_initializer_list::<*const i8>(
                        (*this).r,
                        initializer_list::<*const i8> {
                            __begin: &[c"^".as_ptr(), c"$".as_ptr(), c"\\b".as_ptr(), c"\\B".as_ptr()]
                                as *const [*const i8; 4] as *const *const i8,
                            __size: 4,
                        },
                    ),
                );
            }
            4 => {
                Self::backreference(this, out);
            }
            5 => {
                <basic_string<i8>>::add_assign_i8(out, b'.' as i8);
                Self::quantifier(this, out);
            }
            6 => {
                Self::group(this, depth, out);
                Self::quantifier(this, out);
            }
            7 => {
                // Never quantified: an error for lookbehinds, and for all
                // lookarounds in unicode mode.
                <basic_string<i8>>::add_assign_2(
                    out,
                    Random::pick_initializer_list::<*const i8>(
                        (*this).r,
                        initializer_list::<*const i8> {
                            __begin: &[c"(?=".as_ptr(), c"(?!".as_ptr(), c"(?<=".as_ptr(), c"(?<!".as_ptr()]
                                as *const [*const i8; 4] as *const *const i8,
                            __size: 4,
                        },
                    ),
                );
                Self::disjunction(this, depth.wrapping_add(1), out);
                <basic_string<i8>>::add_assign_i8(out, b')' as i8);
            }
            _ => {
                <basic_string<i8>>::add_assign_2(
                    out,
                    Random::pick_initializer_list::<*const i8>(
                        (*this).r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"(?i:".as_ptr(),
                                c"(?m:".as_ptr(),
                                c"(?s:".as_ptr(),
                                c"(?-i:".as_ptr(),
                                c"(?i-s:".as_ptr(),
                                c"(?ms:".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size: 6,
                        },
                    ),
                );
                Self::disjunction(this, depth.wrapping_add(1), out);
                <basic_string<i8>>::add_assign_i8(out, b')' as i8);
                Self::quantifier(this, out);
            }
        }
    }

    #[inline]
    pub unsafe fn atom(this: *mut Self, out: *mut basic_string<i8>) {
        match Random::index((*this).r, 4) {
            0 => {
                <basic_string<i8>>::add_assign_2(
                    out,
                    Random::pick_initializer_list::<*const i8>(
                        (*this).r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"a".as_ptr(),
                                c"b".as_ptr(),
                                c"x".as_ptr(),
                                c"Z".as_ptr(),
                                c"0".as_ptr(),
                                c"7".as_ptr(),
                                c"_".as_ptr(),
                                c" ".as_ptr(),
                                c",".as_ptr(),
                                c"-".as_ptr(),
                                c":".as_ptr(),
                                c"é".as_ptr(),
                                c"中".as_ptr(),
                            ] as *const [*const i8; 13] as *const *const i8,
                            __size: 13,
                        },
                    ),
                );
            }
            1 => {
                <basic_string<i8>>::add_assign_2(
                    out,
                    Random::pick_initializer_list::<*const i8>(
                        (*this).r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"\\d".as_ptr(),
                                c"\\D".as_ptr(),
                                c"\\w".as_ptr(),
                                c"\\W".as_ptr(),
                                c"\\s".as_ptr(),
                                c"\\S".as_ptr(),
                                c"\\n".as_ptr(),
                                c"\\t".as_ptr(),
                                c"\\.".as_ptr(),
                                c"\\/".as_ptr(),
                                c"\\\\".as_ptr(),
                            ] as *const [*const i8; 11] as *const *const i8,
                            __size: 11,
                        },
                    ),
                );
            }
            2 => {
                let mut t = rt::room!([*const i8; 4]);
                let mut t_2 = rt::room!([*const i8; 3]);
                <basic_string<i8>>::add_assign_2(
                    out,
                    if (*this).unicode {
                        Random::pick_initializer_list::<*const i8>(
                            (*this).r,
                            initializer_list::<*const i8> {
                                __begin: {
                                    t = [
                                        c"\\u{1F600}".as_ptr(),
                                        c"\\u0041".as_ptr(),
                                        c"\\x7f".as_ptr(),
                                        c"\\cJ".as_ptr(),
                                    ];
                                    &raw const t
                                } as *const *const i8,
                                __size: 4,
                            },
                        )
                    } else {
                        Random::pick_initializer_list::<*const i8>(
                            (*this).r,
                            initializer_list::<*const i8> {
                                __begin: {
                                    t_2 = [c"\\u0041".as_ptr(), c"\\x7f".as_ptr(), c"\\cJ".as_ptr()];
                                    &raw const t_2
                                } as *const *const i8,
                                __size: 3,
                            },
                        )
                    },
                );
            }
            _ => {
                if (*this).unicode {
                    <basic_string<i8>>::add_assign_2(
                        out,
                        Random::pick_initializer_list::<*const i8>(
                            (*this).r,
                            initializer_list::<*const i8> {
                                __begin: &[
                                    c"\\p{L}".as_ptr(),
                                    c"\\P{L}".as_ptr(),
                                    c"\\p{Lu}".as_ptr(),
                                    c"\\p{Nd}".as_ptr(),
                                    c"\\p{Script=Greek}".as_ptr(),
                                    c"\\p{ASCII}".as_ptr(),
                                ] as *const [*const i8; 6] as *const *const i8,
                                __size: 6,
                            },
                        ),
                    );
                } else {
                    <basic_string<i8>>::add_assign_2(
                        out,
                        Random::pick_initializer_list::<*const i8>(
                            (*this).r,
                            initializer_list::<*const i8> {
                                __begin: &[c"ab".as_ptr(), c"foo".as_ptr(), c"\\d\\d".as_ptr(), c"xyz".as_ptr()]
                                    as *const [*const i8; 4]
                                    as *const *const i8,
                                __size: 4,
                            },
                        ),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn class(this: *mut Self, out: *mut basic_string<i8>) {
        if (*this).sets && Random::chance((*this).r, 0.4) {
            <basic_string<i8>>::add_assign_2(
                out,
                Random::pick_initializer_list::<*const i8>(
                    (*this).r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"[\\p{L}--[a-z]]".as_ptr(),
                            c"[[a-z]&&[a-f]]".as_ptr(),
                            c"[\\q{abc|d}]".as_ptr(),
                            c"[\\p{ASCII}--\\p{L}]".as_ptr(),
                            c"[[0-9][a-c]]".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size: 5,
                    },
                ),
            );
            return;
        }
        <basic_string<i8>>::add_assign_2(
            out,
            Random::pick_initializer_list::<*const i8>(
                (*this).r,
                initializer_list::<*const i8> {
                    __begin: &[
                        c"[a-z]".as_ptr(),
                        c"[^a-z]".as_ptr(),
                        c"[0-9a-f]".as_ptr(),
                        c"[\\d]".as_ptr(),
                        c"[\\s\\S]".as_ptr(),
                        c"[A-Z_]".as_ptr(),
                        c"[^\\w]".as_ptr(),
                        c"[xyz]".as_ptr(),
                    ] as *const [*const i8; 8] as *const *const i8,
                    __size: 8,
                },
            ),
        );
    }

    #[inline]
    pub unsafe fn group(this: *mut Self, depth: i32, out: *mut basic_string<i8>) {
        match Random::index((*this).r, 3) {
            0 => {
                <basic_string<i8>>::add_assign_i8(out, b'(' as i8);
                (*this).groups = (*this).groups.wrapping_add(1);
            }
            1 => {
                <basic_string<i8>>::add_assign_2(out, c"(?:".as_ptr());
            }
            _ => {
                (*this).names = (*this).names.wrapping_add(1);
                (*this).groups = (*this).groups.wrapping_add(1);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str_move(t_2.p(), c"(?<g".as_ptr(), {
                                to_string(t.p(), (*this).names);
                                t.live()
                            });
                            t_2.live()
                        },
                        c">".as_ptr(),
                    );
                    <basic_string<i8>>::add_assign(out, t_3.live());
                }
            }
        }
        Self::disjunction(this, depth.wrapping_add(1), out);
        <basic_string<i8>>::add_assign_i8(out, b')' as i8);
    }

    #[inline]
    pub unsafe fn backreference(this: *mut Self, out: *mut basic_string<i8>) {
        if (*this).names > 0 && Random::coin((*this).r) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"\\k<g".as_ptr(), {
                            to_string_usize(
                                t.p(),
                                1usize.wrapping_add(Random::index((*this).r, (*this).names as usize)),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".as_ptr(),
                );
                <basic_string<i8>>::add_assign(out, t_3.live());
            }
        } else if (*this).groups > 0 {
            // In a group, so that a following digit does not extend the number.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"(?:\\".as_ptr(), {
                            to_string_usize(
                                t.p(),
                                1usize.wrapping_add(Random::index((*this).r, (*this).groups as usize)),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
                <basic_string<i8>>::add_assign(out, t_3.live());
            }
        } else {
            Self::atom(this, out);
        }
    }

    #[inline]
    pub unsafe fn quantifier(this: *mut Self, out: *mut basic_string<i8>) {
        if !Random::chance((*this).r, 0.4) {
            return;
        }
        <basic_string<i8>>::add_assign_2(
            out,
            Random::pick_initializer_list::<*const i8>(
                (*this).r,
                initializer_list::<*const i8> {
                    __begin: &[
                        c"*".as_ptr(),
                        c"+".as_ptr(),
                        c"?".as_ptr(),
                        c"{2}".as_ptr(),
                        c"{1,3}".as_ptr(),
                        c"{0,}".as_ptr(),
                    ] as *const [*const i8; 6] as *const *const i8,
                    __size: 6,
                },
            ),
        );
        if Random::chance((*this).r, 0.3) {
            <basic_string<i8>>::add_assign_i8(out, b'?' as i8);
        }
    }
}

impl CodeGen {
    pub unsafe fn regexp(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if !Random::chance(r, Tunable::call(REGEXP_GENERATED_CHANCE.p())) {
            let re = Random::pick::<PairStringViewBasicStringViewStringView>(r, Environment::regexps(Self::env(this)));
            return regexp(Self::tree(this), (*re).first, (*re).second) as *mut Expression;
        }
        rt::object!(basic_string<i8>, flags = <basic_string<i8>>::construct());
        {
            rt::local!(t, [i8; 6]);
            *(t as *mut i8) = b'd' as i8;
            *(t as *mut i8).add(1) = b'g' as i8;
            *(t as *mut i8).add(2) = b'i' as i8;
            *(t as *mut i8).add(3) = b'm' as i8;
            *(t as *mut i8).add(4) = b's' as i8;
            *(t as *mut i8).add(5) = b'y' as i8;
            let range = initializer_list::<i8> { __begin: t as *const i8, __size: 6 };
            for flag in rt::values(range.begin(), range.end()) {
                if Random::chance(r, Tunable::call(REGEXP_FLAG_CHANCE.p())) {
                    <basic_string<i8>>::add_assign_i8(flags, flag);
                }
            }
        }
        let unicode = Random::chance(r, Tunable::call(REGEXP_FLAG_CHANCE.p()));
        let sets = unicode && Random::coin(r);
        if unicode {
            <basic_string<i8>>::add_assign_i8(flags, if sets { b'v' as i8 } else { b'u' as i8 });
        }
        let mut builder = RegExpPatternBuilder::new(r, unicode, sets);
        {
            rt::temp!(t, basic_string<i8>);
            regexp(
                Self::tree(this),
                <basic_string<i8>>::to_string_view({
                    RegExpPatternBuilder::build(t.p(), &raw mut builder);
                    t.live()
                }),
                <basic_string<i8>>::to_string_view(flags),
            ) as *mut Expression
        }
    }

    pub unsafe fn nullish(this: *mut Self) -> *mut Expression {
        if Random::coin(Self::rng(this)) {
            null(Self::tree(this)) as *mut Expression
        } else {
            undefined(Self::tree(this)) as *mut Expression
        }
    }
}

pub static CODE_GEN_MAX_EXPR_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_code_gen_max_expr_depth() {
    Tunable::construct(
        CODE_GEN_MAX_EXPR_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.max_expr_depth".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        24.0,
        2.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"deepest nesting of expressions, literals and call arguments across CodeGen helpers".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn too_deep(this: *const Self) -> bool {
        (*(*this).ctx).expr_depth > Tunable::as_int(CODE_GEN_MAX_EXPR_DEPTH.p())
    }

    pub unsafe fn leaf(this: *mut Self, type_: JsType) -> *mut Expression {
        let id = Self::variable(this, type_);
        if !id.is_null() {
            return id as *mut Expression;
        }
        match type_ {
            JsType::String => Self::string(this),
            JsType::Boolean => Self::boolean(this),
            JsType::BigInt => Self::bigint(this),
            JsType::RegExp => Self::regexp(this),
            JsType::Nullish => Self::nullish(this),
            JsType::Array => {
                array(Self::tree(this), &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression
            }
            JsType::Object => {
                object(Self::tree(this), &mut rt::scoped(VectorNodePtrAllocator::new()).0) as *mut Expression
            }
            JsType::Function => arrow_expr(
                Self::tree(this),
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                Self::number(this),
                false,
            ) as *mut Expression,
            JsType::Symbol => {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                call(
                    Self::tree(this),
                    ast_builder::id(
                        Self::tree(this),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Symbol".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [Self::string(this)];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            }
            _ => Self::number(this),
        }
    }

    // --- leaves ----------------------------------------------------------------

    pub unsafe fn literal(this: *mut Self, mut type_: JsType) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return Self::leaf(this, type_);
        }
        if matches!(type_, JsType::Unknown) {
            type_ = random_literal_type(Self::rng(this));
        }
        match type_ {
            JsType::Number => Self::number(this),
            JsType::String => Self::string(this),
            JsType::Boolean => Self::boolean(this),
            JsType::BigInt => Self::bigint(this),
            JsType::RegExp => Self::regexp(this),
            JsType::Nullish => Self::nullish(this),
            JsType::Array => Self::array_literal(this, 1),
            JsType::Object => Self::object_literal(this, 1),
            JsType::Function => {
                // leaf-ish: no nested statements
                Self::function_value(this, (*(*this).ctx).max_depth, std::ptr::null_mut::<VectorJsType>())
            }
            JsType::Symbol => {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                call(
                    Self::tree(this),
                    id(
                        Self::tree(this),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Symbol".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [Self::string(this)];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            }
            _ => {
                // Types that need a constructor.
                let e = Self::construct(this, type_);
                if !e.is_null() {
                    return e;
                }
                Self::number(this)
            }
        }
    }
}

pub static VARIABLE_RECENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_variable_recent_chance() {
    Tunable::construct(VARIABLE_RECENT_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.variable.recent_chance".as_ptr(), __size: 30, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a variable reference is drawn from the first few candidates only (recently declared ones)".as_ptr(), __size: 106, _of: std::marker::PhantomData });
}

pub static VARIABLE_RECENT_WINDOW: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_variable_recent_window() {
    Tunable::construct(
        VARIABLE_RECENT_WINDOW.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.variable.recent_window".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"number of leading candidates considered when preferring recently declared variables".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// A visible variable of `type` (Unknown = any), or nullptr.
    pub unsafe fn variable(this: *mut Self, type_: JsType) -> *mut Identifier {
        rt::scoped!(VectorVariablePtrAllocator, candidates = VectorVariablePtrAllocator::new());
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            if eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) && !(*(*this).ctx).syntax.has_arguments
            {
                continue;
            }
            if matches!(type_, JsType::Unknown) || (*v).type_ == type_ {
                VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
            }
        }
        if VectorVariablePtrAllocator::empty(&raw const candidates) && !matches!(type_, JsType::Unknown) {
            // Fall back to variables of unknown type, which may well have the
            // requested type at runtime.
            for v in rt::each(
                VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
                VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
            ) {
                if matches!((*v).type_, JsType::Unknown)
                    && !eq(
                        (*v).name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"arguments".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    )
                {
                    VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
                }
            }
        }
        if VectorVariablePtrAllocator::empty(&raw const candidates) {
            return std::ptr::null_mut::<Identifier>();
        }
        // Prefer recently declared (innermost) variables slightly.
        let index: usize = if Random::chance(Self::rng(this), Tunable::call(VARIABLE_RECENT_CHANCE.p())) {
            Random::index(
                Self::rng(this),
                VectorVariablePtrAllocator::size(&raw const candidates)
                    .min(Tunable::as_int(VARIABLE_RECENT_WINDOW.p()) as usize),
            )
        } else {
            Random::index(Self::rng(this), VectorVariablePtrAllocator::size(&raw const candidates))
        };
        id(Self::tree(this), (**VectorVariablePtrAllocator::index(&raw mut candidates, index)).name)
    }

    /// A visible variable that may be assigned to, or nullptr.
    pub unsafe fn mutable_variable(this: *mut Self, type_: JsType) -> *mut Identifier {
        rt::scoped!(VectorVariablePtrAllocator, candidates = VectorVariablePtrAllocator::new());
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            if (*v).is_constant {
                continue;
            }
            if eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"eval".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ) {
                continue;
            }
            if matches!(type_, JsType::Unknown) || (*v).type_ == type_ {
                VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
            }
        }
        if VectorVariablePtrAllocator::empty(&raw const candidates) {
            return std::ptr::null_mut::<Identifier>();
        }
        id(Self::tree(this), (**Random::pick_ref::<*const Variable>(Self::rng(this), &raw mut candidates)).name)
    }

    pub unsafe fn has_variable(this: *mut Self, type_: JsType) -> bool {
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            if matches!(type_, JsType::Unknown) || (*v).type_ == type_ {
                return true;
            }
        }
        false
    }
}

// --- composite values
// ----------------------------------------------------------

pub static VALUE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_variable_chance() {
    Tunable::construct(
        VALUE_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.value.variable_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a value is an existing visible variable rather than a fresh expression".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static VALUE_COMPOUND_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_compound_max_depth() {
    Tunable::construct(VALUE_COMPOUND_MAX_DEPTH.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.value.compound_max_depth".as_ptr(), __size: 32, _of: std::marker::PhantomData }, 2.0, 0.0, 16.0, basic_string_view::<i8, CharTraitsI8> { __data: c"values nested less deeply than this may be compound expressions (arithmetic, comparison, concatenation)".as_ptr(), __size: 103, _of: std::marker::PhantomData });
}

pub static VALUE_COMPOUND_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_compound_chance() {
    Tunable::construct(
        VALUE_COMPOUND_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.value.compound_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a shallow value is a compound expression instead of a literal".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static VALUE_CONSTRUCT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_construct_chance() {
    Tunable::construct(
        VALUE_CONSTRUCT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.value.construct_chance".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that a value of an object-like type is a fresh `new` expression rather than a literal"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    // --- composite values ------------------------------------------------------

    /// A value of (roughly) `type`: variable, literal or a small expression.
    pub unsafe fn value(this: *mut Self, type_: JsType, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return Self::leaf(this, type_);
        }
        let r = Self::rng(this);
        // Variables first: reusing existing values creates data flow.
        if Random::chance(r, Tunable::call(VALUE_VARIABLE_CHANCE.p())) {
            let id = Self::variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        // Rarely a special value: a hole NaN, a thin string, a Wasm struct.
        let special = maybe_special_value(this, type_);
        if !special.is_null() {
            return special;
        }
        if (*(*this).ctx).cannot_throw {
            // Only literals: operators, calls and constructors can throw. A type
            // that needs a constructor gets a literal of another type.
            match type_ {
                JsType::Unknown
                | JsType::Number
                | JsType::String
                | JsType::Boolean
                | JsType::BigInt
                | JsType::RegExp
                | JsType::Nullish
                | JsType::Array
                | JsType::Object
                | JsType::Function
                | JsType::Symbol => return Self::literal(this, type_),
                _ => return Self::literal(this, JsType::Unknown),
            }
        }
        if depth < Tunable::as_int(VALUE_COMPOUND_MAX_DEPTH.p())
            && Random::chance(r, Tunable::call(VALUE_COMPOUND_CHANCE.p()))
        {
            match type_ {
                JsType::Number => return Self::binary_operation(this, depth + 1),
                JsType::Boolean => return Self::comparison(this, depth + 1),
                JsType::String => {
                    let id = Self::variable(this, JsType::String);
                    if !id.is_null() {
                        return binary(Self::tree(this), BinaryOp::Add, id as *mut Expression, Self::string(this))
                            as *mut Expression;
                    }
                }
                JsType::Unknown => return Self::expression(this, depth + 1),
                _ => {}
            }
        }
        if !matches!(
            type_,
            JsType::Unknown
                | JsType::Number
                | JsType::String
                | JsType::Boolean
                | JsType::BigInt
                | JsType::Nullish
                | JsType::RegExp
        ) && Random::chance(r, Tunable::call(VALUE_CONSTRUCT_CHANCE.p()))
        {
            let e = Self::construct(this, type_);
            if !e.is_null() {
                return e;
            }
        }
        Self::literal(this, type_)
    }
}

pub static EXPRESSION_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_max_depth() {
    Tunable::construct(
        EXPRESSION_MAX_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.expression.max_depth".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"expression nesting depth at which Expression() stops nesting and produces a plain value".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Any expression, possibly nested (depth-limited).
    pub unsafe fn expression(this: *mut Self, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return Self::leaf(this, JsType::Unknown);
        }
        let r = Self::rng(this);
        if depth >= Tunable::as_int(EXPRESSION_MAX_DEPTH.p()) {
            return Self::value(this, JsType::Unknown, depth);
        }
        match Random::index(r, 12) {
            0 => Self::binary_operation(this, depth + 1),
            1 => Self::comparison(this, depth + 1),
            2 => Self::unary_operation(this, depth + 1),
            3 => Self::builtin_call(this),
            4 => {
                let object = Self::object_like(this);
                Self::method_call(this, object, Builder::guess_type(object))
            }
            5 => Self::property(this, Self::object_like(this)),
            6 => {
                let e = Self::construct(this, JsType::Unknown);
                if !e.is_null() {
                    return e;
                }
                Self::leaf(this, JsType::Object)
            }
            7 => Self::call_with_arguments(this, Self::callable(this), 3) as *mut Expression,
            8 => cond(
                Self::tree(this),
                Self::condition(this, depth + 1),
                Self::value(this, JsType::Unknown, depth + 1),
                Self::value(this, JsType::Unknown, depth + 1),
            ) as *mut Expression,
            9 => logical(
                Self::tree(this),
                Self::random_logical_op(r),
                Self::value(this, JsType::Unknown, depth + 1),
                Self::value(this, JsType::Unknown, depth + 1),
            ) as *mut Expression,
            10 => unary(Self::tree(this), UnaryOp::Typeof, Self::value(this, JsType::Unknown, depth + 1))
                as *mut Expression,
            _ => Self::literal(this, JsType::Unknown),
        }
    }
}

pub static OBJECT_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_max_fields() {
    Tunable::construct(
        OBJECT_MAX_FIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.max_fields".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most properties an object literal gets".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_FIELD_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_field_continue_chance() {
    Tunable::construct(
        OBJECT_FIELD_CONTINUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.field_continue_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of adding one more property to an object literal (geometric count)".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_METHOD_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_method_max_depth() {
    Tunable::construct(
        OBJECT_METHOD_MAX_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_max_depth".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"object literals nested less deeply than this may contain methods and accessors".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_method_chance() {
    Tunable::construct(
        OBJECT_METHOD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object literal property is a method or accessor".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_METHOD_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_method_max_extra_statements() {
    Tunable::construct(
        OBJECT_METHOD_MAX_EXTRA_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_max_extra_statements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements an object-literal method body gets beyond its first one (geometric count)"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_getter_chance() {
    Tunable::construct(
        OBJECT_GETTER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.getter_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal method is a getter instead of a plain method".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_spread_chance() {
    Tunable::construct(
        OBJECT_SPREAD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.spread_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object literal property is a spread of a visible object variable".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_LITERAL_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_literal_key_chance() {
    Tunable::construct(
        OBJECT_LITERAL_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.literal_key_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object literal property has a numeric, string or bigint literal key".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_PROTO_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_proto_chance() {
    Tunable::construct(
        OBJECT_PROTO_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.proto_chance".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that an object literal property is a __proto__ entry with an object value (at most one)"
                    .as_ptr(),
            __size: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OBJECT_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_variable_key_chance() {
    Tunable::construct(
        OBJECT_VARIABLE_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.variable_key_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object literal property has a visible variable as computed key".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn object_literal(this: *mut Self, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return object(Self::tree(this), &mut rt::scoped(VectorNodePtrAllocator::new()).0) as *mut Expression;
        }
        let r = Self::rng(this);
        rt::scoped!(VectorNodePtrAllocator, properties = VectorNodePtrAllocator::new());
        let n = Random::small_count(
            r,
            Tunable::as_int(OBJECT_MAX_FIELDS.p()),
            Tunable::call(OBJECT_FIELD_CONTINUE_CHANCE.p()),
        );
        let mut has_proto = false;
        for _ in 0..n {
            if !has_proto && Random::chance(r, Tunable::call(OBJECT_PROTO_CHANCE.p())) {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut properties,
                    literal_prototype((*this).ctx, this, depth),
                );
                has_proto = true;
                continue;
            }
            let name = Self::property_name(this);
            if eq(
                name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"__proto__".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                if has_proto {
                    continue;
                }
                has_proto = true;
            }
            if !is_identifier_name(name) && Random::coin(r) {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut properties,
                    prop_expression(
                        Self::tree(this),
                        Self::key(this),
                        Self::value(this, JsType::Unknown, depth.wrapping_add(1)),
                        true,
                    ) as *mut Node,
                );
                continue;
            }
            if depth < Tunable::as_int(OBJECT_METHOD_MAX_DEPTH.p())
                && Random::chance(r, Tunable::call(OBJECT_METHOD_CHANCE.p()))
            {
                // Method or accessor.
                let mut settings = LiteralMemberSettings::new();
                settings.depth = depth;
                settings.getter_chance = Tunable::call(OBJECT_GETTER_CHANCE.p());
                settings.max_extra_statements = Tunable::as_int(OBJECT_METHOD_MAX_EXTRA_STATEMENTS.p());
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut properties,
                    literal_method((*this).ctx, this, name, &raw const settings),
                );
                continue;
            }
            if !(*(*this).ctx).cannot_throw && Random::chance(r, Tunable::call(OBJECT_VARIABLE_KEY_CHANCE.p())) {
                // Fuzzilli: ObjectLiteralComputedPropertyGenerator, :900.
                let id = Self::variable(this, JsType::Unknown);
                if !id.is_null() {
                    VectorNodePtrAllocator::push_back_move_move(
                        &raw mut properties,
                        prop_expression(
                            Self::tree(this),
                            id as *mut Expression,
                            Self::value(this, JsType::Unknown, depth.wrapping_add(1)),
                            true,
                        ) as *mut Node,
                    );
                    continue;
                }
            }
            // A spread runs the getters of the source object.
            if !(*(*this).ctx).cannot_throw && Random::chance(r, Tunable::call(OBJECT_SPREAD_CHANCE.p())) {
                let spread = Self::variable(this, JsType::Object) as *mut Expression;
                if !spread.is_null() {
                    VectorNodePtrAllocator::push_back_move_move(
                        &raw mut properties,
                        &raw mut (*ast_builder::spread(Self::tree(this), spread)).base.base,
                    );
                    continue;
                }
            }
            let key: basic_string_view<i8, CharTraitsI8> = if is_identifier_name(name) {
                name
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"p".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                }
            };
            if Random::chance(r, Tunable::call(OBJECT_LITERAL_KEY_CHANCE.p())) {
                // A literal key: `{1: v}`, `{"a b": v}`, `{10n: v}`. These are not
                // computed keys: the parser canonicalizes them while building the
                // literal's boilerplate, a path identifier keys never take.
                let literal_key: *mut Expression;
                match Random::index(r, 3) {
                    0 => {
                        // A numeric key is a plain literal: no sign allowed.
                        let integer = Self::integer(this);
                        let number = Node::as_::<NumericLiteral, { NumericLiteral::KIND as u8 }>(integer as *mut Node);
                        if !number.is_null() {
                            (*number).value = rt::math::fabs((*number).value);
                            literal_key = number as *mut Expression;
                        } else {
                            literal_key = num(Self::tree(this), Random::index(r, 1000) as f64) as *mut Expression;
                        }
                    }
                    1 => {
                        literal_key = Self::string(this);
                        let str_ = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(literal_key as *mut Node);
                        if !str_.is_null() && eq_str(&raw const (*str_).value, c"__proto__".as_ptr()) {
                            if has_proto {
                                continue;
                            }
                            has_proto = true;
                        }
                    }
                    _ => {
                        literal_key = Self::bigint(this);
                    }
                }
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut properties,
                    prop_expression(
                        Self::tree(this),
                        literal_key,
                        Self::value(this, JsType::Unknown, depth.wrapping_add(1)),
                        /* computed= */ false,
                    ) as *mut Node,
                );
                continue;
            }
            if !is_identifier_name(name) && !name.starts_with_str_2(c"Symbol.".as_ptr()) {
                // A string or numeric key such as "!" or 42. A well-known symbol
                // keeps the plain key: a non-function value there makes coercions
                // throw.
                let mut computed = false;
                let name_key = members::literal_key(Self::tree(this), name, &raw mut computed);
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut properties,
                    prop_expression(
                        Self::tree(this),
                        name_key,
                        Self::value(this, JsType::Unknown, depth.wrapping_add(1)),
                        computed,
                    ) as *mut Node,
                );
                continue;
            }
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut properties,
                prop(Self::tree(this), key, Self::value(this, JsType::Unknown, depth.wrapping_add(1))) as *mut Node,
            );
        }
        object(Self::tree(this), &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut properties)).0)
            as *mut Expression
    }
}

pub static ARRAY_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_max_elements() {
    Tunable::construct(
        ARRAY_MAX_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.array.max_elements".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements an array literal gets".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARRAY_ELEMENT_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_element_continue_chance() {
    Tunable::construct(
        ARRAY_ELEMENT_CONTINUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.array.element_continue_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of adding one more element to an array literal (geometric count)".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARRAY_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_hole_chance() {
    Tunable::construct(
        ARRAY_HOLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.array.hole_chance".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an array literal element is a hole".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARRAY_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_spread_chance() {
    Tunable::construct(
        ARRAY_SPREAD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.array.spread_chance".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an array literal element is a spread of a visible array variable".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARRAY_INTEGER_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_integer_element_chance() {
    Tunable::construct(ARRAY_INTEGER_ELEMENT_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.array.integer_element_chance".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.7, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an element of a numeric array literal is an integer literal rather than any number value".as_ptr(), __size: 105, _of: std::marker::PhantomData });
}

pub static ARRAY_HOLEY_NUMBER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_holey_number_chance() {
    Tunable::construct(ARRAY_HOLEY_NUMBER_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.array.holey_number_chance".as_ptr(), __size: 33, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an array literal has numbers and at least one hole ([1, , 3]), for HOLEY_SMI_ELEMENTS and HOLEY_DOUBLE_ELEMENTS".as_ptr(), __size: 128, _of: std::marker::PhantomData });
}

pub static ARRAY_HOLEY_NUMBER_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_holey_number_hole_chance() {
    Tunable::construct(
        ARRAY_HOLEY_NUMBER_HOLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.array.holey_number_hole_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an element of such an array literal is a hole".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn array_literal(this: *mut Self, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return array(Self::tree(this), &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression;
        }
        let r = Self::rng(this);
        rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
        let n = Random::small_count(
            r,
            Tunable::as_int(ARRAY_MAX_ELEMENTS.p()),
            Tunable::call(ARRAY_ELEMENT_CONTINUE_CHANCE.p()),
        );
        if Random::chance(r, Tunable::call(ARRAY_HOLEY_NUMBER_CHANCE.p())) {
            let mut hole = false;
            for _ in 0..n {
                if Random::chance(r, Tunable::call(ARRAY_HOLEY_NUMBER_HOLE_CHANCE.p())) {
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut elements,
                        std::ptr::null_mut::<Expression>(),
                    );
                    hole = true;
                } else if Random::chance(r, Tunable::call(ARRAY_INTEGER_ELEMENT_CHANCE.p())) {
                    VectorExpressionPtrAllocator::push_back_move_move(&raw mut elements, Self::integer(this));
                } else {
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut elements,
                        Self::value(this, JsType::Number, depth.wrapping_add(1)),
                    );
                }
            }
            if !hole {
                // At least one hole.
                VectorExpressionPtrAllocator::insert_move(
                    &raw mut elements,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        VectorExpressionPtrAllocator::begin(&raw mut elements).add(Random::index(
                            r,
                            VectorExpressionPtrAllocator::size(&raw const elements).wrapping_add(1),
                        ) as isize),
                    ),
                    &mut std::ptr::null_mut::<Expression>(),
                );
            }
            return array(Self::tree(this), &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0)
                as *mut Expression;
        }
        let mut element_type = JsType::Unknown;
        // Homogeneous arrays are common and exercise elements kinds.
        match Random::index(r, 5) {
            0 => {
                element_type = JsType::Number;
            }
            1 => {
                element_type = JsType::String;
            }
            2 => {
                element_type = JsType::Object;
            }
            _ => {}
        }
        for _ in 0..n {
            if Random::chance(r, Tunable::call(ARRAY_HOLE_CHANCE.p())) {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut elements,
                    std::ptr::null_mut::<Expression>(),
                ); // hole
            } else if !(*(*this).ctx).cannot_throw && Random::chance(r, Tunable::call(ARRAY_SPREAD_CHANCE.p())) {
                // Variable(kArray) can fall back to a value that is not iterable.
                let id = Self::variable(this, JsType::Array);
                if !id.is_null() {
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut elements,
                        spread(Self::tree(this), id as *mut Expression) as *mut Expression,
                    );
                    continue;
                }
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut elements,
                    Self::value(this, element_type, depth.wrapping_add(1)),
                );
            } else if matches!(element_type, JsType::Number)
                && Random::chance(r, Tunable::call(ARRAY_INTEGER_ELEMENT_CHANCE.p()))
            {
                VectorExpressionPtrAllocator::push_back_move_move(&raw mut elements, Self::integer(this));
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut elements,
                    Self::value(this, element_type, depth.wrapping_add(1)),
                );
            }
        }
        array(Self::tree(this), &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0)
            as *mut Expression
    }
}

pub static FUNCTION_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_max_params() {
    Tunable::construct(
        FUNCTION_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.function.max_params".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters a generated function expression declares".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_arrow_chance() {
    Tunable::construct(
        FUNCTION_ARROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.function.arrow_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a generated function expression is an arrow function".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_async_chance() {
    Tunable::construct(
        FUNCTION_ASYNC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.function.async_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a generated function expression is async".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_generator_chance() {
    Tunable::construct(
        FUNCTION_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.function.generator_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.08,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a generated non-arrow function expression is a generator".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_max_extra_statements() {
    Tunable::construct(
        FUNCTION_MAX_EXTRA_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.function.max_extra_statements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements a generated function body gets beyond its first one (geometric count)".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PARAMETERS_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_rest_chance() {
    Tunable::construct(
        PARAMETERS_REST_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.parameters.rest_chance".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the last parameter of a generated function is a rest parameter (...a)".as_ptr(),
            __size: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PARAMETERS_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_default_chance() {
    Tunable::construct(
        PARAMETERS_DEFAULT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.parameters.default_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a parameter of a generated function gets a default value (a = v)".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PARAMETERS_TYPE_THRESHOLD: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_type_threshold() {
    Tunable::construct(
        PARAMETERS_TYPE_THRESHOLD.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.parameters.type_threshold".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest visible variables of a type that make the type a candidate for a typed parameter".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PARAMETERS_UNTYPED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_untyped_chance() {
    Tunable::construct(
        PARAMETERS_UNTYPED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.parameters.untyped_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a parameter of a typed function has no type even if typed candidates exist"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Types for the `count` parameters of a new function: types that enough
    /// visible variables have, so that calls can pass these variables.
    /// Fuzzilli's randomParameters() (ProgramBuilder.swift:641-707). A parameter
    /// type is a type that at least a few visible variables have. Then the calls
    /// of the function can pass these variables.
    pub unsafe fn parameter_types(ret: *mut VectorJsType, this: *mut Self, count: i32) {
        let r = Self::rng(this);
        let mut counts: [i32; 256] = [0; 256];
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            if !eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                let p = (&raw mut counts as *mut i32).offset((*v).type_ as isize);
                *p = (*p).wrapping_add(1);
            }
        }
        rt::scoped!(VectorJsType, candidates = VectorJsType::new());
        for i in 0..256i32 {
            let type_ = JsType::js_type(i as u8);
            if !matches!(type_, JsType::Unknown)
                && *(&raw mut counts as *mut i32).offset(i as isize) >= Tunable::as_int(PARAMETERS_TYPE_THRESHOLD.p())
            {
                VectorJsType::push_back_3(&raw mut candidates, type_);
            }
        }
        *ret = VectorJsType::new();
        let _types = rt::guard(ret);
        VectorJsType::reserve_3(ret, count.max(0) as usize);
        for _ in 0..count {
            if VectorJsType::empty(&raw const candidates)
                || Random::chance(r, Tunable::call(PARAMETERS_UNTYPED_CHANCE.p()))
            {
                VectorJsType::push_back_move_move_4(ret, JsType::Unknown);
            } else {
                VectorJsType::push_back_3(ret, *Random::pick_ref::<JsType>(r, &raw mut candidates));
            }
        }
        core::mem::forget(_types);
    }

    /// `count` parameters for a function whose body uses `nested`. Declares
    /// each fresh name in `nested`. The last parameter can be a rest parameter
    /// (an array), and the others can have a default value that uses the
    /// earlier parameters. Appends the names to `names` if it is not null.
    /// If `types` is not null, each parameter gets a type from
    /// ParameterTypes(), the body sees the parameter with this type, and the
    /// types go to `types`.
    pub unsafe fn parameters(
        ret: *mut VectorExpressionPtrAllocator,
        this: *mut Self,
        nested: *mut GenContext,
        count: i32,
        prefix: basic_string_view<i8, CharTraitsI8>,
        names: *mut VectorStringViewAllocator,
        types: *mut VectorJsType,
    ) {
        let r = Self::rng(this);
        *ret = VectorExpressionPtrAllocator::new();
        let _params = rt::guard(ret);
        let rest = count > 0 && Random::chance(r, Tunable::call(PARAMETERS_REST_CHANCE.p()));
        rt::scoped!(VectorJsType, param_types = VectorJsType::new());
        if !types.is_null() {
            {
                rt::temp!(t, VectorJsType);
                Self::parameter_types(t.p(), this, count);
                VectorJsType::assign_move(&raw mut param_types, t.live());
            }
            VectorJsType::assign_x_vector_3(types, &raw const param_types);
        } else {
            VectorJsType::assign_usize_usize(&raw mut param_types, count.max(0) as usize, &JsType::Unknown);
        }
        // A default value sees the enclosing variables and the earlier parameters.
        let mut defaults = Self::new(nested);
        let before = VectorVariableAllocator::size(&raw const (*nested).visible);
        for i in 0..count {
            let name = Builder::fresh_name((*(*this).ctx).builder, prefix);
            if !names.is_null() {
                VectorStringViewAllocator::push_back(names, name);
            }
            if rest && i == count.wrapping_sub(1) {
                VectorExpressionPtrAllocator::push_back_move_move(
                    ret,
                    ast_builder::rest(Self::tree(this), id(Self::tree(this), name) as *mut Expression)
                        as *mut Expression,
                );
                GenContext::declare(nested, name, JsType::Array, false);
                continue;
            }
            let type_ = *VectorJsType::index(&raw mut param_types, i as usize);
            let mut param = id(Self::tree(this), name) as *mut Expression;
            if Random::chance(r, Tunable::call(PARAMETERS_DEFAULT_CHANCE.p())) {
                param =
                    with_default(Self::tree(this), param, Self::value(&raw mut defaults, type_, 1)) as *mut Expression;
            }
            VectorExpressionPtrAllocator::push_back(ret, param);
            GenContext::declare(nested, name, type_, false);
        }
        // Declare() inserts at the front, so the parameters are now last first.
        // Put the first parameter first: JitOptimize gives its warm-up values to
        // the first argument.
        let added = VectorVariableAllocator::size(&raw const (*nested).visible).wrapping_sub(before);
        if added > 1 {
            reverse::<__wrap_iter<*mut Variable>, 0>(
                VectorVariableAllocator::begin(&raw mut (*nested).visible),
                VectorVariableAllocator::begin(&raw mut (*nested).visible).add(added as isize),
            );
        }
        core::mem::forget(_params);
    }

    /// True if a function with `params` can have a "use strict" directive:
    /// no default, rest or pattern parameter.
    pub unsafe fn simple_parameters(params: *const VectorExpressionPtrAllocator) -> bool {
        let mut begin = VectorExpressionPtrAllocator::begin_const(params);
        let end = VectorExpressionPtrAllocator::end_const(params);
        while !eq_wrap_iter_wrap_iter::<*mut Expression>(begin, end) {
            let param = *begin.deref() as *const Expression;
            if !(*param).base.is::<{ Identifier::KIND as u8 }>() {
                return false;
            }
            __wrap_iter::<*const *mut Expression>::inc(&raw mut begin);
        }
        true
    }

    /// A "use strict" directive for the start of a function body.
    pub unsafe fn use_strict(this: *mut Self) -> *mut Statement {
        let s = expr_stmt(
            Self::tree(this),
            str_(
                Self::tree(this),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"use strict".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
        );
        (*s).is_directive = true;
        (*s).directive = basic_string_view::<i8, CharTraitsI8> {
            __data: c"use strict".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        };
        s as *mut Statement
    }
}

pub static FUNCTION_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_strict_chance() {
    Tunable::construct(FUNCTION_STRICT_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.function.strict_chance".as_ptr(), __size: 30, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a generated function body with simple parameters starts with a 'use strict' directive".as_ptr(), __size: 102, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// A function or arrow expression with a generated body. If
    /// `parameter_types` is not null, the parameters get types (see
    /// Parameters()), and their types go to `parameter_types`.
    pub unsafe fn function_value(this: *mut Self, depth: i32, parameter_types: *mut VectorJsType) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            if !parameter_types.is_null() {
                VectorJsType::clear(parameter_types);
            }
            return arrow_expr(
                Self::tree(this),
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                Self::number(this),
                false,
            ) as *mut Expression;
        }
        let r = Self::rng(this);
        let n = Random::range(r, 0, Tunable::as_int(FUNCTION_MAX_PARAMS.p()) as isize) as i32;
        rt::object!(nested = GenContext::nested((*this).ctx, true, /* is_arrow= */ false, false, false));
        let arrow = Random::chance(r, Tunable::call(FUNCTION_ARROW_CHANCE.p()));
        let is_async = Random::chance(r, Tunable::call(FUNCTION_ASYNC_CHANCE.p()));
        let is_generator = !arrow && Random::chance(r, Tunable::call(FUNCTION_GENERATOR_CHANCE.p()));
        (*nested).syntax.in_async = is_async;
        (*nested).syntax.in_generator = is_generator;
        if arrow {
            // Arrows keep the enclosing this/arguments/super context.
            (*nested).syntax.has_arguments = (*(*this).ctx).syntax.has_arguments;
            (*nested).syntax.in_method = (*(*this).ctx).syntax.in_method;
            (*nested).syntax.in_constructor = false;
            (*nested).syntax.in_class_field = (*(*this).ctx).syntax.in_class_field;
            (*nested).syntax.in_static_block = (*(*this).ctx).syntax.in_static_block;
        }
        // After the context is complete: default values must respect it.
        rt::object!(
            VectorExpressionPtrAllocator,
            params = Self::parameters(
                this,
                nested,
                n,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData
                },
                std::ptr::null_mut::<VectorStringViewAllocator>(),
                parameter_types
            )
        );
        // A "use strict" directive (Fuzzilli's StrictModeFunctionGenerator,
        // CodeGenerators.swift:1703) needs a simple parameter list.
        let strict = !(*(*this).ctx).syntax.strict
            && Self::simple_parameters(params)
            && Random::chance(r, Tunable::call(FUNCTION_STRICT_CHANCE.p()));
        if strict {
            (*nested).syntax.strict = true;
        }
        let mut inner = Self::new(nested);
        rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
        if depth < (*(*this).ctx).max_depth {
            {
                rt::temp!(t, VectorStatementPtrAllocator);
                Self::body(
                    t.p(),
                    &raw mut inner,
                    nested,
                    1i32.wrapping_add(Random::small_count(r, Tunable::as_int(FUNCTION_MAX_EXTRA_STATEMENTS.p()), 0.5)),
                );
                VectorStatementPtrAllocator::assign_move(&raw mut body, t.live());
            }
        }
        if arrow && VectorStatementPtrAllocator::empty(&raw const body) && !strict && Random::coin(r) {
            let fn_ = arrow_expr(
                Self::tree(this),
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                Self::expression(&raw mut inner, depth.wrapping_add(1)),
                is_async,
            );
            VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
            return fn_ as *mut Expression;
        }
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            return_(Self::tree(this), Self::value(&raw mut inner, JsType::Unknown, depth.wrapping_add(1)))
                as *mut Statement,
        );
        if strict {
            VectorStatementPtrAllocator::insert_move(
                &raw mut body,
                __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(&raw mut body)),
                &mut Self::use_strict(this),
            );
        }
        if arrow {
            let fn_ = ast_builder::arrow(
                Self::tree(this),
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                is_async,
            );
            VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
            (*fn_).base_function_data.strict = strict;
            return fn_ as *mut Expression;
        }
        let fn_ = function(
            Self::tree(this),
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
            is_async,
            is_generator,
        );
        VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
        (*fn_).base_function_data.strict = strict;
        fn_ as *mut Expression
    }
}

pub static CALLABLE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_callable_variable_chance() {
    Tunable::construct(
        CALLABLE_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.callable.variable_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callee is a visible function variable".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CALLABLE_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_callable_builtin_chance() {
    Tunable::construct(
        CALLABLE_BUILTIN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.callable.builtin_chance".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callee is a builtin function-valued global".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CALLABLE_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_callable_class_chance() {
    Tunable::construct(
        CALLABLE_CLASS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.callable.class_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callee is a visible class variable".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Something callable: a function variable, a builtin function or a new
    /// arrow function.
    pub unsafe fn callable(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(CALLABLE_VARIABLE_CHANCE.p())) {
            let id = Self::variable(this, JsType::Function);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        if Random::chance(r, Tunable::call(CALLABLE_BUILTIN_CHANCE.p())) {
            // A builtin function-valued global.
            rt::scoped!(VectorBuiltinGlobalPtrAllocator, functions = VectorBuiltinGlobalPtrAllocator::new());
            let range = Environment::globals(Self::env(this));
            for g in rt::each(
                VectorBuiltinGlobalAllocator::begin_const(range).__i,
                VectorBuiltinGlobalAllocator::end_const(range).__i,
            ) {
                if matches!((*g).type_, JsType::Function) && !(*g).constructible {
                    VectorBuiltinGlobalPtrAllocator::push_back_move_move(&raw mut functions, g);
                }
            }
            if !VectorBuiltinGlobalPtrAllocator::empty(&raw const functions) {
                return ast_builder::id(
                    Self::tree(this),
                    (**Random::pick_ref::<*const BuiltinGlobal>(r, &raw mut functions)).name,
                ) as *mut Expression;
            }
        }
        if Random::chance(r, Tunable::call(CALLABLE_CLASS_CHANCE.p())) {
            let id = Self::variable(this, JsType::Class);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        Self::function_value(this, (*(*this).ctx).depth.wrapping_add(1), std::ptr::null_mut::<VectorJsType>())
    }
}

pub static OBJECT_LIKE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_like_variable_chance() {
    Tunable::construct(OBJECT_LIKE_VARIABLE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.object_like.variable_chance".as_ptr(), __size: 35, _of: std::marker::PhantomData }, 0.75, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an object-like operand is a visible variable rather than a builtin or a fresh literal".as_ptr(), __size: 102, _of: std::marker::PhantomData });
}

pub static OBJECT_LIKE_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_like_builtin_chance() {
    Tunable::construct(
        OBJECT_LIKE_BUILTIN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object_like.builtin_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-like operand is a builtin namespace or constructor object".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Something with properties: an object-ish variable or a literal.
    pub unsafe fn object_like(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(OBJECT_LIKE_VARIABLE_CHANCE.p())) {
            let type_ = *(OBJECT_TYPES.p() as *const JsType)
                .add(Random::index(r, size_of::<[JsType; 12]>() / size_of::<JsType>()));
            let id = Self::variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
            let id = Self::variable(this, JsType::Object);
            if !id.is_null() {
                return id as *mut Expression;
            }
            if Random::coin(r) {
                let id = Self::variable(this, JsType::Unknown);
                if !id.is_null() {
                    return id as *mut Expression;
                }
            }
        }
        if Random::chance(r, Tunable::call(OBJECT_LIKE_BUILTIN_CHANCE.p())) {
            // A builtin namespace or constructor object.
            let g = Random::pick::<BuiltinGlobal>(r, Environment::globals(Self::env(this)));
            if matches!((*g).type_, JsType::Object) || (*g).constructible {
                return Self::global_path(this, (*g).name);
            }
        }
        if Random::coin(r) {
            return Self::object_literal(this, 1);
        }
        Self::array_literal(this, 1)
    }
}

pub static OBJECT_TYPES: rt::Const<[JsType; 12]> = rt::Const::new([
    JsType::Object,
    JsType::Array,
    JsType::Function,
    JsType::Map,
    JsType::Set,
    JsType::TypedArray,
    JsType::Class,
    JsType::RegExp,
    JsType::Date,
    JsType::Error,
    JsType::Promise,
    JsType::String,
]);

pub static TARGET_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_target_variable_chance() {
    Tunable::construct(
        TARGET_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.target.variable_chance".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an assignment target is a mutable visible variable rather than a property"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROPERTY_NAME_MEMBER_POOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_name_member_pool_chance() {
    Tunable::construct(PROPERTY_NAME_MEMBER_POOL_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.property_name.member_pool_chance".as_ptr(), __size: 40, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a property name comes from the small pool of member names that classes and object literals use".as_ptr(), __size: 111, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// An assignment target: a mutable variable or a member of an object.
    pub unsafe fn target(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(TARGET_VARIABLE_CHANCE.p())) {
            let id = Self::mutable_variable(this, JsType::Unknown);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        let object = Self::object_like(this);
        if (*object).base.is::<{ ObjectExpression::KIND as u8 }>()
            || (*object).base.is::<{ ArrayExpression::KIND as u8 }>()
        {
            // `[1,2].x = 3` is legal but pointless; prefer a variable if any.
            let id = Self::mutable_variable(this, JsType::Unknown);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        Self::property(this, object)
    }

    pub unsafe fn property_name(this: *mut Self) -> basic_string_view<i8, CharTraitsI8> {
        if Random::chance(Self::rng(this), Tunable::call(PROPERTY_NAME_MEMBER_POOL_CHANCE.p())) {
            return random_member_property_name(Self::rng(this));
        }
        *Random::pick::<basic_string_view<i8, CharTraitsI8>>(
            Self::rng(this),
            Environment::property_names(Self::env(this)),
        )
    }

    /// `object.name` or `object[expr]` depending on the name.
    pub unsafe fn property_with_name(
        this: *mut Self,
        object: *mut Expression,
        name: basic_string_view<i8, CharTraitsI8>,
    ) -> *mut Expression {
        if is_identifier_name(name) {
            return member(Self::tree(this), object, name) as *mut Expression;
        }
        if name.starts_with_str_2(c"Symbol.".as_ptr()) {
            return index(
                Self::tree(this),
                object,
                member(
                    Self::tree(this),
                    id(
                        Self::tree(this),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Symbol".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    name.substr_i8(7, usize::MAX),
                ) as *mut Expression,
            ) as *mut Expression;
        }
        // Numeric or otherwise non-identifier key.
        let mut numeric = !name.empty();
        for c in rt::values(name.begin().__i, name.end().__i) {
            if !((c >= b'0' as i8 && c <= b'9' as i8) || c as u8 == b'.' || c as u8 == b'-') {
                numeric = false;
            }
        }
        if numeric {
            let value: f64 = {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(t.p(), name, rt::zeroed!(allocator<i8>));
                strtod(<basic_string<i8>>::c_str(t.live()), std::ptr::null_mut::<*mut i8>())
            };
            return index(Self::tree(this), object, num(Self::tree(this), value) as *mut Expression) as *mut Expression;
        }
        index(Self::tree(this), object, str_(Self::tree(this), name) as *mut Expression) as *mut Expression
    }
}

pub static PROPERTY_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_computed_chance() {
    Tunable::construct(
        PROPERTY_COMPUTED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.property.computed_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a property access is computed with a variable or expression key".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROPERTY_TYPED_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_typed_name_chance() {
    Tunable::construct(
        PROPERTY_TYPED_NAME_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.property.typed_name_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a property access on a value of known type uses one of that type's properties"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROPERTY_KNOWN_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_known_key_chance() {
    Tunable::construct(PROPERTY_KNOWN_KEY_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.property.known_key_chance".as_ptr(), __size: 33, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a property access on a variable with known keys (literal keys, class members, earlier stores) uses one".as_ptr(), __size: 119, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// random name
    pub unsafe fn property(this: *mut Self, object: *mut Expression) -> *mut Expression {
        let r = Self::rng(this);
        // A key that the program gave the value: the access finds a property.
        // Fuzzilli: PropertyRetrievalGenerator, CodeGen/CodeGenerators.swift:1932.
        if Random::chance(r, Tunable::call(PROPERTY_KNOWN_KEY_CHANCE.p())) {
            let mut key = random_known_key((*this).ctx, object, false);
            if optional::<KnownKey>::to_bool_2(&raw const key) {
                return Self::property_with_name(this, object, (*optional::<KnownKey>::arrow_mut(&raw mut key)).name);
            }
        }
        if Random::chance(r, Tunable::call(PROPERTY_COMPUTED_CHANCE.p())) {
            // Computed access with a variable or expression key.
            let mut key = Self::variable(this, if Random::coin(r) { JsType::Number } else { JsType::String });
            if !key.is_null() {
                return index(Self::tree(this), object, key as *mut Expression) as *mut Expression;
            }
            return index(Self::tree(this), object, Self::key(this)) as *mut Expression;
        }
        // Type-directed property names when we know the type.
        let mut type_ = Builder::guess_type(object);
        if (*object).base.is::<{ Identifier::KIND as u8 }>() {
            for v in rt::each(
                VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
                VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
            ) {
                if eq((*v).name, (*Node::cast::<Identifier>(object as *mut Node)).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::for_type(Self::env(this), type_);
        if !bt.is_null() {
            if !VectorStringViewAllocator::empty(&raw const (*bt).properties)
                && Random::chance(r, Tunable::call(PROPERTY_TYPED_NAME_CHANCE.p()))
            {
                return Self::property_with_name(
                    this,
                    object,
                    *Random::pick::<basic_string_view<i8, CharTraitsI8>>(r, &raw const (*bt).properties),
                );
            }
        }
        Self::property_with_name(this, object, Self::property_name(this))
    }

    /// Random key expression for computed access: string, number, symbol.
    pub unsafe fn key(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        match Random::index(r, 6) {
            0 | 1 => Self::integer(this),
            2 => str_(Self::tree(this), Self::property_name(this)) as *mut Expression,
            3 => Self::string(this),
            4 => member(
                Self::tree(this),
                id(
                    Self::tree(this),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"iterator".as_ptr(),
                            c"toPrimitive".as_ptr(),
                            c"hasInstance".as_ptr(),
                            c"species".as_ptr(),
                            c"toStringTag".as_ptr(),
                            c"asyncIterator".as_ptr(),
                            c"isConcatSpreadable".as_ptr(),
                        ] as *const [*const i8; 7] as *const *const i8,
                        __size: 7,
                    },
                )),
            ) as *mut Expression,
            _ => Self::number(this),
        }
    }
}

pub static ARGUMENTS_ARITY_VIOLATION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_arity_violation_chance() {
    Tunable::construct(
        ARGUMENTS_ARITY_VIOLATION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.arguments.arity_violation_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that a builtin call ignores the builtin's arity and passes a random number of arguments"
                    .as_ptr(),
            __size: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENTS_ARITY_VIOLATION_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_arity_violation_max_args() {
    Tunable::construct(
        ARGUMENTS_ARITY_VIOLATION_MAX_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.arguments.arity_violation_max_args".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments an arity-violating builtin call passes".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENTS_CALLBACK_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_callback_arrow_chance() {
    Tunable::construct(ARGUMENTS_CALLBACK_ARROW_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.arguments.callback_arrow_chance".as_ptr(), __size: 39, _of: std::marker::PhantomData }, 0.8, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a function-typed argument is a fresh short arrow rather than an existing function value".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub static ARGUMENTS_CALLBACK_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_callback_max_params() {
    Tunable::construct(
        ARGUMENTS_CALLBACK_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.arguments.callback_max_params".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters a callback arrow argument declares".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENTS_CALLBACK_THIS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_callback_this_chance() {
    Tunable::construct(ARGUMENTS_CALLBACK_THIS_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.arguments.callback_this_chance".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a function-typed argument is a new function expression that reads a property of this (the thisArg of forEach, map and the other iterating methods binds it)".as_ptr(), __size: 172, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// Arguments for a builtin function (respecting its arity and hints).
    pub unsafe fn arguments(ret: *mut VectorExpressionPtrAllocator, this: *mut Self, function: *const BuiltinFunction) {
        let r = Self::rng(this);
        if !(*function).params.empty() && !Random::chance(r, Tunable::call(ARGUMENTS_ARITY_VIOLATION_CHANCE.p())) {
            // The model knows every parameter (codegen_typed.cc).
            Self::arguments_for_arg_spec(ret, this, (*function).params, 1);
            return;
        }
        let mut n = Random::range(r, (*function).min_args as isize, (*function).max_args as isize) as i32;
        if Random::chance(r, Tunable::call(ARGUMENTS_ARITY_VIOLATION_CHANCE.p())) {
            n = Random::range(r, 0, Tunable::as_int(ARGUMENTS_ARITY_VIOLATION_MAX_ARGS.p()) as isize) as i32; // arity violations
        }
        *ret = VectorExpressionPtrAllocator::new();
        let _args = rt::guard(ret);
        for i in 0..n {
            let hint: JsType = if i < 3 {
                *(&raw const (*function).args as *const JsType).offset(i as isize)
            } else {
                JsType::Unknown
            };
            if matches!(hint, JsType::Function) && Random::chance(r, Tunable::call(ARGUMENTS_CALLBACK_THIS_CHANCE.p()))
            {
                // A function, not an arrow: its `this` is the receiver of the call.
                let np = Random::range(r, 0, Tunable::as_int(ARGUMENTS_CALLBACK_MAX_PARAMS.p()) as isize) as i32;
                rt::object!(nested = GenContext::nested((*this).ctx, true, false, false, false));
                rt::object!(
                    VectorExpressionPtrAllocator,
                    params = Self::parameters(
                        this,
                        nested,
                        np,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"e".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        },
                        std::ptr::null_mut::<VectorStringViewAllocator>(),
                        std::ptr::null_mut::<VectorJsType>()
                    )
                );
                let mut inner = Self::new(nested);
                let callback: *mut FunctionExpression = {
                    rt::temp!(t, VectorStringViewAllocator);
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_3, VectorStatementPtrAllocator);
                    ast_builder::function(
                        Self::tree(this),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            *t.p() = VectorStringViewAllocator::new();
                            t.live()
                        },
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_2 = [return_(
                                            Self::tree(this),
                                            Self::property(&raw mut inner, this_(Self::tree(this)) as *mut Expression),
                                        ) as *mut Statement];
                                        &raw const t_2
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                        false,
                        false,
                    )
                };
                VectorExpressionPtrAllocator::assign_move(&raw mut (*callback).base_function_data.params, params);
                VectorExpressionPtrAllocator::push_back_move_move(ret, callback as *mut Expression);
                continue;
            }
            if matches!(hint, JsType::Function) && Random::chance(r, Tunable::call(ARGUMENTS_CALLBACK_ARROW_CHANCE.p()))
            {
                // Callbacks: prefer short arrows over existing functions.
                let np = Random::range(r, 0, Tunable::as_int(ARGUMENTS_CALLBACK_MAX_PARAMS.p()) as isize) as i32;
                rt::object!(nested = GenContext::nested((*this).ctx, true, true, false, false));
                rt::object!(
                    VectorExpressionPtrAllocator,
                    params = Self::parameters(
                        this,
                        nested,
                        np,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"e".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        },
                        std::ptr::null_mut::<VectorStringViewAllocator>(),
                        std::ptr::null_mut::<VectorJsType>()
                    )
                );
                let mut inner = Self::new(nested);
                let callback = arrow_expr(
                    Self::tree(this),
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    Self::expression(&raw mut inner, 2),
                    false,
                );
                VectorExpressionPtrAllocator::assign_move(&raw mut (*callback).base_function_data.params, params);
                VectorExpressionPtrAllocator::push_back_move_move(ret, callback as *mut Expression);
                continue;
            }
            VectorExpressionPtrAllocator::push_back_move_move(ret, Self::value(this, hint, 1));
        }
        core::mem::forget(_args);
    }

    pub unsafe fn arguments_i32(ret: *mut VectorExpressionPtrAllocator, this: *mut Self, min_args: i32, max_args: i32) {
        let n = Random::range(Self::rng(this), min_args as isize, max_args as isize) as i32;
        *ret = VectorExpressionPtrAllocator::new();
        let _args = rt::guard(ret);
        if n > 0 {
            VectorExpressionPtrAllocator::reserve(ret, n as usize);
        }
        for _ in 0..n {
            VectorExpressionPtrAllocator::push_back_move_move(ret, Self::value(this, JsType::Unknown, 1));
        }
        core::mem::forget(_args);
    }

    /// Builtin calls.
    /// Math.max(..) etc.
    pub unsafe fn builtin_call(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return Self::leaf(this, JsType::Unknown);
        }
        let r = Self::rng(this);
        rt::scoped!(VectorBuiltinGlobalPtrAllocator, candidates = VectorBuiltinGlobalPtrAllocator::new());
        let range = Environment::globals(Self::env(this));
        for g in rt::each(
            VectorBuiltinGlobalAllocator::begin_const(range).__i,
            VectorBuiltinGlobalAllocator::end_const(range).__i,
        ) {
            if !VectorBuiltinFunction::empty(&raw const (*g).static_methods)
                || (matches!((*g).type_, JsType::Function) && !(*g).constructible)
            {
                VectorBuiltinGlobalPtrAllocator::push_back_move_move(&raw mut candidates, g);
            }
        }
        if VectorBuiltinGlobalPtrAllocator::empty(&raw const candidates) {
            return Self::literal(this, JsType::Unknown);
        }
        let g = *Random::pick_ref::<*const BuiltinGlobal>(r, &raw mut candidates);
        if VectorBuiltinFunction::empty(&raw const (*g).static_methods)
            || (matches!((*g).type_, JsType::Function) && !(*g).constructible && Random::coin(r))
        {
            let mut f = BuiltinFunction {
                name: (*g).name,
                min_args: (*g).min_args,
                max_args: (*g).max_args,
                result: (*g).instance_type,
                args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            f.params = (*g).params;
            return {
                rt::temp!(t, VectorExpressionPtrAllocator);
                call(Self::tree(this), Self::global_path(this, (*g).name), {
                    Self::arguments(t.p(), this, &raw const f);
                    t.live()
                }) as *mut Expression
            };
        }
        let m = Random::pick::<BuiltinFunction>(r, &raw const (*g).static_methods);
        {
            rt::temp!(t, VectorExpressionPtrAllocator);
            Self::call_method(this, Self::global_path(this, (*g).name), (*m).name, {
                Self::arguments(t.p(), this, m);
                t.live()
            }) as *mut Expression
        }
    }
}

pub static METHOD_CALL_GENERIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_generic_chance() {
    Tunable::construct(METHOD_CALL_GENERIC_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.method_call.generic_chance".as_ptr(), __size: 34, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a method call on a value of known type uses a generic Object method instead of one of the type's methods".as_ptr(), __size: 121, _of: std::marker::PhantomData });
}

pub static METHOD_CALL_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_computed_chance() {
    Tunable::construct(METHOD_CALL_COMPUTED_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.method_call.computed_chance".as_ptr(), __size: 35, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a method call reads the method with a computed key (o[\"m\"](...)) rather than with a dot".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub static METHOD_CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_spread_chance() {
    Tunable::construct(
        METHOD_CALL_SPREAD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.method_call.spread_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a method call appends a spread of an array to its arguments".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// `object.name(args)`. Sometimes the callee is `object["name"]`, and
    /// sometimes the call appends a spread of an array to the arguments.
    pub unsafe fn call_method(
        this: *mut Self,
        object: *mut Expression,
        name: basic_string_view<i8, CharTraitsI8>,
        args: *mut VectorExpressionPtrAllocator,
    ) -> *mut CallExpression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(METHOD_CALL_SPREAD_CHANCE.p())) {
            // Any iterable: a value of another type can throw.
            VectorExpressionPtrAllocator::push_back_move_move(
                args,
                spread(Self::tree(this), any_iterable(this)) as *mut Expression,
            );
        }
        let callee: *mut Expression = if Random::chance(r, Tunable::call(METHOD_CALL_COMPUTED_CHANCE.p())) {
            index(Self::tree(this), object, str_(Self::tree(this), name) as *mut Expression) as *mut Expression
        } else {
            member(Self::tree(this), object, name) as *mut Expression
        };
        call(Self::tree(this), callee, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0)
    }
}

pub static METHOD_CALL_KNOWN_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_known_method_chance() {
    Tunable::construct(METHOD_CALL_KNOWN_METHOD_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.method_call.known_method_chance".as_ptr(), __size: 39, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a method call on a variable with known methods (class or literal methods) calls one of them".as_ptr(), __size: 108, _of: std::marker::PhantomData });
}

impl CodeGen {
    pub unsafe fn method_call(this: *mut Self, object: *mut Expression, mut type_: JsType) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return call_method(
                Self::tree(this),
                object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"valueOf".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression;
        }
        let r = Self::rng(this);
        // A method that the program gave the value, with one argument for each of
        // its parameters. Fuzzilli: MethodCallGenerator, CodeGenerators.swift:2262.
        if Random::chance(r, Tunable::call(METHOD_CALL_KNOWN_METHOD_CHANCE.p())) {
            let mut method = random_known_key((*this).ctx, object, true);
            if optional::<KnownKey>::to_bool_2(&raw const method) {
                rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
                let mut i: i32 = 0;
                while i < (*optional::<KnownKey>::arrow_mut(&raw mut method)).arity {
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut args,
                        Self::value(this, JsType::Unknown, 1),
                    );
                    i += 1;
                }
                return call(
                    Self::tree(this),
                    Self::property_with_name(this, object, (*optional::<KnownKey>::arrow_mut(&raw mut method)).name),
                    &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
                ) as *mut Expression;
            }
        }
        if matches!(type_, JsType::Unknown) && (*object).base.is::<{ Identifier::KIND as u8 }>() {
            for v in rt::each(
                VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
                VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
            ) {
                if eq((*v).name, (*Node::cast::<Identifier>(object as *mut Node)).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::for_type(Self::env(this), type_);
        if bt.is_null()
            || VectorBuiltinFunction::empty(&raw const (*bt).methods)
            || Random::chance(r, Tunable::call(METHOD_CALL_GENERIC_CHANCE.p()))
        {
            // Generic object methods, or a guess.
            let m = (METHOD_CALL_GENERIC.p() as *const BuiltinFunction)
                .add(Random::index(r, size_of::<[BuiltinFunction; 6]>() / size_of::<BuiltinFunction>()));
            return {
                rt::temp!(t, VectorExpressionPtrAllocator);
                Self::call_method(this, object, (*m).name, {
                    Self::arguments(t.p(), this, m);
                    t.live()
                }) as *mut Expression
            };
        }
        let m = Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods);
        {
            rt::temp!(t, VectorExpressionPtrAllocator);
            Self::call_method(this, object, (*m).name, {
                Self::arguments(t.p(), this, m);
                t.live()
            }) as *mut Expression
        }
    }
}

/// Generic object methods, or a guess.
pub static METHOD_CALL_GENERIC: rt::Const<[BuiltinFunction; 6]> = rt::Const::new([
    BuiltinFunction {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"toString".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        min_args: 0,
        max_args: 0,
        result: JsType::String,
        args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec> {
            __data: std::ptr::null::<ArgSpec>(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"valueOf".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        min_args: 0,
        max_args: 0,
        result: JsType::Unknown,
        args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec> {
            __data: std::ptr::null::<ArgSpec>(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hasOwnProperty".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        min_args: 1,
        max_args: 1,
        result: JsType::Boolean,
        args: [JsType::String, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec> {
            __data: std::ptr::null::<ArgSpec>(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isPrototypeOf".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        min_args: 1,
        max_args: 1,
        result: JsType::Boolean,
        args: [JsType::Object, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec> {
            __data: std::ptr::null::<ArgSpec>(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"propertyIsEnumerable".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        min_args: 1,
        max_args: 1,
        result: JsType::Boolean,
        args: [JsType::String, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec> {
            __data: std::ptr::null::<ArgSpec>(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"toLocaleString".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        min_args: 0,
        max_args: 0,
        result: JsType::String,
        args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec> {
            __data: std::ptr::null::<ArgSpec>(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
    },
]);

pub static CONSTRUCT_MAX_USER_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_max_user_args() {
    Tunable::construct(
        CONSTRUCT_MAX_USER_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.construct.max_user_args".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments passed when constructing a visible user-defined class or function".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCT_TYPED_ARRAY_SIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_typed_array_size_chance() {
    Tunable::construct(CONSTRUCT_TYPED_ARRAY_SIZE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.construct.typed_array_size_chance".as_ptr(), __size: 41, _of: std::marker::PhantomData }, 0.7, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a typed array or ArrayBuffer is constructed from a size rather than from a buffer or array".as_ptr(), __size: 107, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// new X(..)
    pub unsafe fn construct(this: *mut Self, type_: JsType) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return {
                rt::temp!(t, VectorExpressionPtrAllocator);
                (if matches!(type_, JsType::Unknown) {
                    make(
                        Self::tree(this),
                        ast_builder::id(
                            Self::tree(this),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Object".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            *t.p() = VectorExpressionPtrAllocator::new();
                            t.live()
                        },
                    )
                } else {
                    std::ptr::null_mut::<NewExpression>()
                }) as *mut Expression
            };
        }
        let r = Self::rng(this);
        rt::scoped!(VectorBuiltinGlobalPtrAllocator, candidates = VectorBuiltinGlobalPtrAllocator::new());
        if matches!(type_, JsType::Unknown) {
            let range = Environment::globals(Self::env(this));
            for g in rt::each(
                VectorBuiltinGlobalAllocator::begin_const(range).__i,
                VectorBuiltinGlobalAllocator::end_const(range).__i,
            ) {
                if (*g).constructible {
                    VectorBuiltinGlobalPtrAllocator::push_back_move_move(&raw mut candidates, g);
                }
            }
        } else {
            {
                rt::temp!(t, VectorBuiltinGlobalPtrAllocator);
                Environment::constructors_of(t.p(), Self::env(this), type_);
                VectorBuiltinGlobalPtrAllocator::assign_move(&raw mut candidates, t.live());
            }
        }
        if VectorBuiltinGlobalPtrAllocator::empty(&raw const candidates) {
            if matches!(type_, JsType::Unknown | JsType::Object | JsType::Class) {
                let id = Self::variable(this, JsType::Class);
                if !id.is_null() {
                    return {
                        rt::temp!(t, VectorExpressionPtrAllocator);
                        make(Self::tree(this), id as *mut Expression, {
                            Self::arguments_i32(t.p(), this, 0, Tunable::as_int(CONSTRUCT_MAX_USER_ARGS.p()));
                            t.live()
                        }) as *mut Expression
                    };
                }
                let id = Self::variable(this, JsType::Function);
                if !id.is_null() {
                    return {
                        rt::temp!(t, VectorExpressionPtrAllocator);
                        make(Self::tree(this), id as *mut Expression, {
                            Self::arguments_i32(t.p(), this, 0, Tunable::as_int(CONSTRUCT_MAX_USER_ARGS.p()));
                            t.live()
                        }) as *mut Expression
                    };
                }
            }
            return std::ptr::null_mut::<Expression>();
        }
        let g = *Random::pick_ref::<*const BuiltinGlobal>(r, &raw mut candidates);
        let mut f = BuiltinFunction {
            name: (*g).name,
            min_args: (*g).min_args,
            max_args: (*g).max_args,
            result: (*g).instance_type,
            args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
            params: span::<ArgSpec, *const ArgSpec>::new(),
        };
        f.params = (*g).params;
        // Typed arrays and ArrayBuffers take sizes; promises take executors.
        if matches!((*g).instance_type, JsType::TypedArray | JsType::ArrayBuffer) {
            if Random::chance(r, Tunable::call(CONSTRUCT_TYPED_ARRAY_SIZE_CHANCE.p())) {
                return {
                    let mut t = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    make(Self::tree(this), ast_builder::id(Self::tree(this), (*g).name) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [Self::integer(this)];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    }) as *mut Expression
                };
            }
            let id = Self::variable(this, JsType::ArrayBuffer);
            if !id.is_null() {
                return {
                    let mut t = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    make(Self::tree(this), ast_builder::id(Self::tree(this), (*g).name) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [id as *mut Expression];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    }) as *mut Expression
                };
            }
            return {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                make(Self::tree(this), ast_builder::id(Self::tree(this), (*g).name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [Self::array_literal(this, 1)];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_2.live()
                }) as *mut Expression
            };
        }
        if matches!((*g).instance_type, JsType::Promise) {
            rt::object!(
                params = VectorStringViewAllocator::construct_from_initializer_list(InitializerListStringView {
                    __begin: &[
                        Builder::fresh_name(
                            (*(*this).ctx).builder,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"resolve".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData
                            }
                        ),
                        Builder::fresh_name(
                            (*(*this).ctx).builder,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"reject".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData
                            }
                        )
                    ] as *const [basic_string_view<i8, CharTraitsI8>; 2]
                        as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 2
                })
            );
            rt::local!(body, VectorStatementPtrAllocator);
            {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    body,
                    initializer_list::<*mut Statement> {
                        __begin: &[Self::stmt(
                            this,
                            call(
                                Self::tree(this),
                                ast_builder::id(
                                    Self::tree(this),
                                    *VectorStringViewAllocator::index(params, Random::index(r, 2)),
                                ) as *mut Expression,
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t = [Self::value(this, JsType::Unknown, 1)];
                                                &raw const t
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ) as *mut Expression,
                        )] as *const [*mut Statement; 1] as *const *mut Statement,
                        __size: 1,
                    },
                );
            }
            let _body = rt::guard(body);
            return {
                rt::temp!(t, VectorStringViewAllocator);
                rt::temp!(t_2, VectorStatementPtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                make(Self::tree(this), ast_builder::id(Self::tree(this), (*g).name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_3 = [arrow(
                                    Self::tree(this),
                                    {
                                        VectorStringViewAllocator::construct_copy(t.p(), params);
                                        t.live()
                                    },
                                    {
                                        *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                                        t_2.live()
                                    },
                                    false,
                                ) as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_4.live()
                }) as *mut Expression
            };
        }
        if matches!((*g).instance_type, JsType::Function)
            && eq(
                (*g).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Function".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            )
        {
            return {
                let mut t = rt::room!([*mut Expression; 2]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                make(Self::tree(this), ast_builder::id(Self::tree(this), (*g).name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [
                                    str_(
                                        Self::tree(this),
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"a".as_ptr(),
                                            __size: 1,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                    str_(
                                        Self::tree(this),
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"return a".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                ];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_2.live()
                }) as *mut Expression
            };
        }
        if eq(
            (*g).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Proxy".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            return {
                let mut t = rt::room!([*mut Expression; 2]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                make(Self::tree(this), ast_builder::id(Self::tree(this), (*g).name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [Self::object_like(this), Self::object_literal(this, 1)];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_2.live()
                }) as *mut Expression
            };
        }
        {
            rt::temp!(t, VectorExpressionPtrAllocator);
            make(Self::tree(this), Self::global_path(this, (*g).name), {
                Self::arguments(t.p(), this, &raw const f);
                t.live()
            }) as *mut Expression
        }
    }

    // --- operators
    // -------------------------------------------------------------------

    /// Operator tables.
    pub unsafe fn random_arithmetic_op(r: *mut Random) -> BinaryOp {
        *(RANDOM_ARITHMETIC_OP_OPS.p() as *const BinaryOp)
            .add(Random::index(r, size_of::<[BinaryOp; 12]>() / size_of::<BinaryOp>()))
    }
}

pub static RANDOM_ARITHMETIC_OP_OPS: rt::Const<[BinaryOp; 12]> = rt::Const::new([
    BinaryOp::Add,
    BinaryOp::Sub,
    BinaryOp::Mul,
    BinaryOp::Div,
    BinaryOp::Mod,
    BinaryOp::Exp,
    BinaryOp::BitOr,
    BinaryOp::BitXor,
    BinaryOp::BitAnd,
    BinaryOp::ShiftLeft,
    BinaryOp::ShiftRight,
    BinaryOp::ShiftRightLogical,
]);

impl CodeGen {
    pub unsafe fn random_comparison_op(r: *mut Random) -> BinaryOp {
        *(RANDOM_COMPARISON_OP_OPS.p() as *const BinaryOp)
            .add(Random::index(r, size_of::<[BinaryOp; 8]>() / size_of::<BinaryOp>()))
    }
}

pub static RANDOM_COMPARISON_OP_OPS: rt::Const<[BinaryOp; 8]> = rt::Const::new([
    BinaryOp::Eq,
    BinaryOp::NotEq,
    BinaryOp::StrictEq,
    BinaryOp::StrictNotEq,
    BinaryOp::LessThan,
    BinaryOp::LessThanEq,
    BinaryOp::GreaterThan,
    BinaryOp::GreaterThanEq,
]);

pub static BINARY_ARITHMETIC_OP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_binary_arithmetic_op_chance() {
    Tunable::construct(
        BINARY_ARITHMETIC_OP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.binary.arithmetic_op_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a random binary operator is arithmetic rather than a comparison".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn random_binary_op(r: *mut Random) -> BinaryOp {
        if Random::chance(r, Tunable::call(BINARY_ARITHMETIC_OP_CHANCE.p())) {
            Self::random_arithmetic_op(r)
        } else {
            Self::random_comparison_op(r)
        }
    }

    pub unsafe fn random_unary_op(r: *mut Random) -> UnaryOp {
        *(RANDOM_UNARY_OP_OPS.p() as *const UnaryOp)
            .add(Random::index(r, size_of::<[UnaryOp; 6]>() / size_of::<UnaryOp>()))
    }
}

pub static RANDOM_UNARY_OP_OPS: rt::Const<[UnaryOp; 6]> =
    rt::Const::new([UnaryOp::Minus, UnaryOp::Plus, UnaryOp::Not, UnaryOp::BitNot, UnaryOp::Typeof, UnaryOp::Void]);

impl CodeGen {
    pub unsafe fn random_compound_assign_op(r: *mut Random) -> AssignOp {
        *(RANDOM_COMPOUND_ASSIGN_OP_OPS.p() as *const AssignOp)
            .add(Random::index(r, size_of::<[AssignOp; 15]>() / size_of::<AssignOp>()))
    }
}

pub static RANDOM_COMPOUND_ASSIGN_OP_OPS: rt::Const<[AssignOp; 15]> = rt::Const::new([
    AssignOp::AddAssign,
    AssignOp::SubAssign,
    AssignOp::MulAssign,
    AssignOp::DivAssign,
    AssignOp::ModAssign,
    AssignOp::ExpAssign,
    AssignOp::ShiftLeftAssign,
    AssignOp::ShiftRightAssign,
    AssignOp::ShiftRightLogicalAssign,
    AssignOp::BitOrAssign,
    AssignOp::BitXorAssign,
    AssignOp::BitAndAssign,
    AssignOp::OrAssign,
    AssignOp::AndAssign,
    AssignOp::NullishAssign,
]);

impl CodeGen {
    pub unsafe fn random_logical_op(r: *mut Random) -> LogicalOp {
        Random::pick_initializer_list::<LogicalOp>(
            r,
            initializer_list::<LogicalOp> {
                __begin: &[LogicalOp::And, LogicalOp::Or, LogicalOp::Nullish] as *const [LogicalOp; 3]
                    as *const LogicalOp,
                __size: 3,
            },
        )
    }
}

pub static BINARY_BIGINT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_binary_bigint_chance() {
    Tunable::construct(
        BINARY_BIGINT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.binary.bigint_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a binary arithmetic operation is on BigInts".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BINARY_MIXED_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_binary_mixed_type_chance() {
    Tunable::construct(
        BINARY_MIXED_TYPE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.binary.mixed_type_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a binary arithmetic operation takes operands of arbitrary type".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Operators.
    pub unsafe fn binary_operation(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        let mut op = Self::random_arithmetic_op(r);
        let mut type_: JsType =
            if Random::chance(r, Tunable::call(BINARY_BIGINT_CHANCE.p())) { JsType::BigInt } else { JsType::Number };
        if Random::chance(r, Tunable::call(BINARY_MIXED_TYPE_CHANCE.p())) {
            type_ = JsType::Unknown; // mixed-type arithmetic
        }
        let left = Self::value(this, type_, depth);
        let right = Self::value(this, type_, depth);
        // `-a ** b` is a syntax error; the printer parenthesizes unary operands,
        // but avoid the pattern anyway.
        if matches!(op, BinaryOp::Exp) && (*left).base.is::<{ UnaryExpression::KIND as u8 }>() {
            op = BinaryOp::Mul;
        }
        binary(Self::tree(this), op, left, right) as *mut Expression
    }

    pub unsafe fn comparison(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        let type_: JsType = if Random::coin(r) { JsType::Number } else { JsType::Unknown };
        let left = Self::value(this, type_, depth);
        let right = Self::value(this, type_, depth);
        binary(Self::tree(this), Self::random_comparison_op(r), left, right) as *mut Expression
    }
}

pub static UNARY_DELETE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unary_delete_chance() {
    Tunable::construct(
        UNARY_DELETE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.unary.delete_chance".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a unary operation is a property delete".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static UNARY_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unary_update_chance() {
    Tunable::construct(
        UNARY_UPDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.unary.update_chance".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a unary operation is ++ or -- on a mutable number variable".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn unary_operation(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        let op = Self::random_unary_op(r);
        if Random::chance(r, Tunable::call(UNARY_DELETE_CHANCE.p())) {
            // delete obj.prop
            return unary(Self::tree(this), UnaryOp::Delete, Self::property(this, Self::object_like(this)))
                as *mut Expression;
        }
        if Random::chance(r, Tunable::call(UNARY_UPDATE_CHANCE.p())) {
            let id = Self::mutable_variable(this, JsType::Number);
            if !id.is_null() {
                return update(
                    Self::tree(this),
                    if Random::coin(r) { UpdateOp::Increment } else { UpdateOp::Decrement },
                    Random::coin(r),
                    id as *mut Expression,
                ) as *mut Expression;
            }
        }
        let type_: JsType = if matches!(op, UnaryOp::Not) { JsType::Unknown } else { JsType::Number };
        unary(Self::tree(this), op, Self::value(this, type_, depth)) as *mut Expression
    }

    /// A call of a method that returns a boolean, on a visible variable of a
    /// type that has such methods (s.startsWith(x), re.test(s)), or nullptr.
    pub unsafe fn boolean_method_call(this: *mut Self) -> *mut Expression {
        rt::scoped!(VectorBooleanMethodCallCandidate, candidates = VectorBooleanMethodCallCandidate::new());
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            let bt = Environment::for_type(Self::env(this), (*v).type_);
            if bt.is_null()
                || eq(
                    (*v).name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"arguments".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                continue;
            }
            for m in rt::each(
                VectorBuiltinFunction::begin_const(&raw const (*bt).methods).__i,
                VectorBuiltinFunction::end_const(&raw const (*bt).methods).__i,
            ) {
                if matches!((*m).result, JsType::Boolean) {
                    VectorBooleanMethodCallCandidate::push_back_move_move_2(
                        &raw mut candidates,
                        &mut BooleanMethodCallCandidate { variable: (*v).name, method: m },
                    );
                }
            }
        }
        if VectorBooleanMethodCallCandidate::empty(&raw const candidates) {
            return std::ptr::null_mut::<Expression>();
        }
        let c = Random::pick_ref::<BooleanMethodCallCandidate>(Self::rng(this), &raw mut candidates)
            as *const BooleanMethodCallCandidate;
        {
            rt::temp!(t, VectorExpressionPtrAllocator);
            call_method(
                Self::tree(this),
                id(Self::tree(this), (*c).variable) as *mut Expression,
                (*(*c).method).name,
                {
                    Self::arguments(t.p(), this, (*c).method);
                    t.live()
                },
            ) as *mut Expression
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BooleanMethodCallCandidate {
    pub variable: basic_string_view<i8, CharTraitsI8>,
    pub method: *const BuiltinFunction,
}

pub static CONDITION_METHOD_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_condition_method_call_chance() {
    Tunable::construct(CONDITION_METHOD_CALL_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.condition.method_call_chance".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a condition is a call of a method that returns a boolean (s.startsWith(x), re.test(s), m.has(k))".as_ptr(), __size: 113, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// boolean-ish expression
    pub unsafe fn condition(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        if Random::chance(r, Tunable::call(CONDITION_METHOD_CALL_CHANCE.p())) {
            let call = Self::boolean_method_call(this);
            if !call.is_null() {
                return call;
            }
        }
        match Random::index(r, 6) {
            0 | 1 => Self::comparison(this, depth),
            2 => {
                let id = Self::variable(this, JsType::Boolean);
                if !id.is_null() {
                    return id as *mut Expression;
                }
                Self::comparison(this, depth)
            }
            3 => unary(Self::tree(this), UnaryOp::Not, Self::value(this, JsType::Unknown, depth)) as *mut Expression,
            4 => {
                let object = Self::object_like(this);
                binary(
                    Self::tree(this),
                    BinaryOp::In,
                    str_(Self::tree(this), Self::property_name(this)) as *mut Expression,
                    object,
                ) as *mut Expression
            }
            _ => Self::value(this, JsType::Unknown, depth),
        }
    }

    // --- statements
    // ------------------------------------------------------------------

    /// `let name; try { name = init; } catch (e) {}` registering the new
    /// variable: for calls whose signature is unknown (discovered APIs,
    /// methods applied to foreign receivers), where an exception would
    /// otherwise end the program. `name` is undefined if `init` threw.
    pub unsafe fn declare_guarded(
        ret: *mut VectorStatementPtrAllocator,
        this: *mut Self,
        init: *mut Expression,
        type_: JsType,
        prefix: basic_string_view<i8, CharTraitsI8>,
    ) {
        let name = Builder::fresh_name((*(*this).ctx).builder, prefix);
        *ret = VectorStatementPtrAllocator::new();
        let _out = rt::guard(ret);
        VectorStatementPtrAllocator::push_back_move_move(
            ret,
            let_(Self::tree(this), name, std::ptr::null_mut::<Expression>()) as *mut Statement,
        );
        {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                ret,
                try_(
                    Self::tree(this),
                    {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t = [expr_stmt(
                                        Self::tree(this),
                                        assign(
                                            Self::tree(this),
                                            id(Self::tree(this), name) as *mut Expression,
                                            init,
                                            AssignOp::Assign,
                                        ) as *mut Expression,
                                    ) as *mut Statement];
                                    &raw const t
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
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
                ) as *mut Statement,
            );
        }
        GenContext::declare((*this).ctx, name, type_, false);
        record_declared_keys((*this).ctx, name, init);
        core::mem::forget(_out);
    }

    /// Declare() or declare_guarded() with the given probability of guarding.
    pub unsafe fn declare_maybe_guarded(
        this: *mut Self,
        out: *mut VectorStatementPtrAllocator,
        init: *mut Expression,
        type_: JsType,
        prefix: basic_string_view<i8, CharTraitsI8>,
        guard_probability: f64,
    ) {
        if Random::chance(Self::rng(this), guard_probability) {
            {
                rt::object!(VectorStatementPtrAllocator, range = Self::declare_guarded(this, init, type_, prefix));
                for s in rt::values(
                    VectorStatementPtrAllocator::begin(range).__i,
                    VectorStatementPtrAllocator::end(range).__i,
                ) {
                    VectorStatementPtrAllocator::push_back(out, s);
                }
            }
        } else {
            VectorStatementPtrAllocator::push_back_move_move(out, Self::declare(this, init, type_, prefix));
        }
    }
}

pub static DECLARE_SHARED_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_declare_shared_name_chance() {
    Tunable::construct(DECLARE_SHARED_NAME_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.declare.shared_name_chance".as_ptr(), __size: 34, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a let or const declaration takes a name of a small shared pool (shadowing) if that is valid at its position".as_ptr(), __size: 124, _of: std::marker::PhantomData });
}

pub static DECLARE_IMPLICIT_GLOBAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_declare_implicit_global_chance() {
    Tunable::construct(DECLARE_IMPLICIT_GLOBAL_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.declare.implicit_global_chance".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 0.4, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a var statement with a shared name in sloppy code is an assignment to an undeclared name (a new global)".as_ptr(), __size: 120, _of: std::marker::PhantomData });
}

impl CodeGen {
    // --- statements ------------------------------------------------------------

    /// `let/const/var name = init;` registering the new variable.
    pub unsafe fn declare(
        this: *mut Self,
        init: *mut Expression,
        type_: JsType,
        prefix: basic_string_view<i8, CharTraitsI8>,
    ) -> *mut Statement {
        let r = Self::rng(this);
        let mut name = Builder::fresh_name((*(*this).ctx).builder, prefix);
        let mut kind = VariableKind::Let;
        match Random::index(r, 10) {
            0 | 1 => {
                kind = VariableKind::Const;
            }
            2 => {
                kind = VariableKind::Var;
            }
            _ => {}
        }
        // Shadowing with a shared name. Only lexical declarations: callers cast
        // the result to a VariableDeclaration, and some turn `const` into `let`.
        if !matches!(kind, VariableKind::Var) && Random::chance(r, Tunable::call(DECLARE_SHARED_NAME_CHANCE.p())) {
            let shared = Self::shared_name(this, kind, init);
            if !shared.empty() {
                name = shared;
            }
        }
        GenContext::declare((*this).ctx, name, type_, matches!(kind, VariableKind::Const));
        record_declared_keys((*this).ctx, name, init);
        declare(Self::tree(this), kind, name, init) as *mut Statement
    }

    /// `var/let/const x = init;` with a name x of a small shared pool, or in
    /// sloppy code `x = init;` for a new global (Fuzzilli's
    /// NamedVariableGenerator). Registers x. nullptr if no such statement is
    /// valid here.
    pub unsafe fn shared_name_statement(this: *mut Self, init: *mut Expression, type_: JsType) -> *mut Statement {
        let r = Self::rng(this);
        let mut kind = VariableKind::Var;
        match Random::index(r, 4) {
            0 => {
                kind = VariableKind::Let;
            }
            1 => {
                kind = VariableKind::Const;
            }
            _ => {}
        }
        if (*(*this).ctx).depth > 0 && matches!(kind, VariableKind::Var) {
            kind = if Random::coin(r) { VariableKind::Let } else { VariableKind::Const };
        }
        let name = Self::shared_name(this, kind, init);
        if name.empty() {
            return std::ptr::null_mut::<Statement>();
        }
        if matches!(kind, VariableKind::Var)
            && !(*(*this).ctx).syntax.strict
            && Random::chance(r, Tunable::call(DECLARE_IMPLICIT_GLOBAL_CHANCE.p()))
            && Self::implicit_global_allowed(this, name)
        {
            // `x = init;` in sloppy code: x becomes a property of the global object.
            GenContext::declare((*this).ctx, name, type_, false);
            return expr_stmt(
                Self::tree(this),
                assign(Self::tree(this), id(Self::tree(this), name) as *mut Expression, init, AssignOp::Assign)
                    as *mut Expression,
            ) as *mut Statement;
        }
        GenContext::declare((*this).ctx, name, type_, matches!(kind, VariableKind::Const));
        declare(Self::tree(this), kind, name, init) as *mut Statement
    }
}

/// The shared names of Declare(), after Fuzzilli's small pool of custom
/// identifier names (NamedVariableGenerator, CodeGenerators.swift:1650).
pub static SHARED_NAMES: rt::Const<[*const i8; 6]> =
    rt::Const::new([c"a".as_ptr(), c"b".as_ptr(), c"c".as_ptr(), c"d".as_ptr(), c"e".as_ptr(), c"f".as_ptr()]);

/// True if `node` contains an identifier named `name`.
pub unsafe fn mentions(node: *const Node, mut name: basic_string_view<i8, CharTraitsI8>) -> bool {
    let mut found = false;
    walk::<MentionsClosure, MentionsClosure>(
        node as *mut Node,
        &mut MentionsClosure { name: &raw mut name, found: &raw mut found },
    );
    found
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MentionsClosure {
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
    pub found: *mut bool,
}

impl MentionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        if !id.is_null() && eq((*id).name, *(*this).name) {
            *(*this).found = true;
        }
        !*(*this).found
    }
}

impl Call_2 for MentionsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { MentionsClosure::call(this, n) }
}

impl CodeGen {
    /// True if no variable of this mutation and no statement of this block
    /// uses `name`. With `hoists` (a `var`), the statements of the tree block
    /// count even inside nested generated code.
    pub unsafe fn name_is_free_here(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>, hoists: bool) -> bool {
        if (*(*this).ctx).body_used || (hoists && (*(*this).ctx).depth > 0) {
            return false;
        }
        // A variable of this mutation: it can be in the same block. In a nested
        // block, an outer variable can be used before or after body().
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            if eq((*v).name, name) && ((*(*this).ctx).depth > 0 || (*v).binding.is_null()) {
                return false;
            }
        }
        // Earlier statements of this block in this mutation.
        if !(*(*this).ctx).out.is_null() {
            let mut begin = VectorStatementPtrAllocator::begin((*(*this).ctx).out);
            let end = VectorStatementPtrAllocator::end((*(*this).ctx).out);
            while !eq_wrap_iter::<*mut Statement>(begin, end) {
                let s = *begin.deref() as *const Statement;
                if mentions(s as *const Node, name) {
                    return false;
                }
                __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
            }
        }
        if !BuilderSlot::valid(&raw const (*(*this).ctx).slot) || ((*(*this).ctx).depth > 0 && !hoists) {
            // A block that this mutation makes: the tree has nothing in it.
            return true;
        }
        // The statements of the tree block, before and after the slot: a new
        // binding would capture their references.
        let mut begin = VectorStatementPtrAllocator::begin((*(*this).ctx).slot.list);
        let end = VectorStatementPtrAllocator::end((*(*this).ctx).slot.list);
        while !eq_wrap_iter::<*mut Statement>(begin, end) {
            let s = *begin.deref() as *const Statement;
            if mentions(s as *const Node, name) {
                return false;
            }
            __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
        }
        true
    }

    /// Shared names of Declare(). This function returns a name of the shared
    /// pool for a declaration of `kind` with `init` at this position. It
    /// returns an empty name if such a declaration can be a syntax_error. It
    /// also does so if the declaration can put a reference into a TDZ.
    pub unsafe fn shared_name(
        this: *mut Self,
        kind: VariableKind,
        init: *const Expression,
    ) -> basic_string_view<i8, CharTraitsI8> {
        let name = basic_string_view::<i8, CharTraitsI8>::from_s(
            *(SHARED_NAMES.p() as *const *const i8)
                .add(Random::index(Self::rng(this), size_of::<[*const i8; 6]>() / size_of::<*const i8>())),
        );
        let hoists = matches!(kind, VariableKind::Var);
        // The case clauses of a switch share one scope. But each clause has a
        // context of its own, so a sibling clause can declare the name too.
        if (*(*this).ctx).syntax.in_switch
            || mentions(init as *const Node, name)
            || !Self::name_is_free_here(this, name, hoists)
        {
            return basic_string_view::new();
        }
        if !BuilderSlot::valid(&raw const (*(*this).ctx).slot) {
            return name;
        }
        // The tree scopes from the slot. `let x` and `const x` are SyntaxErrors
        // if the scope of the slot declares x (a parameter too). `var x` is a
        // syntax_error if a block between the slot and the var scope declares x.
        // It is also a syntax_error if the var scope has a lexical binding x.
        let analysis = Builder::scopes((*(*this).ctx).builder);
        let here = ScopeAnalysis::scope_of(analysis, (*(*this).ctx).slot.owner) as *const Scope;
        if !hoists
            && (*(*this).ctx).depth == 0
            && !here.is_null()
            && !(*here).parent.is_null()
            && (matches!((*here).kind, ScopeKind::FunctionBody) || matches!((*(*here).parent).kind, ScopeKind::Catch))
            && raw_hash_set::<FlatHashMapPolicyBinding>::contains::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeBinding,
                PairStringViewBasicStringViewConstBinding,
                FlatHashMapPolicyBase,
                StringHash,
            >(&raw const (*(*here).parent).by_name.base.base, &raw const name)
        {
            // `function f(x = 1) { let x; }` and `catch (x) { let x; }`.
            return basic_string_view::new();
        }
        let mut scope = here;
        while !scope.is_null() {
            let it = raw_hash_set::<FlatHashMapPolicyBinding>::find_const::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeBinding,
                PairStringViewBasicStringViewConstBinding,
                FlatHashMapPolicyBase,
                StringHash,
            >(&raw const (*scope).by_name.base.base, &raw const name);
            if ne_const_iterator_2::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                &raw const it,
                &raw_hash_set::<FlatHashMapPolicyBinding>::end_const::<MapSlotTypeBinding>(
                    &raw const (*scope).by_name.base.base,
                ),
            ) {
                if !hoists {
                    return if scope == here && (*(*this).ctx).depth == 0 {
                        basic_string_view::<i8, CharTraitsI8>::new()
                    } else {
                        name
                    };
                }
                let b = (*raw_hash_set_const_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(
                    &raw const it,
                ))
                .second as *const Binding;
                let var_like = matches!((*b).kind, BindingKind::Var | BindingKind::Parameter | BindingKind::Function);
                return if Scope::is_var_scope(scope) && var_like {
                    name
                } else {
                    basic_string_view::<i8, CharTraitsI8>::new()
                };
            }
            if !hoists || Scope::is_var_scope(scope) {
                break;
            }
            scope = (*scope).parent;
        }
        name
    }

    /// True if `x = v;` with this name creates a global property: no binding
    /// of the name is in scope, and no scope is dynamic.
    pub unsafe fn implicit_global_allowed(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        // No binding of this name can be in scope. The assignment must create a
        // property of the global object. It must not store to a constant or into
        // the TDZ of a lexical binding.
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            if eq((*v).name, name) {
                return false;
            }
        }
        if !BuilderSlot::valid(&raw const (*(*this).ctx).slot) {
            return true;
        }
        let analysis = Builder::scopes((*(*this).ctx).builder);
        let mut scope = ScopeAnalysis::scope_of(analysis, (*(*this).ctx).slot.owner) as *const Scope;
        while !scope.is_null() {
            if raw_hash_set::<FlatHashMapPolicyBinding>::contains::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeBinding,
                PairStringViewBasicStringViewConstBinding,
                FlatHashMapPolicyBase,
                StringHash,
            >(&raw const (*scope).by_name.base.base, &raw const name)
                || Scope::is_dynamic(scope)
            {
                return false;
            }
            scope = (*scope).parent;
        }
        true
    }

    /// Statements for a nested body (function/loop), via the generator set.
    pub unsafe fn body(ret: *mut VectorStatementPtrAllocator, this: *mut Self, nested: *mut GenContext, count: i32) {
        *ret = VectorStatementPtrAllocator::new();
        let _body = rt::guard(ret);
        if (*nested).depth > (*nested).max_depth {
            core::mem::forget(_body);
            return;
        }
        (*nested).out = ret;
        GeneratorSet::generate((*(*this).ctx).generators, nested, count, ret);
        (*nested).out = std::ptr::null_mut::<VectorStatementPtrAllocator>();
        (*nested).body_used = true;
        core::mem::forget(_body);
    }
}

pub static CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_spread_chance() {
    Tunable::construct(
        CALL_SPREAD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.call.spread_chance".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a call appends a spread of a visible array variable to its arguments".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CALL_TYPED_ARGUMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_typed_argument_chance() {
    Tunable::construct(
        CALL_TYPED_ARGUMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.call.typed_argument_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the argument for a typed parameter has the type of the parameter".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Arguments for parameters of the given types: most arguments have the
    /// type of their parameter, the others have any type.
    pub unsafe fn arguments_for(ret: *mut VectorExpressionPtrAllocator, this: *mut Self, types: *const VectorJsType) {
        let r = Self::rng(this);
        *ret = VectorExpressionPtrAllocator::new();
        let _args = rt::guard(ret);
        VectorExpressionPtrAllocator::reserve(ret, VectorJsType::size(types));
        for type_ in rt::values(VectorJsType::begin_const(types).__i, VectorJsType::end_const(types).__i) {
            if !matches!(type_, JsType::Unknown) && Random::chance(r, Tunable::call(CALL_TYPED_ARGUMENT_CHANCE.p())) {
                // A visible variable of the type first: it gives the same value (and
                // the same map) to each call.
                let id = Self::variable(this, type_);
                VectorExpressionPtrAllocator::push_back_move_move(
                    ret,
                    if !id.is_null() { id as *mut Expression } else { Self::value(this, type_, 1) },
                );
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(ret, Self::value(this, JsType::Unknown, 1));
            }
        }
        core::mem::forget(_args);
    }

    /// A call of `callee` with random arguments. If `callee` names a function
    /// with known parameter types (Builder::info_of), the arguments follow them.
    pub unsafe fn call_with_arguments(this: *mut Self, callee: *mut Expression, max_args: i32) -> *mut CallExpression {
        let mut info: *const BindingInfo = std::ptr::null::<BindingInfo>();
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(callee as *mut Node);
        if !id.is_null() {
            info = Builder::info_of((*(*this).ctx).builder, (*id).name);
        }
        let mut args = rt::room!(VectorExpressionPtrAllocator);
        if !info.is_null() && !VectorJsType::empty(&raw const (*info).parameters) {
            Self::arguments_for(&raw mut args, this, &raw const (*info).parameters);
        } else {
            Self::arguments_i32(&raw mut args, this, 0, max_args);
        }
        let _args = rt::guard(&raw mut args);
        if Random::chance(Self::rng(this), Tunable::call(CALL_SPREAD_CHANCE.p())) {
            let id = Self::variable(this, JsType::Array);
            if !id.is_null() {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut args,
                    spread(Self::tree(this), id as *mut Expression) as *mut Expression,
                );
            }
        }
        call(Self::tree(this), callee, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0)
    }
}
