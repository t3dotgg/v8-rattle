// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen.cc, experimental/redline/generators/codegen.h

use crate::experimental::redline::copies::lib::__algorithm::reverse::reverse___wrap_iter_Variable_ptr;
use crate::experimental::redline::core_::ast_builder::{
    Array, Arrow, ArrowExpr, Assign, BigInt, Binary, Bool, Call, CallMethod, Cond, Declare, ExprStmt, Function, Id,
    Index, Let, Logical, Member, New, Null, Num, Object, Prop, Prop_Expression_ptr, RegExp, Rest, Return, Spread, Str,
    This, Try, Unary, Undefined, Update, WithDefault,
};
use crate::experimental::redline::core_::builder::{
    BindingInfo, Builder, Builder_Context, Builder_Slot, JsType, KnownKey, Variable, js_type,
};
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, BuiltinGlobal, Environment};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, AssignOp, BinaryOp, CallExpression, Expression, FunctionExpression, Identifier, LogicalOp,
    NewExpression, Node, NumericLiteral, ObjectExpression, Statement, StringLiteral, UnaryExpression, UnaryOp,
    VariableKind, assign_op, binary_op, fast_Walk_Node_ptr_Lambda_ref_752_8550d, logical_op, unary_op, update_op,
    variable_kind,
};
use crate::experimental::redline::fast::scope::{Binding, Scope, ScopeAnalysis, binding_kind, scope_kind};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{GenContext, GeneratorSet};
use crate::experimental::redline::generators::members::{
    LiteralKey, LiteralMemberSettings, LiteralMethod, LiteralPrototype, RandomKnownKey, RandomMemberPropertyName,
    RecordDeclaredKeys,
};
use crate::experimental::redline::generators::shapes_generators::AnyIterable;
use crate::experimental::redline::generators::values_generators::MaybeSpecialValue;
use crate::imports::strtod;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_string_view_string_view;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77,
    vector_BuiltinFunction, vector_BuiltinGlobal, vector_Candidate, vector_JsType, vector_Variable,
    vector_const_BuiltinGlobal_ptr, vector_const_Variable_ptr, vector_string_view,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_string_view_Binding_ptr;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_string_view_Binding_ptr;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_const_iterator_3b3d9,
};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_isize, to_string_usize};

pub unsafe fn IsIdentifierStart(c: i8) -> bool {
    (c >= b'a' as i8 && c <= b'z' as i8) || (c >= b'A' as i8 && c <= b'Z' as i8) || c as u8 == b'_' || c as u8 == b'$'
}

pub unsafe fn IsIdentifierPart(c: i8) -> bool { IsIdentifierStart(c) || (c >= b'0' as i8 && c <= b'9' as i8) }

/// Types for which a literal can be synthesized directly.
pub unsafe fn RandomLiteralType(rng: *mut Random) -> JsType {
    *(RandomLiteralType_kTypes.p() as *const JsType)
        .add(Random::Index(rng, size_of::<[JsType; 11]>() / size_of::<JsType>()))
}

pub static RandomLiteralType_kTypes: rt::Const<[JsType; 11]> = rt::Const::new([
    js_type::kNumber,
    js_type::kNumber,
    js_type::kNumber,
    js_type::kString,
    js_type::kString,
    js_type::kBoolean,
    js_type::kBigInt,
    js_type::kRegExp,
    js_type::kNullish,
    js_type::kArray,
    js_type::kObject,
]);

/// True for names usable as `obj.name` without quoting.
pub unsafe fn IsIdentifierName(name: basic_string_view<i8, char_traits_i8>) -> bool {
    if name.empty() || !IsIdentifierStart(*name.op_index(0)) {
        return false;
    }
    for c in rt::values(name.begin().__i_, name.end().__i_) {
        if !IsIdentifierPart(c) {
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
    pub unsafe fn Nested(
        ret: *mut Self,
        this: *const Self,
        is_function: bool,
        is_arrow: bool,
        is_async: bool,
        is_generator: bool,
    ) {
        Self::ctor_Builder_ref(ret, (*this).builder, (*this).generators, (*this).env);
        let _nested = rt::guard(ret);
        (*ret).slot = (*this).slot;
        Builder_Context::redline_op_assign_Context_ref_87b0e(&raw mut (*ret).syntax, &raw const (*this).syntax);
        vector_Variable::__Cr_op_assign_T_863ff::<33>(&raw mut (*ret).visible, &raw const (*this).visible);
        (*ret).depth = (*this).depth.wrapping_add(1);
        (*ret).max_depth = (*this).max_depth;
        (*ret).expr_depth = (*this).expr_depth;
        (*ret).out = std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>();
        if is_function {
            (*ret).syntax.in_function = true;
            (*ret).syntax.in_async = is_async;
            (*ret).syntax.in_generator = is_generator;
            (*ret).syntax.in_loop = false;
            (*ret).syntax.in_switch = false;
            vector_string_view::__Cr_clear_b473f(&raw mut (*ret).syntax.labels);
            vector_string_view::__Cr_clear_b473f(&raw mut (*ret).syntax.loop_labels);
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
    pub unsafe fn Inner(ret: *mut Self, this: *const Self, in_loop: bool, in_switch: bool) {
        Self::ctor_Builder_ref(ret, (*this).builder, (*this).generators, (*this).env);
        let _inner = rt::guard(ret);
        (*ret).slot = (*this).slot;
        Builder_Context::redline_op_assign_Context_ref_87b0e(&raw mut (*ret).syntax, &raw const (*this).syntax);
        vector_Variable::__Cr_op_assign_T_863ff::<33>(&raw mut (*ret).visible, &raw const (*this).visible);
        (*ret).depth = (*this).depth.wrapping_add(1);
        (*ret).max_depth = (*this).max_depth;
        (*ret).expr_depth = (*this).expr_depth;
        (*ret).out = std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>();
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

pub static kLiteralSmallIntMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralSmallIntMax() {
    Tunable::ctor(
        kLiteralSmallIntMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.small_int_max".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of a small random integer literal (0..max)".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralMediumIntMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMediumIntMin() {
    Tunable::ctor(
        kLiteralMediumIntMin.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.medium_int_min".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        -5.0,
        -1024.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"smallest value of a medium random integer literal".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralMediumIntMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMediumIntMax() {
    Tunable::ctor(
        kLiteralMediumIntMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.medium_int_max".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        1e02,
        -1024.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of a medium random integer literal".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralLargeIntMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralLargeIntMax() {
    Tunable::ctor(
        kLiteralLargeIntMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.large_int_max".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        (1i32 << 16) as f64,
        0.0,
        (1i32 << 30) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of a large random integer literal (0..max)".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// small or interesting integer
    pub unsafe fn Integer(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        match Random::Index(r, 4) {
            0 => Num(Self::tree(this), Random::Range(r, 0, Tunable::AsInt(kLiteralSmallIntMax.p()) as isize) as f64)
                as *mut Expression,
            1 => Num(
                Self::tree(this),
                Random::Range(
                    r,
                    Tunable::AsInt(kLiteralMediumIntMin.p()) as isize,
                    Tunable::AsInt(kLiteralMediumIntMax.p()) as isize,
                ) as f64,
            ) as *mut Expression,
            2 => {
                let mut v = *Random::Pick::<f64>(r, Environment::numbers(Self::env(this)));
                if v != v || v != rt::f64_to_isize(v) as f64 {
                    v = 1.0;
                }
                Num(Self::tree(this), v) as *mut Expression
            }
            _ => Num(Self::tree(this), Random::Range(r, 0, Tunable::AsInt(kLiteralLargeIntMax.p()) as isize) as f64)
                as *mut Expression,
        }
    }
}

pub static kLiteralFractionMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFractionMin() {
    Tunable::ctor(
        kLiteralFractionMin.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.fraction_min".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        -1e03,
        -1048576.0,
        1048576.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"smallest numerator of a random fractional number literal (numerator / 8)".as_ptr(),
            __size_: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralFractionMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFractionMax() {
    Tunable::ctor(
        kLiteralFractionMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.fraction_max".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        1e03,
        -1048576.0,
        1048576.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest numerator of a random fractional number literal (numerator / 8)".as_ptr(),
            __size_: 71,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn Number(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        match Random::Index(r, 5) {
            0 | 1 => Self::Integer(this),
            2 => {
                Num(Self::tree(this), *Random::Pick::<f64>(r, Environment::numbers(Self::env(this)))) as *mut Expression
            }
            3 => Num(Self::tree(this), Random::Double(r) * 10.0 - 5.0) as *mut Expression,
            _ => Num(
                Self::tree(this),
                Random::Range(
                    r,
                    Tunable::AsInt(kLiteralFractionMin.p()) as isize,
                    Tunable::AsInt(kLiteralFractionMax.p()) as isize,
                ) as f64
                    / 8.0,
            ) as *mut Expression,
        }
    }
}

pub static kLiteralRandomStringChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralRandomStringChance() {
    Tunable::ctor(
        kLiteralRandomStringChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.random_string_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a string literal is a short random ASCII string instead of a corpus string"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralRandomStringMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralRandomStringMaxLength() {
    Tunable::ctor(
        kLiteralRandomStringMaxLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.random_string_max_length".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        6.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most characters in a random ASCII string literal".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralPropertyNameStringChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralPropertyNameStringChance() {
    Tunable::ctor(
        kLiteralPropertyNameStringChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.property_name_string_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a string literal is a property name (useful for computed access)".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn String_(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kLiteralRandomStringChance.p())) {
            // Short random ASCII string.
            rt::local!(s, basic_string<i8>);
            <basic_string<i8>>::ctor(s);
            let _s = rt::guard(s);
            let n = Random::Range(r, 0, Tunable::AsInt(kLiteralRandomStringMaxLength.p()) as isize) as i32;
            for _ in 0..n {
                <basic_string<i8>>::push_back(s, (b'a' as usize).wrapping_add(Random::Index(r, 26)) as i8);
            }
            return Str(Self::tree(this), <basic_string<i8>>::to_string_view(s)) as *mut Expression;
        }
        if Random::Chance(r, Tunable::call(kLiteralPropertyNameStringChance.p())) {
            // Property name as string (useful for computed access).
            return Str(Self::tree(this), Self::PropertyName(this)) as *mut Expression;
        }
        Str(
            Self::tree(this),
            *Random::Pick::<basic_string_view<i8, char_traits_i8>>(r, Environment::strings(Self::env(this))),
        ) as *mut Expression
    }

    pub unsafe fn Boolean(this: *mut Self) -> *mut Expression {
        Bool(Self::tree(this), Random::Coin(Self::rng(this))) as *mut Expression
    }
}

pub static kLiteralBigintTableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralBigintTableChance() {
    Tunable::ctor(
        kLiteralBigintTableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.bigint_table_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a BigInt literal comes from the table of interesting values instead of being random"
                    .as_ptr(),
            __size_: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLiteralRandomBigintMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralRandomBigintMax() {
    Tunable::ctor(
        kLiteralRandomBigintMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.literal.random_bigint_max".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        1e06,
        0.0,
        (1i32 << 30) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest random BigInt literal (0..max)".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn BigInt(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kLiteralBigintTableChance.p())) {
            return BigInt(
                Self::tree(this),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                    *(CodeGen_BigInt_kBig.p() as *const *const i8)
                        .add(Random::Index(r, size_of::<[*const i8; 10]>() / size_of::<*const i8>())),
                ),
            ) as *mut Expression;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            BigInt(
                Self::tree(this),
                <basic_string<i8>>::to_string_view({
                    to_string_isize(t_1.p(), Random::Range(r, 0, Tunable::AsInt(kLiteralRandomBigintMax.p()) as isize));
                    t_1.live()
                }),
            ) as *mut Expression
        }
    }
}

pub static CodeGen_BigInt_kBig: rt::Const<[*const i8; 10]> = rt::Const::new([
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

pub static kRegExpGeneratedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpGeneratedChance() {
    Tunable::ctor(kRegExpGeneratedChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.regexp.generated_chance".as_ptr(), __size_: 31, _of: std::marker::PhantomData }, 0.75, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a regexp literal gets a generated pattern rather than one of the environment's fixed ones".as_ptr(), __size_: 106, _of: std::marker::PhantomData });
}

pub static kRegExpMaxTerms: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpMaxTerms() {
    Tunable::ctor(
        kRegExpMaxTerms.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.regexp.max_terms".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most terms in one alternative of a pattern".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRegExpMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpMaxDepth() {
    Tunable::ctor(
        kRegExpMaxDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.regexp.max_depth".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"deepest group nesting in a pattern".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRegExpFlagChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpFlagChance() {
    Tunable::ctor(
        kRegExpFlagChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.regexp.flag_chance".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of each of the flags d, g, i, m, s, y and of one unicode flag (u or v)".as_ptr(),
            __size_: 82,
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
    pub r_: *mut Random,
    pub unicode_: bool,
    pub sets_: bool,
    pub groups_: i32,
    pub names_: i32,
}

impl RegExpPatternBuilder {
    #[inline]
    pub unsafe fn new(r: *mut Random, unicode: bool, sets: bool) -> Self {
        Self { r_: r, unicode_: unicode, sets_: sets, groups_: 0, names_: 0 }
    }

    #[inline]
    pub unsafe fn Build(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::ctor(ret);
        let _out = rt::guard(ret);
        Self::Disjunction(this, 0, ret);
        core::mem::forget(_out);
    }

    #[inline]
    pub unsafe fn Disjunction(this: *mut Self, depth: i32, out: *mut basic_string<i8>) {
        let alternatives: i32 =
            if Random::Chance((*this).r_, 0.25) { 2i32.wrapping_add(Random::Index((*this).r_, 2) as i32) } else { 1 };
        for i in 0..alternatives {
            if i > 0 {
                <basic_string<i8>>::op_add_assign(out, b'|' as i8);
            }
            let terms: i32 =
                1i32.wrapping_add(Random::Index((*this).r_, Tunable::AsInt(kRegExpMaxTerms.p()) as usize) as i32);
            for _ in 0..terms {
                Self::Term(this, depth, out);
            }
        }
    }

    #[inline]
    pub unsafe fn Term(this: *mut Self, depth: i32, out: *mut basic_string<i8>) {
        let nest = depth < Tunable::AsInt(kRegExpMaxDepth.p());
        match Random::Index((*this).r_, if nest { 9i32 } else { 6i32 } as usize) {
            0 | 1 => {
                Self::Atom(this, out);
                Self::Quantifier(this, out);
            }
            2 => {
                Self::Class(this, out);
                Self::Quantifier(this, out);
            }
            3 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    out,
                    Random::Pick_87::<*const i8>(
                        (*this).r_,
                        initializer_list::<*const i8> {
                            __begin_: &[c"^".as_ptr(), c"$".as_ptr(), c"\\b".as_ptr(), c"\\B".as_ptr()]
                                as *const [*const i8; 4] as *const *const i8,
                            __size_: 4,
                        },
                    ),
                );
            }
            4 => {
                Self::Backreference(this, out);
            }
            5 => {
                <basic_string<i8>>::op_add_assign(out, b'.' as i8);
                Self::Quantifier(this, out);
            }
            6 => {
                Self::Group(this, depth, out);
                Self::Quantifier(this, out);
            }
            7 => {
                // Never quantified: an error for lookbehinds, and for all
                // lookarounds in unicode mode.
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    out,
                    Random::Pick_87::<*const i8>(
                        (*this).r_,
                        initializer_list::<*const i8> {
                            __begin_: &[c"(?=".as_ptr(), c"(?!".as_ptr(), c"(?<=".as_ptr(), c"(?<!".as_ptr()]
                                as *const [*const i8; 4] as *const *const i8,
                            __size_: 4,
                        },
                    ),
                );
                Self::Disjunction(this, depth.wrapping_add(1), out);
                <basic_string<i8>>::op_add_assign(out, b')' as i8);
            }
            _ => {
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    out,
                    Random::Pick_87::<*const i8>(
                        (*this).r_,
                        initializer_list::<*const i8> {
                            __begin_: &[
                                c"(?i:".as_ptr(),
                                c"(?m:".as_ptr(),
                                c"(?s:".as_ptr(),
                                c"(?-i:".as_ptr(),
                                c"(?i-s:".as_ptr(),
                                c"(?ms:".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size_: 6,
                        },
                    ),
                );
                Self::Disjunction(this, depth.wrapping_add(1), out);
                <basic_string<i8>>::op_add_assign(out, b')' as i8);
                Self::Quantifier(this, out);
            }
        }
    }

    #[inline]
    pub unsafe fn Atom(this: *mut Self, out: *mut basic_string<i8>) {
        match Random::Index((*this).r_, 4) {
            0 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    out,
                    Random::Pick_87::<*const i8>(
                        (*this).r_,
                        initializer_list::<*const i8> {
                            __begin_: &[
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
                            __size_: 13,
                        },
                    ),
                );
            }
            1 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    out,
                    Random::Pick_87::<*const i8>(
                        (*this).r_,
                        initializer_list::<*const i8> {
                            __begin_: &[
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
                            __size_: 11,
                        },
                    ),
                );
            }
            2 => {
                let mut t_1 = rt::room!([*const i8; 4]);
                let mut t_2 = rt::room!([*const i8; 3]);
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    out,
                    if (*this).unicode_ {
                        Random::Pick_87::<*const i8>(
                            (*this).r_,
                            initializer_list::<*const i8> {
                                __begin_: {
                                    t_1 = [
                                        c"\\u{1F600}".as_ptr(),
                                        c"\\u0041".as_ptr(),
                                        c"\\x7f".as_ptr(),
                                        c"\\cJ".as_ptr(),
                                    ];
                                    &raw const t_1
                                } as *const *const i8,
                                __size_: 4,
                            },
                        )
                    } else {
                        Random::Pick_87::<*const i8>(
                            (*this).r_,
                            initializer_list::<*const i8> {
                                __begin_: {
                                    t_2 = [c"\\u0041".as_ptr(), c"\\x7f".as_ptr(), c"\\cJ".as_ptr()];
                                    &raw const t_2
                                } as *const *const i8,
                                __size_: 3,
                            },
                        )
                    },
                );
            }
            _ => {
                if (*this).unicode_ {
                    <basic_string<i8>>::op_add_assign_i8_ptr(
                        out,
                        Random::Pick_87::<*const i8>(
                            (*this).r_,
                            initializer_list::<*const i8> {
                                __begin_: &[
                                    c"\\p{L}".as_ptr(),
                                    c"\\P{L}".as_ptr(),
                                    c"\\p{Lu}".as_ptr(),
                                    c"\\p{Nd}".as_ptr(),
                                    c"\\p{Script=Greek}".as_ptr(),
                                    c"\\p{ASCII}".as_ptr(),
                                ] as *const [*const i8; 6]
                                    as *const *const i8,
                                __size_: 6,
                            },
                        ),
                    );
                } else {
                    <basic_string<i8>>::op_add_assign_i8_ptr(
                        out,
                        Random::Pick_87::<*const i8>(
                            (*this).r_,
                            initializer_list::<*const i8> {
                                __begin_: &[c"ab".as_ptr(), c"foo".as_ptr(), c"\\d\\d".as_ptr(), c"xyz".as_ptr()]
                                    as *const [*const i8; 4]
                                    as *const *const i8,
                                __size_: 4,
                            },
                        ),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Class(this: *mut Self, out: *mut basic_string<i8>) {
        if (*this).sets_ && Random::Chance((*this).r_, 0.4) {
            <basic_string<i8>>::op_add_assign_i8_ptr(
                out,
                Random::Pick_87::<*const i8>(
                    (*this).r_,
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"[\\p{L}--[a-z]]".as_ptr(),
                            c"[[a-z]&&[a-f]]".as_ptr(),
                            c"[\\q{abc|d}]".as_ptr(),
                            c"[\\p{ASCII}--\\p{L}]".as_ptr(),
                            c"[[0-9][a-c]]".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size_: 5,
                    },
                ),
            );
            return;
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(
            out,
            Random::Pick_87::<*const i8>(
                (*this).r_,
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"[a-z]".as_ptr(),
                        c"[^a-z]".as_ptr(),
                        c"[0-9a-f]".as_ptr(),
                        c"[\\d]".as_ptr(),
                        c"[\\s\\S]".as_ptr(),
                        c"[A-Z_]".as_ptr(),
                        c"[^\\w]".as_ptr(),
                        c"[xyz]".as_ptr(),
                    ] as *const [*const i8; 8] as *const *const i8,
                    __size_: 8,
                },
            ),
        );
    }

    #[inline]
    pub unsafe fn Group(this: *mut Self, depth: i32, out: *mut basic_string<i8>) {
        match Random::Index((*this).r_, 3) {
            0 => {
                <basic_string<i8>>::op_add_assign(out, b'(' as i8);
                (*this).groups_ = (*this).groups_.wrapping_add(1);
            }
            1 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(out, c"(?:".as_ptr());
            }
            _ => {
                (*this).names_ = (*this).names_.wrapping_add(1);
                (*this).groups_ = (*this).groups_.wrapping_add(1);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"(?<g".as_ptr(), {
                                to_string_i32(t_3.p(), (*this).names_);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        c">".as_ptr(),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(out, t_1.live());
                }
            }
        }
        Self::Disjunction(this, depth.wrapping_add(1), out);
        <basic_string<i8>>::op_add_assign(out, b')' as i8);
    }

    #[inline]
    pub unsafe fn Backreference(this: *mut Self, out: *mut basic_string<i8>) {
        if (*this).names_ > 0 && Random::Coin((*this).r_) {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"\\k<g".as_ptr(), {
                            to_string_usize(
                                t_3.p(),
                                1usize.wrapping_add(Random::Index((*this).r_, (*this).names_ as usize)),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    c">".as_ptr(),
                );
                <basic_string<i8>>::op_add_assign_string_ref(out, t_1.live());
            }
        } else if (*this).groups_ > 0 {
            // In a group, so that a following digit does not extend the number.
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_4.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"(?:\\".as_ptr(), {
                            to_string_usize(
                                t_6.p(),
                                1usize.wrapping_add(Random::Index((*this).r_, (*this).groups_ as usize)),
                            );
                            t_6.live()
                        });
                        t_5.live()
                    },
                    c")".as_ptr(),
                );
                <basic_string<i8>>::op_add_assign_string_ref(out, t_4.live());
            }
        } else {
            Self::Atom(this, out);
        }
    }

    #[inline]
    pub unsafe fn Quantifier(this: *mut Self, out: *mut basic_string<i8>) {
        if !Random::Chance((*this).r_, 0.4) {
            return;
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(
            out,
            Random::Pick_87::<*const i8>(
                (*this).r_,
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"*".as_ptr(),
                        c"+".as_ptr(),
                        c"?".as_ptr(),
                        c"{2}".as_ptr(),
                        c"{1,3}".as_ptr(),
                        c"{0,}".as_ptr(),
                    ] as *const [*const i8; 6] as *const *const i8,
                    __size_: 6,
                },
            ),
        );
        if Random::Chance((*this).r_, 0.3) {
            <basic_string<i8>>::op_add_assign(out, b'?' as i8);
        }
    }
}

impl CodeGen {
    pub unsafe fn RegExp(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if !Random::Chance(r, Tunable::call(kRegExpGeneratedChance.p())) {
            let re = Random::Pick::<pair_string_view_string_view>(r, Environment::regexps(Self::env(this)));
            return RegExp(Self::tree(this), (*re).first, (*re).second) as *mut Expression;
        }
        rt::local!(flags, basic_string<i8>);
        <basic_string<i8>>::ctor(flags);
        let _flags = rt::guard(flags);
        {
            rt::local!(t_1, [i8; 6]);
            *(t_1 as *mut i8) = b'd' as i8;
            *(t_1 as *mut i8).add(1) = b'g' as i8;
            *(t_1 as *mut i8).add(2) = b'i' as i8;
            *(t_1 as *mut i8).add(3) = b'm' as i8;
            *(t_1 as *mut i8).add(4) = b's' as i8;
            *(t_1 as *mut i8).add(5) = b'y' as i8;
            let range_1 = initializer_list::<i8> { __begin_: t_1 as *const i8, __size_: 6 };
            for flag in rt::values(range_1.begin(), range_1.end()) {
                if Random::Chance(r, Tunable::call(kRegExpFlagChance.p())) {
                    <basic_string<i8>>::op_add_assign(flags, flag);
                }
            }
        }
        let unicode = Random::Chance(r, Tunable::call(kRegExpFlagChance.p()));
        let sets = unicode && Random::Coin(r);
        if unicode {
            <basic_string<i8>>::op_add_assign(flags, if sets { b'v' as i8 } else { b'u' as i8 });
        }
        let mut builder = RegExpPatternBuilder::new(r, unicode, sets);
        {
            rt::temp!(t_2, basic_string<i8>);
            RegExp(
                Self::tree(this),
                <basic_string<i8>>::to_string_view({
                    RegExpPatternBuilder::Build(t_2.p(), &raw mut builder);
                    t_2.live()
                }),
                <basic_string<i8>>::to_string_view(flags),
            ) as *mut Expression
        }
    }

    pub unsafe fn Nullish(this: *mut Self) -> *mut Expression {
        if Random::Coin(Self::rng(this)) {
            Null(Self::tree(this)) as *mut Expression
        } else {
            Undefined(Self::tree(this)) as *mut Expression
        }
    }
}

pub static kCodeGenMaxExprDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCodeGenMaxExprDepth() {
    Tunable::ctor(
        kCodeGenMaxExprDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.max_expr_depth".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
        24.0,
        2.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"deepest nesting of expressions, literals and call arguments across CodeGen helpers".as_ptr(),
            __size_: 82,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn TooDeep(this: *const Self) -> bool {
        (*(*this).ctx_).expr_depth > Tunable::AsInt(kCodeGenMaxExprDepth.p())
    }

    pub unsafe fn Leaf(this: *mut Self, type_: JsType) -> *mut Expression {
        let id = Self::Variable(this, type_);
        if !id.is_null() {
            return id as *mut Expression;
        }
        match type_ {
            js_type::kString => Self::String_(this),
            js_type::kBoolean => Self::Boolean(this),
            js_type::kBigInt => Self::BigInt(this),
            js_type::kRegExp => Self::RegExp(this),
            js_type::kNullish => Self::Nullish(this),
            js_type::kArray => {
                Array(Self::tree(this), &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0) as *mut Expression
            }
            js_type::kObject => {
                Object(Self::tree(this), &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::new()).0) as *mut Expression
            }
            js_type::kFunction => {
                ArrowExpr(Self::tree(this), &mut rt::scoped(vector_string_view::new()).0, Self::Number(this), false)
                    as *mut Expression
            }
            js_type::kSymbol => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Call(
                    Self::tree(this),
                    Id(
                        Self::tree(this),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Symbol".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Self::String_(this)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            }
            _ => Self::Number(this),
        }
    }

    // --- leaves ----------------------------------------------------------------

    pub unsafe fn Literal(this: *mut Self, mut type_: JsType) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return Self::Leaf(this, type_);
        }
        if type_ == js_type::kUnknown {
            type_ = RandomLiteralType(Self::rng(this));
        }
        match type_ {
            js_type::kNumber => Self::Number(this),
            js_type::kString => Self::String_(this),
            js_type::kBoolean => Self::Boolean(this),
            js_type::kBigInt => Self::BigInt(this),
            js_type::kRegExp => Self::RegExp(this),
            js_type::kNullish => Self::Nullish(this),
            js_type::kArray => Self::ArrayLiteral(this, 1),
            js_type::kObject => Self::ObjectLiteral(this, 1),
            js_type::kFunction => {
                // leaf-ish: no nested statements
                Self::FunctionValue(this, (*(*this).ctx_).max_depth, std::ptr::null_mut::<vector_JsType>())
            }
            js_type::kSymbol => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Call(
                    Self::tree(this),
                    Id(
                        Self::tree(this),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Symbol".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Self::String_(this)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            }
            _ => {
                // Types that need a constructor.
                let e = Self::Construct(this, type_);
                if !e.is_null() {
                    return e;
                }
                Self::Number(this)
            }
        }
    }
}

pub static kVariableRecentChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kVariableRecentChance() {
    Tunable::ctor(kVariableRecentChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.variable.recent_chance".as_ptr(), __size_: 30, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a variable reference is drawn from the first few candidates only (recently declared ones)".as_ptr(), __size_: 106, _of: std::marker::PhantomData });
}

pub static kVariableRecentWindow: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kVariableRecentWindow() {
    Tunable::ctor(
        kVariableRecentWindow.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.variable.recent_window".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"number of leading candidates considered when preferring recently declared variables".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// A visible variable of `type` (kUnknown = any), or nullptr.
    pub unsafe fn Variable(this: *mut Self, type_: JsType) -> *mut Identifier {
        let mut candidates = vector_const_Variable_ptr::new();
        let _candidates = rt::guard(&raw mut candidates);
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) && !(*(*this).ctx_).syntax.has_arguments
            {
                continue;
            }
            if type_ == js_type::kUnknown || (*v).type_ == type_ {
                vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
            }
        }
        if vector_const_Variable_ptr::empty(&raw const candidates) && type_ != js_type::kUnknown {
            // Fall back to variables of unknown type, which may well have the
            // requested type at runtime.
            for v in rt::each(
                vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
                vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
            ) {
                if (*v).type_ == js_type::kUnknown
                    && !op_eq_i8_char_traits_i8_1(
                        (*v).name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"arguments".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    )
                {
                    vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
                }
            }
        }
        if vector_const_Variable_ptr::empty(&raw const candidates) {
            return std::ptr::null_mut::<Identifier>();
        }
        // Prefer recently declared (innermost) variables slightly.
        let index: usize = if Random::Chance(Self::rng(this), Tunable::call(kVariableRecentChance.p())) {
            Random::Index(
                Self::rng(this),
                vector_const_Variable_ptr::size(&raw const candidates)
                    .min(Tunable::AsInt(kVariableRecentWindow.p()) as usize),
            )
        } else {
            Random::Index(Self::rng(this), vector_const_Variable_ptr::size(&raw const candidates))
        };
        Id(Self::tree(this), (**vector_const_Variable_ptr::op_index(&raw mut candidates, index)).name)
    }

    /// A visible variable that may be assigned to, or nullptr.
    pub unsafe fn MutableVariable(this: *mut Self, type_: JsType) -> *mut Identifier {
        let mut candidates = vector_const_Variable_ptr::new();
        let _candidates = rt::guard(&raw mut candidates);
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            if (*v).is_constant {
                continue;
            }
            if op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"eval".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ) {
                continue;
            }
            if type_ == js_type::kUnknown || (*v).type_ == type_ {
                vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
            }
        }
        if vector_const_Variable_ptr::empty(&raw const candidates) {
            return std::ptr::null_mut::<Identifier>();
        }
        Id(Self::tree(this), (**Random::Pick_83::<*const Variable>(Self::rng(this), &raw mut candidates)).name)
    }

    pub unsafe fn HasVariable(this: *mut Self, type_: JsType) -> bool {
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            if type_ == js_type::kUnknown || (*v).type_ == type_ {
                return true;
            }
        }
        false
    }
}

// --- composite values
// ----------------------------------------------------------

pub static kValueVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kValueVariableChance() {
    Tunable::ctor(
        kValueVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.value.variable_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a value is an existing visible variable rather than a fresh expression"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kValueCompoundMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kValueCompoundMaxDepth() {
    Tunable::ctor(kValueCompoundMaxDepth.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.value.compound_max_depth".as_ptr(), __size_: 32, _of: std::marker::PhantomData }, 2.0, 0.0, 16.0, basic_string_view::<i8, char_traits_i8> { __data_: c"values nested less deeply than this may be compound expressions (arithmetic, comparison, concatenation)".as_ptr(), __size_: 103, _of: std::marker::PhantomData });
}

pub static kValueCompoundChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kValueCompoundChance() {
    Tunable::ctor(
        kValueCompoundChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.value.compound_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a shallow value is a compound expression instead of a literal".as_ptr(),
            __size_: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kValueConstructChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kValueConstructChance() {
    Tunable::ctor(
        kValueConstructChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.value.construct_chance".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a value of an object-like type is a fresh `new` expression rather than a literal"
                    .as_ptr(),
            __size_: 97,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    // --- composite values ------------------------------------------------------

    /// A value of (roughly) `type`: variable, literal or a small expression.
    pub unsafe fn Value(this: *mut Self, type_: JsType, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return Self::Leaf(this, type_);
        }
        let r = Self::rng(this);
        // Variables first: reusing existing values creates data flow.
        if Random::Chance(r, Tunable::call(kValueVariableChance.p())) {
            let id = Self::Variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        // Rarely a special value: a hole NaN, a thin string, a Wasm struct.
        let special = MaybeSpecialValue(this, type_);
        if !special.is_null() {
            return special;
        }
        if (*(*this).ctx_).cannot_throw {
            // Only literals: operators, calls and constructors can throw. A type
            // that needs a constructor gets a literal of another type.
            match type_ {
                js_type::kUnknown
                | js_type::kNumber
                | js_type::kString
                | js_type::kBoolean
                | js_type::kBigInt
                | js_type::kRegExp
                | js_type::kNullish
                | js_type::kArray
                | js_type::kObject
                | js_type::kFunction
                | js_type::kSymbol => return Self::Literal(this, type_),
                _ => return Self::Literal(this, js_type::kUnknown),
            }
        }
        if depth < Tunable::AsInt(kValueCompoundMaxDepth.p())
            && Random::Chance(r, Tunable::call(kValueCompoundChance.p()))
        {
            match type_ {
                js_type::kNumber => return Self::BinaryOperation(this, depth.wrapping_add(1)),
                js_type::kBoolean => return Self::Comparison(this, depth.wrapping_add(1)),
                js_type::kString => {
                    let id = Self::Variable(this, js_type::kString);
                    if !id.is_null() {
                        return Binary(Self::tree(this), binary_op::kAdd, id as *mut Expression, Self::String_(this))
                            as *mut Expression;
                    }
                }
                js_type::kUnknown => return Self::Expression(this, depth.wrapping_add(1)),
                _ => {}
            }
        }
        if type_ != js_type::kUnknown
            && type_ != js_type::kNumber
            && type_ != js_type::kString
            && type_ != js_type::kBoolean
            && type_ != js_type::kBigInt
            && type_ != js_type::kNullish
            && type_ != js_type::kRegExp
            && Random::Chance(r, Tunable::call(kValueConstructChance.p()))
        {
            let e = Self::Construct(this, type_);
            if !e.is_null() {
                return e;
            }
        }
        Self::Literal(this, type_)
    }
}

pub static kExpressionMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionMaxDepth() {
    Tunable::ctor(
        kExpressionMaxDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.expression.max_depth".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"expression nesting depth at which Expression() stops nesting and produces a plain value"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Any expression, possibly nested (depth-limited).
    pub unsafe fn Expression(this: *mut Self, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return Self::Leaf(this, js_type::kUnknown);
        }
        let r = Self::rng(this);
        if depth >= Tunable::AsInt(kExpressionMaxDepth.p()) {
            return Self::Value(this, js_type::kUnknown, depth);
        }
        match Random::Index(r, 12) {
            0 => Self::BinaryOperation(this, depth.wrapping_add(1)),
            1 => Self::Comparison(this, depth.wrapping_add(1)),
            2 => Self::UnaryOperation(this, depth.wrapping_add(1)),
            3 => Self::BuiltinCall(this),
            4 => {
                let object = Self::ObjectLike(this);
                Self::MethodCall(this, object, Builder::GuessType_Expression_ptr(object))
            }
            5 => Self::Property(this, Self::ObjectLike(this)),
            6 => {
                let e = Self::Construct(this, js_type::kUnknown);
                if !e.is_null() {
                    return e;
                }
                Self::Leaf(this, js_type::kObject)
            }
            7 => Self::CallWithArguments(this, Self::Callable(this), 3) as *mut Expression,
            8 => Cond(
                Self::tree(this),
                Self::Condition(this, depth.wrapping_add(1)),
                Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
                Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
            ) as *mut Expression,
            9 => Logical(
                Self::tree(this),
                Self::RandomLogicalOp(r),
                Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
                Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
            ) as *mut Expression,
            10 => {
                Unary(Self::tree(this), unary_op::kTypeof, Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)))
                    as *mut Expression
            }
            _ => Self::Literal(this, js_type::kUnknown),
        }
    }
}

pub static kObjectMaxFields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectMaxFields() {
    Tunable::ctor(
        kObjectMaxFields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.max_fields".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most properties an object literal gets".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectFieldContinueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectFieldContinueChance() {
    Tunable::ctor(
        kObjectFieldContinueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.field_continue_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of adding one more property to an object literal (geometric count)".as_ptr(),
            __size_: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectMethodMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectMethodMaxDepth() {
    Tunable::ctor(
        kObjectMethodMaxDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.method_max_depth".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"object literals nested less deeply than this may contain methods and accessors".as_ptr(),
            __size_: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectMethodChance() {
    Tunable::ctor(
        kObjectMethodChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.method_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an object literal property is a method or accessor".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectMethodMaxExtraStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectMethodMaxExtraStatements() {
    Tunable::ctor(
        kObjectMethodMaxExtraStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.method_max_extra_statements".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements an object-literal method body gets beyond its first one (geometric count)"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectGetterChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectGetterChance() {
    Tunable::ctor(
        kObjectGetterChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.getter_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an object-literal method is a getter instead of a plain method".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectSpreadChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectSpreadChance() {
    Tunable::ctor(
        kObjectSpreadChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.spread_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an object literal property is a spread of a visible object variable".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectLiteralKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectLiteralKeyChance() {
    Tunable::ctor(
        kObjectLiteralKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.literal_key_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an object literal property has a numeric, string or bigint literal key"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectProtoChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectProtoChance() {
    Tunable::ctor(
        kObjectProtoChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.proto_chance".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that an object literal property is a __proto__ entry with an object value (at most one)"
                    .as_ptr(),
            __size_: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kObjectVariableKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectVariableKeyChance() {
    Tunable::ctor(
        kObjectVariableKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object.variable_key_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an object literal property has a visible variable as computed key".as_ptr(),
            __size_: 82,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn ObjectLiteral(this: *mut Self, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return Object(Self::tree(this), &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::new()).0) as *mut Expression;
        }
        let r = Self::rng(this);
        let mut properties = __Cr_vector_Node_ptr_bfb49::new();
        let _properties = rt::guard(&raw mut properties);
        let n =
            Random::SmallCount(r, Tunable::AsInt(kObjectMaxFields.p()), Tunable::call(kObjectFieldContinueChance.p()));
        let mut has_proto = false;
        for _ in 0..n {
            if !has_proto && Random::Chance(r, Tunable::call(kObjectProtoChance.p())) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut properties,
                    LiteralPrototype((*this).ctx_, this, depth),
                );
                has_proto = true;
                continue;
            }
            let name = Self::PropertyName(this);
            if op_eq_i8_char_traits_i8_1(
                name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"__proto__".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                if has_proto {
                    continue;
                }
                has_proto = true;
            }
            if !IsIdentifierName(name) && Random::Coin(r) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut properties,
                    Prop_Expression_ptr(
                        Self::tree(this),
                        Self::Key(this),
                        Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
                        true,
                    ) as *mut Node,
                );
                continue;
            }
            if depth < Tunable::AsInt(kObjectMethodMaxDepth.p())
                && Random::Chance(r, Tunable::call(kObjectMethodChance.p()))
            {
                // Method or accessor.
                let mut settings = LiteralMemberSettings::new();
                settings.depth = depth;
                settings.getter_chance = Tunable::call(kObjectGetterChance.p());
                settings.max_extra_statements = Tunable::AsInt(kObjectMethodMaxExtraStatements.p());
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut properties,
                    LiteralMethod((*this).ctx_, this, name, &raw const settings),
                );
                continue;
            }
            if !(*(*this).ctx_).cannot_throw && Random::Chance(r, Tunable::call(kObjectVariableKeyChance.p())) {
                // Fuzzilli: ObjectLiteralComputedPropertyGenerator, :900.
                let id = Self::Variable(this, js_type::kUnknown);
                if !id.is_null() {
                    __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                        &raw mut properties,
                        Prop_Expression_ptr(
                            Self::tree(this),
                            id as *mut Expression,
                            Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
                            true,
                        ) as *mut Node,
                    );
                    continue;
                }
            }
            // A spread runs the getters of the source object.
            if !(*(*this).ctx_).cannot_throw && Random::Chance(r, Tunable::call(kObjectSpreadChance.p())) {
                let spread = Self::Variable(this, js_type::kObject) as *mut Expression;
                if !spread.is_null() {
                    __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                        &raw mut properties,
                        &raw mut (*Spread(Self::tree(this), spread)).base.base,
                    );
                    continue;
                }
            }
            let key: basic_string_view<i8, char_traits_i8> = if IsIdentifierName(name) {
                name
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"p".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                }
            };
            if Random::Chance(r, Tunable::call(kObjectLiteralKeyChance.p())) {
                // A literal key: `{1: v}`, `{"a b": v}`, `{10n: v}`. These are not
                // computed keys: the parser canonicalizes them while building the
                // literal's boilerplate, a path identifier keys never take.
                let literal_key: *mut Expression;
                match Random::Index(r, 3) {
                    0 => {
                        // A numeric key is a plain literal: no sign allowed.
                        let integer = Self::Integer(this);
                        let number = Node::As::<NumericLiteral, { NumericLiteral::kKind }>(integer as *mut Node);
                        if !number.is_null() {
                            (*number).value = rt::math::fabs((*number).value);
                            literal_key = number as *mut Expression;
                        } else {
                            literal_key = Num(Self::tree(this), Random::Index(r, 1000) as f64) as *mut Expression;
                        }
                    }
                    1 => {
                        literal_key = Self::String_(this);
                        let str_ = Node::As::<StringLiteral, { StringLiteral::kKind }>(literal_key as *mut Node);
                        if !str_.is_null()
                            && op_eq_i8_char_traits_i8_allocator_i8(&raw const (*str_).value, c"__proto__".as_ptr())
                        {
                            if has_proto {
                                continue;
                            }
                            has_proto = true;
                        }
                    }
                    _ => {
                        literal_key = Self::BigInt(this);
                    }
                }
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut properties,
                    Prop_Expression_ptr(
                        Self::tree(this),
                        literal_key,
                        Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
                        /* computed= */ false,
                    ) as *mut Node,
                );
                continue;
            }
            if !IsIdentifierName(name) && !name.__Cr_starts_with_i8_ptr_const_e23b3(c"Symbol.".as_ptr()) {
                // A string or numeric key such as "!" or 42. A well-known symbol
                // keeps the plain key: a non-function value there makes coercions
                // throw.
                let mut computed = false;
                let name_key = LiteralKey(Self::tree(this), name, &raw mut computed);
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut properties,
                    Prop_Expression_ptr(
                        Self::tree(this),
                        name_key,
                        Self::Value(this, js_type::kUnknown, depth.wrapping_add(1)),
                        computed,
                    ) as *mut Node,
                );
                continue;
            }
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut properties,
                Prop(Self::tree(this), key, Self::Value(this, js_type::kUnknown, depth.wrapping_add(1))) as *mut Node,
            );
        }
        Object(Self::tree(this), &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut properties)).0)
            as *mut Expression
    }
}

pub static kArrayMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrayMaxElements() {
    Tunable::ctor(
        kArrayMaxElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.array.max_elements".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements an array literal gets".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArrayElementContinueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrayElementContinueChance() {
    Tunable::ctor(
        kArrayElementContinueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.array.element_continue_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of adding one more element to an array literal (geometric count)".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArrayHoleChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrayHoleChance() {
    Tunable::ctor(
        kArrayHoleChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.array.hole_chance".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an array literal element is a hole".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArraySpreadChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArraySpreadChance() {
    Tunable::ctor(
        kArraySpreadChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.array.spread_chance".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an array literal element is a spread of a visible array variable".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArrayIntegerElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrayIntegerElementChance() {
    Tunable::ctor(kArrayIntegerElementChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.array.integer_element_chance".as_ptr(), __size_: 36, _of: std::marker::PhantomData }, 0.7, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that an element of a numeric array literal is an integer literal rather than any number value".as_ptr(), __size_: 105, _of: std::marker::PhantomData });
}

pub static kArrayHoleyNumberChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrayHoleyNumberChance() {
    Tunable::ctor(kArrayHoleyNumberChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.array.holey_number_chance".as_ptr(), __size_: 33, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that an array literal has numbers and at least one hole ([1, , 3]), for HOLEY_SMI_ELEMENTS and HOLEY_DOUBLE_ELEMENTS".as_ptr(), __size_: 128, _of: std::marker::PhantomData });
}

pub static kArrayHoleyNumberHoleChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrayHoleyNumberHoleChance() {
    Tunable::ctor(
        kArrayHoleyNumberHoleChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.array.holey_number_hole_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an element of such an array literal is a hole".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn ArrayLiteral(this: *mut Self, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return Array(Self::tree(this), &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                as *mut Expression;
        }
        let r = Self::rng(this);
        let mut elements = __Cr_vector_Expression_ptr_1a37f::new();
        let _elements = rt::guard(&raw mut elements);
        let n = Random::SmallCount(
            r,
            Tunable::AsInt(kArrayMaxElements.p()),
            Tunable::call(kArrayElementContinueChance.p()),
        );
        if Random::Chance(r, Tunable::call(kArrayHoleyNumberChance.p())) {
            let mut hole = false;
            for _ in 0..n {
                if Random::Chance(r, Tunable::call(kArrayHoleyNumberHoleChance.p())) {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut elements,
                        std::ptr::null_mut::<Expression>(),
                    );
                    hole = true;
                } else if Random::Chance(r, Tunable::call(kArrayIntegerElementChance.p())) {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut elements, Self::Integer(this));
                } else {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut elements,
                        Self::Value(this, js_type::kNumber, depth.wrapping_add(1)),
                    );
                }
            }
            if !hole {
                // At least one hole.
                __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
                    &raw mut elements,
                    __wrap_iter::<*const *mut Expression>::new_T_56(
                        __Cr_vector_Expression_ptr_1a37f::begin(&raw mut elements).__Cr_op_add_isize_const_972f5(
                            Random::Index(
                                r,
                                __Cr_vector_Expression_ptr_1a37f::size(&raw const elements).wrapping_add(1),
                            ) as isize,
                        ),
                    ),
                    &mut std::ptr::null_mut::<Expression>(),
                );
            }
            return Array(
                Self::tree(this),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements)).0,
            ) as *mut Expression;
        }
        let mut element_type = js_type::kUnknown;
        // Homogeneous arrays are common and exercise elements kinds.
        match Random::Index(r, 5) {
            0 => {
                element_type = js_type::kNumber;
            }
            1 => {
                element_type = js_type::kString;
            }
            2 => {
                element_type = js_type::kObject;
            }
            _ => {}
        }
        for _ in 0..n {
            if Random::Chance(r, Tunable::call(kArrayHoleChance.p())) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut elements,
                    std::ptr::null_mut::<Expression>(),
                ); // hole
            } else if !(*(*this).ctx_).cannot_throw && Random::Chance(r, Tunable::call(kArraySpreadChance.p())) {
                // Variable(kArray) can fall back to a value that is not iterable.
                let id = Self::Variable(this, js_type::kArray);
                if !id.is_null() {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut elements,
                        Spread(Self::tree(this), id as *mut Expression) as *mut Expression,
                    );
                    continue;
                }
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut elements,
                    Self::Value(this, element_type, depth.wrapping_add(1)),
                );
            } else if element_type == js_type::kNumber
                && Random::Chance(r, Tunable::call(kArrayIntegerElementChance.p()))
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut elements, Self::Integer(this));
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut elements,
                    Self::Value(this, element_type, depth.wrapping_add(1)),
                );
            }
        }
        Array(
            Self::tree(this),
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements)).0,
        ) as *mut Expression
    }
}

pub static kFunctionMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionMaxParams() {
    Tunable::ctor(
        kFunctionMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.function.max_params".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters a generated function expression declares".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionArrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionArrowChance() {
    Tunable::ctor(
        kFunctionArrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.function.arrow_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a generated function expression is an arrow function".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionAsyncChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionAsyncChance() {
    Tunable::ctor(
        kFunctionAsyncChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.function.async_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a generated function expression is async".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionGeneratorChance() {
    Tunable::ctor(
        kFunctionGeneratorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.function.generator_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.08,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a generated non-arrow function expression is a generator".as_ptr(),
            __size_: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionMaxExtraStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionMaxExtraStatements() {
    Tunable::ctor(
        kFunctionMaxExtraStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.function.max_extra_statements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements a generated function body gets beyond its first one (geometric count)".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kParametersRestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kParametersRestChance() {
    Tunable::ctor(
        kParametersRestChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.parameters.rest_chance".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the last parameter of a generated function is a rest parameter (...a)".as_ptr(),
            __size_: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kParametersDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kParametersDefaultChance() {
    Tunable::ctor(
        kParametersDefaultChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.parameters.default_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a parameter of a generated function gets a default value (a = v)".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kParametersTypeThreshold: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kParametersTypeThreshold() {
    Tunable::ctor(
        kParametersTypeThreshold.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.parameters.type_threshold".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest visible variables of a type that make the type a candidate for a typed parameter"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kParametersUntypedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kParametersUntypedChance() {
    Tunable::ctor(
        kParametersUntypedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.parameters.untyped_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a parameter of a typed function has no type even if typed candidates exist"
                .as_ptr(),
            __size_: 91,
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
    pub unsafe fn ParameterTypes(ret: *mut vector_JsType, this: *mut Self, count: i32) {
        let r = Self::rng(this);
        let mut counts: [i32; 256] = [0; 256];
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            if !op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                let p_1 = (&raw mut counts as *mut i32).offset((*v).type_ as isize);
                *p_1 = (*p_1).wrapping_add(1);
            }
        }
        let mut candidates = vector_JsType::new();
        let _candidates = rt::guard(&raw mut candidates);
        for i in 0..256i32 {
            let type_ = i as JsType;
            if type_ != js_type::kUnknown
                && *(&raw mut counts as *mut i32).offset(i as isize) >= Tunable::AsInt(kParametersTypeThreshold.p())
            {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut candidates, type_);
            }
        }
        *ret = vector_JsType::new();
        let _types = rt::guard(ret);
        vector_JsType::__Cr_reserve_usize_4df19(ret, count.max(0) as usize);
        for _ in 0..count {
            if vector_JsType::empty(&raw const candidates)
                || Random::Chance(r, Tunable::call(kParametersUntypedChance.p()))
            {
                vector_JsType::__Cr_push_back_T_780bf(ret, js_type::kUnknown);
            } else {
                vector_JsType::__Cr_push_back_T_7444b(ret, *Random::Pick_83::<JsType>(r, &raw mut candidates));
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
    pub unsafe fn Parameters(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        this: *mut Self,
        nested: *mut GenContext,
        count: i32,
        prefix: basic_string_view<i8, char_traits_i8>,
        names: *mut vector_string_view,
        types: *mut vector_JsType,
    ) {
        let r = Self::rng(this);
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _params = rt::guard(ret);
        let rest = count > 0 && Random::Chance(r, Tunable::call(kParametersRestChance.p()));
        let mut param_types = vector_JsType::new();
        let _param_types = rt::guard(&raw mut param_types);
        if !types.is_null() {
            {
                rt::temp!(t_1, vector_JsType);
                Self::ParameterTypes(t_1.p(), this, count);
                vector_JsType::__Cr_op_assign_T_3184f(&raw mut param_types, t_1.live());
            }
            vector_JsType::__Cr_op_assign_T_d372b(types, &raw const param_types);
        } else {
            vector_JsType::assign_usize_T(&raw mut param_types, count.max(0) as usize, &js_type::kUnknown);
        }
        // A default value sees the enclosing variables and the earlier parameters.
        let mut defaults = Self::new(nested);
        let before = vector_Variable::size(&raw const (*nested).visible);
        for i in 0..count {
            let name = Builder::FreshName((*(*this).ctx_).builder, prefix);
            if !names.is_null() {
                vector_string_view::__Cr_push_back_T_7444b(names, name);
            }
            if rest && i == count.wrapping_sub(1) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    ret,
                    Rest(Self::tree(this), Id(Self::tree(this), name) as *mut Expression) as *mut Expression,
                );
                GenContext::Declare(nested, name, js_type::kArray, false);
                continue;
            }
            let type_ = *vector_JsType::op_index(&raw mut param_types, i as usize);
            let mut param = Id(Self::tree(this), name) as *mut Expression;
            if Random::Chance(r, Tunable::call(kParametersDefaultChance.p())) {
                param =
                    WithDefault(Self::tree(this), param, Self::Value(&raw mut defaults, type_, 1)) as *mut Expression;
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(ret, param);
            GenContext::Declare(nested, name, type_, false);
        }
        // Declare() inserts at the front, so the parameters are now last first.
        // Put the first parameter first: JitOptimize gives its warm-up values to
        // the first argument.
        let added = vector_Variable::size(&raw const (*nested).visible).wrapping_sub(before);
        if added > 1 {
            reverse___wrap_iter_Variable_ptr(
                vector_Variable::begin(&raw mut (*nested).visible),
                vector_Variable::begin(&raw mut (*nested).visible).__Cr_op_add_isize_const_972f5(added as isize),
            );
        }
        core::mem::forget(_params);
    }

    /// True if a function with `params` can have a "use strict" directive:
    /// no default, rest or pattern parameter.
    pub unsafe fn SimpleParameters(params: *const __Cr_vector_Expression_ptr_1a37f) -> bool {
        let mut begin_1 = __Cr_vector_Expression_ptr_1a37f::begin_const(params);
        let end_1 = __Cr_vector_Expression_ptr_1a37f::end_const(params);
        while !__Cr_op_eq_T_T_1f82b::<*mut Expression>(begin_1, end_1) {
            let param = *begin_1.op_deref() as *const Expression;
            if !(*param).base.Is::<{ Identifier::kKind }>() {
                return false;
            }
            __wrap_iter::<*const *mut Expression>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        true
    }

    /// A "use strict" directive for the start of a function body.
    pub unsafe fn UseStrict(this: *mut Self) -> *mut Statement {
        let s = ExprStmt(
            Self::tree(this),
            Str(
                Self::tree(this),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"use strict".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
        );
        (*s).is_directive = true;
        (*s).directive = basic_string_view::<i8, char_traits_i8> {
            __data_: c"use strict".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        };
        s as *mut Statement
    }
}

pub static kFunctionStrictChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionStrictChance() {
    Tunable::ctor(kFunctionStrictChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.function.strict_chance".as_ptr(), __size_: 30, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a generated function body with simple parameters starts with a 'use strict' directive".as_ptr(), __size_: 102, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// A function or arrow expression with a generated body. If
    /// `parameter_types` is not null, the parameters get types (see
    /// Parameters()), and their types go to `parameter_types`.
    pub unsafe fn FunctionValue(this: *mut Self, depth: i32, parameter_types: *mut vector_JsType) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            if !parameter_types.is_null() {
                vector_JsType::__Cr_clear_b473f(parameter_types);
            }
            return ArrowExpr(Self::tree(this), &mut rt::scoped(vector_string_view::new()).0, Self::Number(this), false)
                as *mut Expression;
        }
        let r = Self::rng(this);
        let n = Random::Range(r, 0, Tunable::AsInt(kFunctionMaxParams.p()) as isize) as i32;
        rt::local!(nested, GenContext);
        GenContext::Nested(nested, (*this).ctx_, true, /* is_arrow= */ false, false, false);
        let _nested = rt::guard(nested);
        let arrow = Random::Chance(r, Tunable::call(kFunctionArrowChance.p()));
        let is_async = Random::Chance(r, Tunable::call(kFunctionAsyncChance.p()));
        let is_generator = !arrow && Random::Chance(r, Tunable::call(kFunctionGeneratorChance.p()));
        (*nested).syntax.in_async = is_async;
        (*nested).syntax.in_generator = is_generator;
        if arrow {
            // Arrows keep the enclosing this/arguments/super context.
            (*nested).syntax.has_arguments = (*(*this).ctx_).syntax.has_arguments;
            (*nested).syntax.in_method = (*(*this).ctx_).syntax.in_method;
            (*nested).syntax.in_constructor = false;
            (*nested).syntax.in_class_field = (*(*this).ctx_).syntax.in_class_field;
            (*nested).syntax.in_static_block = (*(*this).ctx_).syntax.in_static_block;
        }
        // After the context is complete: default values must respect it.
        rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
        Self::Parameters(
            params,
            this,
            nested,
            n,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            std::ptr::null_mut::<vector_string_view>(),
            parameter_types,
        );
        let _params = rt::guard(params);
        // A "use strict" directive (Fuzzilli's StrictModeFunctionGenerator,
        // CodeGenerators.swift:1703) needs a simple parameter list.
        let strict = !(*(*this).ctx_).syntax.strict
            && Self::SimpleParameters(params)
            && Random::Chance(r, Tunable::call(kFunctionStrictChance.p()));
        if strict {
            (*nested).syntax.strict = true;
        }
        let mut inner = Self::new(nested);
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
        if depth < (*(*this).ctx_).max_depth {
            {
                rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                Self::Body(
                    t_1.p(),
                    &raw mut inner,
                    nested,
                    1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kFunctionMaxExtraStatements.p()), 0.5)),
                );
                __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut body, t_1.live());
            }
        }
        if arrow && __Cr_vector_Statement_ptr_35b77::empty(&raw const body) && !strict && Random::Coin(r) {
            let fn_ = ArrowExpr(
                Self::tree(this),
                &mut rt::scoped(vector_string_view::new()).0,
                Self::Expression(&raw mut inner, depth.wrapping_add(1)),
                is_async,
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
            return fn_ as *mut Expression;
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            Return(Self::tree(this), Self::Value(&raw mut inner, js_type::kUnknown, depth.wrapping_add(1)))
                as *mut Statement,
        );
        if strict {
            __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_500a3(
                &raw mut body,
                __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::begin(&raw mut body)),
                &mut Self::UseStrict(this),
            );
        }
        if arrow {
            let fn_ = Arrow(
                Self::tree(this),
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                is_async,
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
            (*fn_).base_FunctionData.strict = strict;
            return fn_ as *mut Expression;
        }
        let fn_ = Function(
            Self::tree(this),
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
            is_async,
            is_generator,
        );
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
        (*fn_).base_FunctionData.strict = strict;
        fn_ as *mut Expression
    }
}

pub static kCallableVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCallableVariableChance() {
    Tunable::ctor(
        kCallableVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.callable.variable_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callee is a visible function variable".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCallableBuiltinChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCallableBuiltinChance() {
    Tunable::ctor(
        kCallableBuiltinChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.callable.builtin_chance".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callee is a builtin function-valued global".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCallableClassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCallableClassChance() {
    Tunable::ctor(
        kCallableClassChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.callable.class_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callee is a visible class variable".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Something callable: a function variable, a builtin function or a new
    /// arrow function.
    pub unsafe fn Callable(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kCallableVariableChance.p())) {
            let id = Self::Variable(this, js_type::kFunction);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        if Random::Chance(r, Tunable::call(kCallableBuiltinChance.p())) {
            // A builtin function-valued global.
            let mut functions = vector_const_BuiltinGlobal_ptr::new();
            let _functions = rt::guard(&raw mut functions);
            let range_1 = Environment::globals(Self::env(this));
            for g in
                rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_)
            {
                if (*g).type_ == js_type::kFunction && !(*g).constructible {
                    vector_const_BuiltinGlobal_ptr::__Cr_push_back_T_780bf(&raw mut functions, g);
                }
            }
            if !vector_const_BuiltinGlobal_ptr::empty(&raw const functions) {
                return Id(Self::tree(this), (**Random::Pick_83::<*const BuiltinGlobal>(r, &raw mut functions)).name)
                    as *mut Expression;
            }
        }
        if Random::Chance(r, Tunable::call(kCallableClassChance.p())) {
            let id = Self::Variable(this, js_type::kClass);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        Self::FunctionValue(this, (*(*this).ctx_).depth.wrapping_add(1), std::ptr::null_mut::<vector_JsType>())
    }
}

pub static kObjectLikeVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectLikeVariableChance() {
    Tunable::ctor(kObjectLikeVariableChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.object_like.variable_chance".as_ptr(), __size_: 35, _of: std::marker::PhantomData }, 0.75, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that an object-like operand is a visible variable rather than a builtin or a fresh literal".as_ptr(), __size_: 102, _of: std::marker::PhantomData });
}

pub static kObjectLikeBuiltinChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kObjectLikeBuiltinChance() {
    Tunable::ctor(
        kObjectLikeBuiltinChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.object_like.builtin_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an object-like operand is a builtin namespace or constructor object".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Something with properties: an object-ish variable or a literal.
    pub unsafe fn ObjectLike(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kObjectLikeVariableChance.p())) {
            let type_ = *(CodeGen_ObjectLike_kObjectTypes.p() as *const JsType)
                .add(Random::Index(r, size_of::<[JsType; 12]>() / size_of::<JsType>()));
            let id = Self::Variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
            let id = Self::Variable(this, js_type::kObject);
            if !id.is_null() {
                return id as *mut Expression;
            }
            if Random::Coin(r) {
                let id = Self::Variable(this, js_type::kUnknown);
                if !id.is_null() {
                    return id as *mut Expression;
                }
            }
        }
        if Random::Chance(r, Tunable::call(kObjectLikeBuiltinChance.p())) {
            // A builtin namespace or constructor object.
            let g = Random::Pick::<BuiltinGlobal>(r, Environment::globals(Self::env(this)));
            if (*g).type_ == js_type::kObject || (*g).constructible {
                return Self::GlobalPath(this, (*g).name);
            }
        }
        if Random::Coin(r) {
            return Self::ObjectLiteral(this, 1);
        }
        Self::ArrayLiteral(this, 1)
    }
}

pub static CodeGen_ObjectLike_kObjectTypes: rt::Const<[JsType; 12]> = rt::Const::new([
    js_type::kObject,
    js_type::kArray,
    js_type::kFunction,
    js_type::kMap,
    js_type::kSet,
    js_type::kTypedArray,
    js_type::kClass,
    js_type::kRegExp,
    js_type::kDate,
    js_type::kError,
    js_type::kPromise,
    js_type::kString,
]);

pub static kTargetVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTargetVariableChance() {
    Tunable::ctor(
        kTargetVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.target.variable_chance".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an assignment target is a mutable visible variable rather than a property"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPropertyNameMemberPoolChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyNameMemberPoolChance() {
    Tunable::ctor(kPropertyNameMemberPoolChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.property_name.member_pool_chance".as_ptr(), __size_: 40, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a property name comes from the small pool of member names that classes and object literals use".as_ptr(), __size_: 111, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// An assignment target: a mutable variable or a member of an object.
    pub unsafe fn Target(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kTargetVariableChance.p())) {
            let id = Self::MutableVariable(this, js_type::kUnknown);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        let object = Self::ObjectLike(this);
        if (*object).base.Is::<{ ObjectExpression::kKind }>() || (*object).base.Is::<{ ArrayExpression::kKind }>() {
            // `[1,2].x = 3` is legal but pointless; prefer a variable if any.
            let id = Self::MutableVariable(this, js_type::kUnknown);
            if !id.is_null() {
                return id as *mut Expression;
            }
        }
        Self::Property(this, object)
    }

    pub unsafe fn PropertyName(this: *mut Self) -> basic_string_view<i8, char_traits_i8> {
        if Random::Chance(Self::rng(this), Tunable::call(kPropertyNameMemberPoolChance.p())) {
            return RandomMemberPropertyName(Self::rng(this));
        }
        *Random::Pick::<basic_string_view<i8, char_traits_i8>>(
            Self::rng(this),
            Environment::property_names(Self::env(this)),
        )
    }

    /// `object.name` or `object[expr]` depending on the name.
    pub unsafe fn Property_string_view(
        this: *mut Self,
        object: *mut Expression,
        name: basic_string_view<i8, char_traits_i8>,
    ) -> *mut Expression {
        if IsIdentifierName(name) {
            return Member(Self::tree(this), object, name) as *mut Expression;
        }
        if name.__Cr_starts_with_i8_ptr_const_e23b3(c"Symbol.".as_ptr()) {
            return Index(
                Self::tree(this),
                object,
                Member(
                    Self::tree(this),
                    Id(
                        Self::tree(this),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Symbol".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    name.__Cr_substr_usize_usize_const_620df(7, usize::MAX),
                ) as *mut Expression,
            ) as *mut Expression;
        }
        // Numeric or otherwise non-identifier key.
        let mut numeric = !name.empty();
        for c in rt::values(name.begin().__i_, name.end().__i_) {
            if !((c >= b'0' as i8 && c <= b'9' as i8) || c as u8 == b'.' || c as u8 == b'-') {
                numeric = false;
            }
        }
        if numeric {
            let value: f64 = {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
                strtod(<basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()), std::ptr::null_mut::<*mut i8>())
            };
            return Index(Self::tree(this), object, Num(Self::tree(this), value) as *mut Expression) as *mut Expression;
        }
        Index(Self::tree(this), object, Str(Self::tree(this), name) as *mut Expression) as *mut Expression
    }
}

pub static kPropertyComputedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyComputedChance() {
    Tunable::ctor(
        kPropertyComputedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.property.computed_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a property access is computed with a variable or expression key".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPropertyTypedNameChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyTypedNameChance() {
    Tunable::ctor(
        kPropertyTypedNameChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.property.typed_name_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a property access on a value of known type uses one of that type's properties"
                .as_ptr(),
            __size_: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPropertyKnownKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyKnownKeyChance() {
    Tunable::ctor(kPropertyKnownKeyChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.property.known_key_chance".as_ptr(), __size_: 33, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a property access on a variable with known keys (literal keys, class members, earlier stores) uses one".as_ptr(), __size_: 119, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// random name
    pub unsafe fn Property(this: *mut Self, object: *mut Expression) -> *mut Expression {
        let r = Self::rng(this);
        // A key that the program gave the value: the access finds a property.
        // Fuzzilli: PropertyRetrievalGenerator, CodeGen/CodeGenerators.swift:1932.
        if Random::Chance(r, Tunable::call(kPropertyKnownKeyChance.p())) {
            let mut key = RandomKnownKey((*this).ctx_, object, false);
            if __Cr_optional_15d95::<KnownKey>::__Cr_to_bool_const_7821f(&raw const key) {
                return Self::Property_string_view(
                    this,
                    object,
                    (*__Cr_optional_15d95::<KnownKey>::__Cr_op_arrow_35013(&raw mut key)).name,
                );
            }
        }
        if Random::Chance(r, Tunable::call(kPropertyComputedChance.p())) {
            // Computed access with a variable or expression key.
            let mut key = Self::Variable(this, if Random::Coin(r) { js_type::kNumber } else { js_type::kString });
            if !key.is_null() {
                return Index(Self::tree(this), object, key as *mut Expression) as *mut Expression;
            }
            return Index(Self::tree(this), object, Self::Key(this)) as *mut Expression;
        }
        // Type-directed property names when we know the type.
        let mut type_ = Builder::GuessType_Expression_ptr(object);
        if (*object).base.Is::<{ Identifier::kKind }>() {
            for v in rt::each(
                vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
                vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*v).name, (*Node::Cast::<Identifier>(object as *mut Node)).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::ForType(Self::env(this), type_);
        if !bt.is_null() {
            if !vector_string_view::empty(&raw const (*bt).properties)
                && Random::Chance(r, Tunable::call(kPropertyTypedNameChance.p()))
            {
                return Self::Property_string_view(
                    this,
                    object,
                    *Random::Pick::<basic_string_view<i8, char_traits_i8>>(r, &raw const (*bt).properties),
                );
            }
        }
        Self::Property_string_view(this, object, Self::PropertyName(this))
    }

    /// Random key expression for computed access: string, number, symbol.
    pub unsafe fn Key(this: *mut Self) -> *mut Expression {
        let r = Self::rng(this);
        match Random::Index(r, 6) {
            0 | 1 => Self::Integer(this),
            2 => Str(Self::tree(this), Self::PropertyName(this)) as *mut Expression,
            3 => Self::String_(this),
            4 => Member(
                Self::tree(this),
                Id(
                    Self::tree(this),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"iterator".as_ptr(),
                            c"toPrimitive".as_ptr(),
                            c"hasInstance".as_ptr(),
                            c"species".as_ptr(),
                            c"toStringTag".as_ptr(),
                            c"asyncIterator".as_ptr(),
                            c"isConcatSpreadable".as_ptr(),
                        ] as *const [*const i8; 7] as *const *const i8,
                        __size_: 7,
                    },
                )),
            ) as *mut Expression,
            _ => Self::Number(this),
        }
    }
}

pub static kArgumentsArityViolationChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentsArityViolationChance() {
    Tunable::ctor(
        kArgumentsArityViolationChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.arguments.arity_violation_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a builtin call ignores the builtin's arity and passes a random number of arguments"
                    .as_ptr(),
            __size_: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentsArityViolationMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentsArityViolationMaxArgs() {
    Tunable::ctor(
        kArgumentsArityViolationMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.arguments.arity_violation_max_args".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments an arity-violating builtin call passes".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentsCallbackArrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentsCallbackArrowChance() {
    Tunable::ctor(kArgumentsCallbackArrowChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.arguments.callback_arrow_chance".as_ptr(), __size_: 39, _of: std::marker::PhantomData }, 0.8, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a function-typed argument is a fresh short arrow rather than an existing function value".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub static kArgumentsCallbackMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentsCallbackMaxParams() {
    Tunable::ctor(
        kArgumentsCallbackMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.arguments.callback_max_params".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters a callback arrow argument declares".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentsCallbackThisChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentsCallbackThisChance() {
    Tunable::ctor(kArgumentsCallbackThisChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.arguments.callback_this_chance".as_ptr(), __size_: 38, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a function-typed argument is a new function expression that reads a property of this (the thisArg of forEach, map and the other iterating methods binds it)".as_ptr(), __size_: 172, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// Arguments for a builtin function (respecting its arity and hints).
    pub unsafe fn Arguments(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        this: *mut Self,
        function: *const BuiltinFunction,
    ) {
        let r = Self::rng(this);
        if !(*function).params.empty() && !Random::Chance(r, Tunable::call(kArgumentsArityViolationChance.p())) {
            // The model knows every parameter (codegen_typed.cc).
            Self::ArgumentsFor_span_const_ArgSpec(ret, this, (*function).params, 1);
            return;
        }
        let mut n = Random::Range(r, (*function).min_args as isize, (*function).max_args as isize) as i32;
        if Random::Chance(r, Tunable::call(kArgumentsArityViolationChance.p())) {
            n = Random::Range(r, 0, Tunable::AsInt(kArgumentsArityViolationMaxArgs.p()) as isize) as i32; // arity violations
        }
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(ret);
        for i in 0..n {
            let hint: JsType = if i < 3 {
                *(&raw const (*function).args as *const JsType).offset(i as isize)
            } else {
                js_type::kUnknown
            };
            if hint == js_type::kFunction && Random::Chance(r, Tunable::call(kArgumentsCallbackThisChance.p())) {
                // A function, not an arrow: its `this` is the receiver of the call.
                let np = Random::Range(r, 0, Tunable::AsInt(kArgumentsCallbackMaxParams.p()) as isize) as i32;
                rt::local!(nested, GenContext);
                GenContext::Nested(nested, (*this).ctx_, true, false, false, false);
                let _nested = rt::guard(nested);
                rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
                Self::Parameters(
                    params,
                    this,
                    nested,
                    np,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    std::ptr::null_mut::<vector_string_view>(),
                    std::ptr::null_mut::<vector_JsType>(),
                );
                let _params = rt::guard(params);
                let mut inner = Self::new(nested);
                let callback: *mut FunctionExpression = {
                    rt::temp!(t_2, vector_string_view);
                    let mut t_3 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                    Function(
                        Self::tree(this),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            *t_2.p() = vector_string_view::new();
                            t_2.live()
                        },
                        {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_3 = [Return(
                                            Self::tree(this),
                                            Self::Property(&raw mut inner, This(Self::tree(this)) as *mut Expression),
                                        ) as *mut Statement];
                                        &raw const t_3
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        false,
                        false,
                    )
                };
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
                    &raw mut (*callback).base_FunctionData.params,
                    params,
                );
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, callback as *mut Expression);
                continue;
            }
            if hint == js_type::kFunction && Random::Chance(r, Tunable::call(kArgumentsCallbackArrowChance.p())) {
                // Callbacks: prefer short arrows over existing functions.
                let np = Random::Range(r, 0, Tunable::AsInt(kArgumentsCallbackMaxParams.p()) as isize) as i32;
                rt::local!(nested, GenContext);
                GenContext::Nested(nested, (*this).ctx_, true, true, false, false);
                let _nested_2 = rt::guard(nested);
                rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
                Self::Parameters(
                    params,
                    this,
                    nested,
                    np,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    std::ptr::null_mut::<vector_string_view>(),
                    std::ptr::null_mut::<vector_JsType>(),
                );
                let _params_2 = rt::guard(params);
                let mut inner = Self::new(nested);
                let callback = ArrowExpr(
                    Self::tree(this),
                    &mut rt::scoped(vector_string_view::new()).0,
                    Self::Expression(&raw mut inner, 2),
                    false,
                );
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
                    &raw mut (*callback).base_FunctionData.params,
                    params,
                );
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, callback as *mut Expression);
                continue;
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, Self::Value(this, hint, 1));
        }
        core::mem::forget(_args);
    }

    pub unsafe fn Arguments_i32(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        this: *mut Self,
        min_args: i32,
        max_args: i32,
    ) {
        let n = Random::Range(Self::rng(this), min_args as isize, max_args as isize) as i32;
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(ret);
        if n > 0 {
            __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(ret, n as usize);
        }
        for _ in 0..n {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, Self::Value(this, js_type::kUnknown, 1));
        }
        core::mem::forget(_args);
    }

    /// Builtin calls.
    /// Math.max(..) etc.
    pub unsafe fn BuiltinCall(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return Self::Leaf(this, js_type::kUnknown);
        }
        let r = Self::rng(this);
        let mut candidates = vector_const_BuiltinGlobal_ptr::new();
        let _candidates = rt::guard(&raw mut candidates);
        let range_1 = Environment::globals(Self::env(this));
        for g in
            rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_)
        {
            if !vector_BuiltinFunction::empty(&raw const (*g).static_methods)
                || ((*g).type_ == js_type::kFunction && !(*g).constructible)
            {
                vector_const_BuiltinGlobal_ptr::__Cr_push_back_T_780bf(&raw mut candidates, g);
            }
        }
        if vector_const_BuiltinGlobal_ptr::empty(&raw const candidates) {
            return Self::Literal(this, js_type::kUnknown);
        }
        let g = *Random::Pick_83::<*const BuiltinGlobal>(r, &raw mut candidates);
        if vector_BuiltinFunction::empty(&raw const (*g).static_methods)
            || ((*g).type_ == js_type::kFunction && !(*g).constructible && Random::Coin(r))
        {
            let mut f = BuiltinFunction {
                name: (*g).name,
                min_args: (*g).min_args,
                max_args: (*g).max_args,
                result: (*g).instance_type,
                args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
                params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d(),
            };
            f.params = (*g).params;
            return {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Call(Self::tree(this), Self::GlobalPath(this, (*g).name), {
                    Self::Arguments(t_1.p(), this, &raw const f);
                    t_1.live()
                }) as *mut Expression
            };
        }
        let m = Random::Pick::<BuiltinFunction>(r, &raw const (*g).static_methods);
        {
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            Self::CallMethod(this, Self::GlobalPath(this, (*g).name), (*m).name, {
                Self::Arguments(t_2.p(), this, m);
                t_2.live()
            }) as *mut Expression
        }
    }
}

pub static kMethodCallGenericChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallGenericChance() {
    Tunable::ctor(kMethodCallGenericChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.method_call.generic_chance".as_ptr(), __size_: 34, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a method call on a value of known type uses a generic Object method instead of one of the type's methods".as_ptr(), __size_: 121, _of: std::marker::PhantomData });
}

pub static kMethodCallComputedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallComputedChance() {
    Tunable::ctor(kMethodCallComputedChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.method_call.computed_chance".as_ptr(), __size_: 35, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a method call reads the method with a computed key (o[\"m\"](...)) rather than with a dot".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub static kMethodCallSpreadChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallSpreadChance() {
    Tunable::ctor(
        kMethodCallSpreadChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.method_call.spread_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a method call appends a spread of an array to its arguments".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// `object.name(args)`. Sometimes the callee is `object["name"]`, and
    /// sometimes the call appends a spread of an array to the arguments.
    pub unsafe fn CallMethod(
        this: *mut Self,
        object: *mut Expression,
        name: basic_string_view<i8, char_traits_i8>,
        args: *mut __Cr_vector_Expression_ptr_1a37f,
    ) -> *mut CallExpression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kMethodCallSpreadChance.p())) {
            // Any iterable: a value of another type can throw.
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                args,
                Spread(Self::tree(this), AnyIterable(this)) as *mut Expression,
            );
        }
        let callee: *mut Expression = if Random::Chance(r, Tunable::call(kMethodCallComputedChance.p())) {
            Index(Self::tree(this), object, Str(Self::tree(this), name) as *mut Expression) as *mut Expression
        } else {
            Member(Self::tree(this), object, name) as *mut Expression
        };
        Call(Self::tree(this), callee, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0)
    }
}

pub static kMethodCallKnownMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallKnownMethodChance() {
    Tunable::ctor(kMethodCallKnownMethodChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.method_call.known_method_chance".as_ptr(), __size_: 39, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a method call on a variable with known methods (class or literal methods) calls one of them".as_ptr(), __size_: 108, _of: std::marker::PhantomData });
}

impl CodeGen {
    pub unsafe fn MethodCall(this: *mut Self, object: *mut Expression, mut type_: JsType) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return CallMethod(
                Self::tree(this),
                object,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"valueOf".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression;
        }
        let r = Self::rng(this);
        // A method that the program gave the value, with one argument for each of
        // its parameters. Fuzzilli: MethodCallGenerator, CodeGenerators.swift:2262.
        if Random::Chance(r, Tunable::call(kMethodCallKnownMethodChance.p())) {
            let mut method = RandomKnownKey((*this).ctx_, object, true);
            if __Cr_optional_15d95::<KnownKey>::__Cr_to_bool_const_7821f(&raw const method) {
                let mut args = __Cr_vector_Expression_ptr_1a37f::new();
                let _args = rt::guard(&raw mut args);
                let mut i: i32 = 0;
                while i < (*__Cr_optional_15d95::<KnownKey>::__Cr_op_arrow_35013(&raw mut method)).arity {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut args,
                        Self::Value(this, js_type::kUnknown, 1),
                    );
                    i = i.wrapping_add(1);
                }
                return Call(
                    Self::tree(this),
                    Self::Property_string_view(
                        this,
                        object,
                        (*__Cr_optional_15d95::<KnownKey>::__Cr_op_arrow_35013(&raw mut method)).name,
                    ),
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
                ) as *mut Expression;
            }
        }
        if type_ == js_type::kUnknown && (*object).base.Is::<{ Identifier::kKind }>() {
            for v in rt::each(
                vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
                vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*v).name, (*Node::Cast::<Identifier>(object as *mut Node)).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::ForType(Self::env(this), type_);
        if bt.is_null()
            || vector_BuiltinFunction::empty(&raw const (*bt).methods)
            || Random::Chance(r, Tunable::call(kMethodCallGenericChance.p()))
        {
            // Generic object methods, or a guess.
            let m = (CodeGen_MethodCall_kGeneric.p() as *const BuiltinFunction)
                .add(Random::Index(r, size_of::<[BuiltinFunction; 6]>() / size_of::<BuiltinFunction>()));
            return {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Self::CallMethod(this, object, (*m).name, {
                    Self::Arguments(t_1.p(), this, m);
                    t_1.live()
                }) as *mut Expression
            };
        }
        let m = Random::Pick::<BuiltinFunction>(r, &raw const (*bt).methods);
        {
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            Self::CallMethod(this, object, (*m).name, {
                Self::Arguments(t_2.p(), this, m);
                t_2.live()
            }) as *mut Expression
        }
    }
}

/// Generic object methods, or a guess.
pub static CodeGen_MethodCall_kGeneric: rt::Const<[BuiltinFunction; 6]> = rt::Const::new([
    BuiltinFunction {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"toString".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        min_args: 0,
        max_args: 0,
        result: js_type::kString,
        args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
        params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec> {
            __data_: std::ptr::null::<ArgSpec>(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"valueOf".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        min_args: 0,
        max_args: 0,
        result: js_type::kUnknown,
        args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
        params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec> {
            __data_: std::ptr::null::<ArgSpec>(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"hasOwnProperty".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        min_args: 1,
        max_args: 1,
        result: js_type::kBoolean,
        args: [js_type::kString, js_type::kUnknown, js_type::kUnknown],
        params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec> {
            __data_: std::ptr::null::<ArgSpec>(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"isPrototypeOf".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        min_args: 1,
        max_args: 1,
        result: js_type::kBoolean,
        args: [js_type::kObject, js_type::kUnknown, js_type::kUnknown],
        params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec> {
            __data_: std::ptr::null::<ArgSpec>(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"propertyIsEnumerable".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
        min_args: 1,
        max_args: 1,
        result: js_type::kBoolean,
        args: [js_type::kString, js_type::kUnknown, js_type::kUnknown],
        params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec> {
            __data_: std::ptr::null::<ArgSpec>(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    },
    BuiltinFunction {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"toLocaleString".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        min_args: 0,
        max_args: 0,
        result: js_type::kString,
        args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
        params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec> {
            __data_: std::ptr::null::<ArgSpec>(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    },
]);

pub static kConstructMaxUserArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructMaxUserArgs() {
    Tunable::ctor(
        kConstructMaxUserArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.construct.max_user_args".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments passed when constructing a visible user-defined class or function".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructTypedArraySizeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructTypedArraySizeChance() {
    Tunable::ctor(kConstructTypedArraySizeChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.construct.typed_array_size_chance".as_ptr(), __size_: 41, _of: std::marker::PhantomData }, 0.7, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a typed array or ArrayBuffer is constructed from a size rather than from a buffer or array".as_ptr(), __size_: 107, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// new X(..)
    pub unsafe fn Construct(this: *mut Self, type_: JsType) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                (if type_ == js_type::kUnknown {
                    New(
                        Self::tree(this),
                        Id(
                            Self::tree(this),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Object".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            *t_1.p() = __Cr_vector_Expression_ptr_1a37f::new();
                            t_1.live()
                        },
                    )
                } else {
                    std::ptr::null_mut::<NewExpression>()
                }) as *mut Expression
            };
        }
        let r = Self::rng(this);
        let mut candidates = vector_const_BuiltinGlobal_ptr::new();
        let _candidates = rt::guard(&raw mut candidates);
        if type_ == js_type::kUnknown {
            let range_1 = Environment::globals(Self::env(this));
            for g in
                rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_)
            {
                if (*g).constructible {
                    vector_const_BuiltinGlobal_ptr::__Cr_push_back_T_780bf(&raw mut candidates, g);
                }
            }
        } else {
            {
                rt::temp!(t_2, vector_const_BuiltinGlobal_ptr);
                Environment::ConstructorsOf(t_2.p(), Self::env(this), type_);
                vector_const_BuiltinGlobal_ptr::__Cr_op_assign_T_3184f(&raw mut candidates, t_2.live());
            }
        }
        if vector_const_BuiltinGlobal_ptr::empty(&raw const candidates) {
            if type_ == js_type::kUnknown || type_ == js_type::kObject || type_ == js_type::kClass {
                let id = Self::Variable(this, js_type::kClass);
                if !id.is_null() {
                    return {
                        rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                        New(Self::tree(this), id as *mut Expression, {
                            Self::Arguments_i32(t_3.p(), this, 0, Tunable::AsInt(kConstructMaxUserArgs.p()));
                            t_3.live()
                        }) as *mut Expression
                    };
                }
                let id = Self::Variable(this, js_type::kFunction);
                if !id.is_null() {
                    return {
                        rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                        New(Self::tree(this), id as *mut Expression, {
                            Self::Arguments_i32(t_4.p(), this, 0, Tunable::AsInt(kConstructMaxUserArgs.p()));
                            t_4.live()
                        }) as *mut Expression
                    };
                }
            }
            return std::ptr::null_mut::<Expression>();
        }
        let g = *Random::Pick_83::<*const BuiltinGlobal>(r, &raw mut candidates);
        let mut f = BuiltinFunction {
            name: (*g).name,
            min_args: (*g).min_args,
            max_args: (*g).max_args,
            result: (*g).instance_type,
            args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
            params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d(),
        };
        f.params = (*g).params;
        // Typed arrays and ArrayBuffers take sizes; promises take executors.
        if (*g).instance_type == js_type::kTypedArray || (*g).instance_type == js_type::kArrayBuffer {
            if Random::Chance(r, Tunable::call(kConstructTypedArraySizeChance.p())) {
                return {
                    let mut t_6 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                    New(Self::tree(this), Id(Self::tree(this), (*g).name) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_6 = [Self::Integer(this)];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_5.live()
                    }) as *mut Expression
                };
            }
            let id = Self::Variable(this, js_type::kArrayBuffer);
            if !id.is_null() {
                return {
                    let mut t_8 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                    New(Self::tree(this), Id(Self::tree(this), (*g).name) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_8 = [id as *mut Expression];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_7.live()
                    }) as *mut Expression
                };
            }
            return {
                let mut t_10 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
                New(Self::tree(this), Id(Self::tree(this), (*g).name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_9.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_10 = [Self::ArrayLiteral(this, 1)];
                                &raw const t_10
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_9.live()
                }) as *mut Expression
            };
        }
        if (*g).instance_type == js_type::kPromise {
            rt::local!(params, vector_string_view);
            vector_string_view::__Cr_ctor_T_494ed(
                params,
                initializer_list_string_view {
                    __begin_: &[
                        Builder::FreshName(
                            (*(*this).ctx_).builder,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"resolve".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        Builder::FreshName(
                            (*(*this).ctx_).builder,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"reject".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    ] as *const [basic_string_view<i8, char_traits_i8>; 2]
                        as *const basic_string_view<i8, char_traits_i8>,
                    __size_: 2,
                },
            );
            let _params = rt::guard(params);
            rt::local!(body, __Cr_vector_Statement_ptr_35b77);
            {
                let mut t_12 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_11, __Cr_vector_Expression_ptr_1a37f);
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    body,
                    initializer_list::<*mut Statement> {
                        __begin_: &[Self::Stmt(
                            this,
                            Call(
                                Self::tree(this),
                                Id(Self::tree(this), *vector_string_view::op_index(params, Random::Index(r, 2)))
                                    as *mut Expression,
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_11.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_12 = [Self::Value(this, js_type::kUnknown, 1)];
                                                &raw const t_12
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_11.live()
                                },
                            ) as *mut Expression,
                        )] as *const [*mut Statement; 1] as *const *mut Statement,
                        __size_: 1,
                    },
                );
            }
            let _body = rt::guard(body);
            return {
                rt::temp!(t_14, vector_string_view);
                rt::temp!(t_15, __Cr_vector_Statement_ptr_35b77);
                let mut t_16 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
                New(Self::tree(this), Id(Self::tree(this), (*g).name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_13.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_16 = [Arrow(
                                    Self::tree(this),
                                    {
                                        vector_string_view::__Cr_ctor_T_b7b0f(t_14.p(), params);
                                        t_14.live()
                                    },
                                    {
                                        *t_15.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                                        t_15.live()
                                    },
                                    false,
                                ) as *mut Expression];
                                &raw const t_16
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_13.live()
                }) as *mut Expression
            };
        }
        if (*g).instance_type == js_type::kFunction
            && op_eq_i8_char_traits_i8_1(
                (*g).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Function".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            )
        {
            return {
                let mut t_18 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
                New(Self::tree(this), Id(Self::tree(this), (*g).name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_17.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_18 = [
                                    Str(
                                        Self::tree(this),
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"a".as_ptr(),
                                            __size_: 1,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                    Str(
                                        Self::tree(this),
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"return a".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                ];
                                &raw const t_18
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_17.live()
                }) as *mut Expression
            };
        }
        if op_eq_i8_char_traits_i8_1(
            (*g).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Proxy".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            return {
                let mut t_20 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_19, __Cr_vector_Expression_ptr_1a37f);
                New(Self::tree(this), Id(Self::tree(this), (*g).name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_19.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_20 = [Self::ObjectLike(this), Self::ObjectLiteral(this, 1)];
                                &raw const t_20
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_19.live()
                }) as *mut Expression
            };
        }
        {
            rt::temp!(t_21, __Cr_vector_Expression_ptr_1a37f);
            New(Self::tree(this), Self::GlobalPath(this, (*g).name), {
                Self::Arguments(t_21.p(), this, &raw const f);
                t_21.live()
            }) as *mut Expression
        }
    }

    // --- operators
    // -------------------------------------------------------------------

    /// Operator tables.
    pub unsafe fn RandomArithmeticOp(r: *mut Random) -> BinaryOp {
        *(CodeGen_RandomArithmeticOp_kOps.p() as *const BinaryOp)
            .add(Random::Index(r, size_of::<[BinaryOp; 12]>() / size_of::<BinaryOp>()))
    }
}

pub static CodeGen_RandomArithmeticOp_kOps: rt::Const<[BinaryOp; 12]> = rt::Const::new([
    binary_op::kAdd,
    binary_op::kSub,
    binary_op::kMul,
    binary_op::kDiv,
    binary_op::kMod,
    binary_op::kExp,
    binary_op::kBitOr,
    binary_op::kBitXor,
    binary_op::kBitAnd,
    binary_op::kShiftLeft,
    binary_op::kShiftRight,
    binary_op::kShiftRightLogical,
]);

impl CodeGen {
    pub unsafe fn RandomComparisonOp(r: *mut Random) -> BinaryOp {
        *(CodeGen_RandomComparisonOp_kOps.p() as *const BinaryOp)
            .add(Random::Index(r, size_of::<[BinaryOp; 8]>() / size_of::<BinaryOp>()))
    }
}

pub static CodeGen_RandomComparisonOp_kOps: rt::Const<[BinaryOp; 8]> = rt::Const::new([
    binary_op::kEq,
    binary_op::kNotEq,
    binary_op::kStrictEq,
    binary_op::kStrictNotEq,
    binary_op::kLessThan,
    binary_op::kLessThanEq,
    binary_op::kGreaterThan,
    binary_op::kGreaterThanEq,
]);

pub static kBinaryArithmeticOpChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBinaryArithmeticOpChance() {
    Tunable::ctor(
        kBinaryArithmeticOpChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.binary.arithmetic_op_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a random binary operator is arithmetic rather than a comparison".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn RandomBinaryOp(r: *mut Random) -> BinaryOp {
        if Random::Chance(r, Tunable::call(kBinaryArithmeticOpChance.p())) {
            Self::RandomArithmeticOp(r)
        } else {
            Self::RandomComparisonOp(r)
        }
    }

    pub unsafe fn RandomUnaryOp(r: *mut Random) -> UnaryOp {
        *(CodeGen_RandomUnaryOp_kOps.p() as *const UnaryOp)
            .add(Random::Index(r, size_of::<[UnaryOp; 6]>() / size_of::<UnaryOp>()))
    }
}

pub static CodeGen_RandomUnaryOp_kOps: rt::Const<[UnaryOp; 6]> = rt::Const::new([
    unary_op::kMinus,
    unary_op::kPlus,
    unary_op::kNot,
    unary_op::kBitNot,
    unary_op::kTypeof,
    unary_op::kVoid,
]);

impl CodeGen {
    pub unsafe fn RandomCompoundAssignOp(r: *mut Random) -> AssignOp {
        *(CodeGen_RandomCompoundAssignOp_kOps.p() as *const AssignOp)
            .add(Random::Index(r, size_of::<[AssignOp; 15]>() / size_of::<AssignOp>()))
    }
}

pub static CodeGen_RandomCompoundAssignOp_kOps: rt::Const<[AssignOp; 15]> = rt::Const::new([
    assign_op::kAddAssign,
    assign_op::kSubAssign,
    assign_op::kMulAssign,
    assign_op::kDivAssign,
    assign_op::kModAssign,
    assign_op::kExpAssign,
    assign_op::kShiftLeftAssign,
    assign_op::kShiftRightAssign,
    assign_op::kShiftRightLogicalAssign,
    assign_op::kBitOrAssign,
    assign_op::kBitXorAssign,
    assign_op::kBitAndAssign,
    assign_op::kOrAssign,
    assign_op::kAndAssign,
    assign_op::kNullishAssign,
]);

impl CodeGen {
    pub unsafe fn RandomLogicalOp(r: *mut Random) -> LogicalOp {
        Random::Pick_87::<LogicalOp>(
            r,
            initializer_list::<u8> {
                __begin_: &[logical_op::kAnd, logical_op::kOr, logical_op::kNullish] as *const [LogicalOp; 3]
                    as *const LogicalOp,
                __size_: 3,
            },
        )
    }
}

pub static kBinaryBigintChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBinaryBigintChance() {
    Tunable::ctor(
        kBinaryBigintChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.binary.bigint_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a binary arithmetic operation is on BigInts".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBinaryMixedTypeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBinaryMixedTypeChance() {
    Tunable::ctor(
        kBinaryMixedTypeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.binary.mixed_type_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a binary arithmetic operation takes operands of arbitrary type".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Operators.
    pub unsafe fn BinaryOperation(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        let mut op = Self::RandomArithmeticOp(r);
        let mut type_: JsType =
            if Random::Chance(r, Tunable::call(kBinaryBigintChance.p())) { js_type::kBigInt } else { js_type::kNumber };
        if Random::Chance(r, Tunable::call(kBinaryMixedTypeChance.p())) {
            type_ = js_type::kUnknown; // mixed-type arithmetic
        }
        let left = Self::Value(this, type_, depth);
        let right = Self::Value(this, type_, depth);
        // `-a ** b` is a syntax error; the printer parenthesizes unary operands,
        // but avoid the pattern anyway.
        if op == binary_op::kExp && (*left).base.Is::<{ UnaryExpression::kKind }>() {
            op = binary_op::kMul;
        }
        Binary(Self::tree(this), op, left, right) as *mut Expression
    }

    pub unsafe fn Comparison(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        let type_: JsType = if Random::Coin(r) { js_type::kNumber } else { js_type::kUnknown };
        let left = Self::Value(this, type_, depth);
        let right = Self::Value(this, type_, depth);
        Binary(Self::tree(this), Self::RandomComparisonOp(r), left, right) as *mut Expression
    }
}

pub static kUnaryDeleteChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnaryDeleteChance() {
    Tunable::ctor(
        kUnaryDeleteChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.unary.delete_chance".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a unary operation is a property delete".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUnaryUpdateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnaryUpdateChance() {
    Tunable::ctor(
        kUnaryUpdateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.unary.update_chance".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a unary operation is ++ or -- on a mutable number variable".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    pub unsafe fn UnaryOperation(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        let op = Self::RandomUnaryOp(r);
        if Random::Chance(r, Tunable::call(kUnaryDeleteChance.p())) {
            // delete obj.prop
            return Unary(Self::tree(this), unary_op::kDelete, Self::Property(this, Self::ObjectLike(this)))
                as *mut Expression;
        }
        if Random::Chance(r, Tunable::call(kUnaryUpdateChance.p())) {
            let id = Self::MutableVariable(this, js_type::kNumber);
            if !id.is_null() {
                return Update(
                    Self::tree(this),
                    if Random::Coin(r) { update_op::kIncrement } else { update_op::kDecrement },
                    Random::Coin(r),
                    id as *mut Expression,
                ) as *mut Expression;
            }
        }
        let type_: JsType = if op == unary_op::kNot { js_type::kUnknown } else { js_type::kNumber };
        Unary(Self::tree(this), op, Self::Value(this, type_, depth)) as *mut Expression
    }

    /// A call of a method that returns a boolean, on a visible variable of a
    /// type that has such methods (s.startsWith(x), re.test(s)), or nullptr.
    pub unsafe fn BooleanMethodCall(this: *mut Self) -> *mut Expression {
        let mut candidates = vector_Candidate::new();
        let _candidates = rt::guard(&raw mut candidates);
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            let bt = Environment::ForType(Self::env(this), (*v).type_);
            if bt.is_null()
                || op_eq_i8_char_traits_i8_1(
                    (*v).name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"arguments".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                continue;
            }
            for m in rt::each(
                vector_BuiltinFunction::begin_const(&raw const (*bt).methods).__i_,
                vector_BuiltinFunction::end_const(&raw const (*bt).methods).__i_,
            ) {
                if (*m).result == js_type::kBoolean {
                    vector_Candidate::__Cr_push_back_T_6da8b(
                        &raw mut candidates,
                        &mut CodeGen_BooleanMethodCall_Candidate { variable: (*v).name, method: m },
                    );
                }
            }
        }
        if vector_Candidate::empty(&raw const candidates) {
            return std::ptr::null_mut::<Expression>();
        }
        let c = Random::Pick_83::<CodeGen_BooleanMethodCall_Candidate>(Self::rng(this), &raw mut candidates)
            as *const CodeGen_BooleanMethodCall_Candidate;
        {
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(Self::tree(this), Id(Self::tree(this), (*c).variable) as *mut Expression, (*(*c).method).name, {
                Self::Arguments(t_1.p(), this, (*c).method);
                t_1.live()
            }) as *mut Expression
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGen_BooleanMethodCall_Candidate {
    pub variable: basic_string_view<i8, char_traits_i8>,
    pub method: *const BuiltinFunction,
}

pub static kConditionMethodCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConditionMethodCallChance() {
    Tunable::ctor(kConditionMethodCallChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.condition.method_call_chance".as_ptr(), __size_: 36, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a condition is a call of a method that returns a boolean (s.startsWith(x), re.test(s), m.has(k))".as_ptr(), __size_: 113, _of: std::marker::PhantomData });
}

impl CodeGen {
    /// boolean-ish expression
    pub unsafe fn Condition(this: *mut Self, depth: i32) -> *mut Expression {
        let r = Self::rng(this);
        if Random::Chance(r, Tunable::call(kConditionMethodCallChance.p())) {
            let call = Self::BooleanMethodCall(this);
            if !call.is_null() {
                return call;
            }
        }
        match Random::Index(r, 6) {
            0 | 1 => Self::Comparison(this, depth),
            2 => {
                let id = Self::Variable(this, js_type::kBoolean);
                if !id.is_null() {
                    return id as *mut Expression;
                }
                Self::Comparison(this, depth)
            }
            3 => {
                Unary(Self::tree(this), unary_op::kNot, Self::Value(this, js_type::kUnknown, depth)) as *mut Expression
            }
            4 => {
                let object = Self::ObjectLike(this);
                Binary(
                    Self::tree(this),
                    binary_op::kIn,
                    Str(Self::tree(this), Self::PropertyName(this)) as *mut Expression,
                    object,
                ) as *mut Expression
            }
            _ => Self::Value(this, js_type::kUnknown, depth),
        }
    }

    // --- statements
    // ------------------------------------------------------------------

    /// `let name; try { name = init; } catch (e) {}` registering the new
    /// variable: for calls whose signature is unknown (discovered APIs,
    /// methods applied to foreign receivers), where an exception would
    /// otherwise end the program. `name` is undefined if `init` threw.
    pub unsafe fn DeclareGuarded(
        ret: *mut __Cr_vector_Statement_ptr_35b77,
        this: *mut Self,
        init: *mut Expression,
        type_: JsType,
        prefix: basic_string_view<i8, char_traits_i8>,
    ) {
        let name = Builder::FreshName((*(*this).ctx_).builder, prefix);
        *ret = __Cr_vector_Statement_ptr_35b77::new();
        let _out = rt::guard(ret);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            ret,
            Let(Self::tree(this), name, std::ptr::null_mut::<Expression>()) as *mut Statement,
        );
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                ret,
                Try(
                    Self::tree(this),
                    {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_2 = [ExprStmt(
                                        Self::tree(this),
                                        Assign(
                                            Self::tree(this),
                                            Id(Self::tree(this), name) as *mut Expression,
                                            init,
                                            assign_op::kAssign,
                                        ) as *mut Expression,
                                    ) as *mut Statement];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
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
                ) as *mut Statement,
            );
        }
        GenContext::Declare((*this).ctx_, name, type_, false);
        RecordDeclaredKeys((*this).ctx_, name, init);
        core::mem::forget(_out);
    }

    /// Declare() or DeclareGuarded() with the given probability of guarding.
    pub unsafe fn DeclareMaybeGuarded(
        this: *mut Self,
        out: *mut __Cr_vector_Statement_ptr_35b77,
        init: *mut Expression,
        type_: JsType,
        prefix: basic_string_view<i8, char_traits_i8>,
        guard_probability: f64,
    ) {
        if Random::Chance(Self::rng(this), guard_probability) {
            {
                rt::local!(range_1, __Cr_vector_Statement_ptr_35b77);
                Self::DeclareGuarded(range_1, this, init, type_, prefix);
                let _range_1 = rt::guard(range_1);
                for s in rt::values(
                    __Cr_vector_Statement_ptr_35b77::begin(range_1).__i_,
                    __Cr_vector_Statement_ptr_35b77::end(range_1).__i_,
                ) {
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, s);
                }
            }
        } else {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, Self::Declare(this, init, type_, prefix));
        }
    }
}

pub static kDeclareSharedNameChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDeclareSharedNameChance() {
    Tunable::ctor(kDeclareSharedNameChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.declare.shared_name_chance".as_ptr(), __size_: 34, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a let or const declaration takes a name of a small shared pool (shadowing) if that is valid at its position".as_ptr(), __size_: 124, _of: std::marker::PhantomData });
}

pub static kDeclareImplicitGlobalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDeclareImplicitGlobalChance() {
    Tunable::ctor(kDeclareImplicitGlobalChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.declare.implicit_global_chance".as_ptr(), __size_: 38, _of: std::marker::PhantomData }, 0.4, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a var statement with a shared name in sloppy code is an assignment to an undeclared name (a new global)".as_ptr(), __size_: 120, _of: std::marker::PhantomData });
}

impl CodeGen {
    // --- statements ------------------------------------------------------------

    /// `let/const/var name = init;` registering the new variable.
    pub unsafe fn Declare(
        this: *mut Self,
        init: *mut Expression,
        type_: JsType,
        prefix: basic_string_view<i8, char_traits_i8>,
    ) -> *mut Statement {
        let r = Self::rng(this);
        let mut name = Builder::FreshName((*(*this).ctx_).builder, prefix);
        let mut kind = variable_kind::kLet;
        match Random::Index(r, 10) {
            0 | 1 => {
                kind = variable_kind::kConst;
            }
            2 => {
                kind = variable_kind::kVar;
            }
            _ => {}
        }
        // Shadowing with a shared name. Only lexical declarations: callers cast
        // the result to a VariableDeclaration, and some turn `const` into `let`.
        if kind != variable_kind::kVar && Random::Chance(r, Tunable::call(kDeclareSharedNameChance.p())) {
            let shared = Self::SharedName(this, kind, init);
            if !shared.empty() {
                name = shared;
            }
        }
        GenContext::Declare((*this).ctx_, name, type_, kind == variable_kind::kConst);
        RecordDeclaredKeys((*this).ctx_, name, init);
        Declare(Self::tree(this), kind, name, init) as *mut Statement
    }

    /// `var/let/const x = init;` with a name x of a small shared pool, or in
    /// sloppy code `x = init;` for a new global (Fuzzilli's
    /// NamedVariableGenerator). Registers x. nullptr if no such statement is
    /// valid here.
    pub unsafe fn SharedNameStatement(this: *mut Self, init: *mut Expression, type_: JsType) -> *mut Statement {
        let r = Self::rng(this);
        let mut kind = variable_kind::kVar;
        match Random::Index(r, 4) {
            0 => {
                kind = variable_kind::kLet;
            }
            1 => {
                kind = variable_kind::kConst;
            }
            _ => {}
        }
        if (*(*this).ctx_).depth > 0 && kind == variable_kind::kVar {
            kind = if Random::Coin(r) { variable_kind::kLet } else { variable_kind::kConst };
        }
        let name = Self::SharedName(this, kind, init);
        if name.empty() {
            return std::ptr::null_mut::<Statement>();
        }
        if kind == variable_kind::kVar
            && !(*(*this).ctx_).syntax.strict
            && Random::Chance(r, Tunable::call(kDeclareImplicitGlobalChance.p()))
            && Self::ImplicitGlobalAllowed(this, name)
        {
            // `x = init;` in sloppy code: x becomes a property of the global object.
            GenContext::Declare((*this).ctx_, name, type_, false);
            return ExprStmt(
                Self::tree(this),
                Assign(Self::tree(this), Id(Self::tree(this), name) as *mut Expression, init, assign_op::kAssign)
                    as *mut Expression,
            ) as *mut Statement;
        }
        GenContext::Declare((*this).ctx_, name, type_, kind == variable_kind::kConst);
        Declare(Self::tree(this), kind, name, init) as *mut Statement
    }
}

/// The shared names of Declare(), after Fuzzilli's small pool of custom
/// identifier names (NamedVariableGenerator, CodeGenerators.swift:1650).
pub static kSharedNames: rt::Const<[*const i8; 6]> =
    rt::Const::new([c"a".as_ptr(), c"b".as_ptr(), c"c".as_ptr(), c"d".as_ptr(), c"e".as_ptr(), c"f".as_ptr()]);

/// True if `node` contains an identifier named `name`.
pub unsafe fn Mentions(node: *const Node, mut name: basic_string_view<i8, char_traits_i8>) -> bool {
    let mut found = false;
    fast_Walk_Node_ptr_Lambda_ref_752_8550d::<Mentions_Lambda>(
        node as *mut Node,
        &mut Mentions_Lambda { name: &raw mut name, found: &raw mut found },
    );
    found
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mentions_Lambda {
    pub name: *mut basic_string_view<i8, char_traits_i8>,
    pub found: *mut bool,
}

impl Mentions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        if !id.is_null() && op_eq_i8_char_traits_i8_1((*id).name, *(*this).name) {
            *(*this).found = true;
        }
        !*(*this).found
    }
}

impl CodeGen {
    /// True if no variable of this mutation and no statement of this block
    /// uses `name`. With `hoists` (a `var`), the statements of the tree block
    /// count even inside nested generated code.
    pub unsafe fn NameIsFreeHere(this: *mut Self, name: basic_string_view<i8, char_traits_i8>, hoists: bool) -> bool {
        if (*(*this).ctx_).body_used || (hoists && (*(*this).ctx_).depth > 0) {
            return false;
        }
        // A variable of this mutation: it can be in the same block. In a nested
        // block, an outer variable can be used before or after Body().
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*v).name, name) && ((*(*this).ctx_).depth > 0 || (*v).binding.is_null()) {
                return false;
            }
        }
        // Earlier statements of this block in this mutation.
        if !(*(*this).ctx_).out.is_null() {
            let mut begin_2 = __Cr_vector_Statement_ptr_35b77::begin((*(*this).ctx_).out);
            let end_2 = __Cr_vector_Statement_ptr_35b77::end((*(*this).ctx_).out);
            while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_2, end_2) {
                let s = *begin_2.op_deref() as *const Statement;
                if Mentions(s as *const Node, name) {
                    return false;
                }
                __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_2);
            }
        }
        if !Builder_Slot::valid(&raw const (*(*this).ctx_).slot) || ((*(*this).ctx_).depth > 0 && !hoists) {
            // A block that this mutation makes: the tree has nothing in it.
            return true;
        }
        // The statements of the tree block, before and after the slot: a new
        // binding would capture their references.
        let mut begin_3 = __Cr_vector_Statement_ptr_35b77::begin((*(*this).ctx_).slot.list);
        let end_3 = __Cr_vector_Statement_ptr_35b77::end((*(*this).ctx_).slot.list);
        while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_3, end_3) {
            let s = *begin_3.op_deref() as *const Statement;
            if Mentions(s as *const Node, name) {
                return false;
            }
            __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_3);
        }
        true
    }

    /// Shared names of Declare(). This function returns a name of the shared
    /// pool for a declaration of `kind` with `init` at this position. It
    /// returns an empty name if such a declaration can be a SyntaxError. It
    /// also does so if the declaration can put a reference into a TDZ.
    pub unsafe fn SharedName(
        this: *mut Self,
        kind: VariableKind,
        init: *const Expression,
    ) -> basic_string_view<i8, char_traits_i8> {
        let name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
            *(kSharedNames.p() as *const *const i8)
                .add(Random::Index(Self::rng(this), size_of::<[*const i8; 6]>() / size_of::<*const i8>())),
        );
        let hoists = kind == variable_kind::kVar;
        // The case clauses of a switch share one scope. But each clause has a
        // context of its own, so a sibling clause can declare the name too.
        if (*(*this).ctx_).syntax.in_switch
            || Mentions(init as *const Node, name)
            || !Self::NameIsFreeHere(this, name, hoists)
        {
            return basic_string_view::<i8, char_traits_i8>::new();
        }
        if !Builder_Slot::valid(&raw const (*(*this).ctx_).slot) {
            return name;
        }
        // The tree scopes from the slot. `let x` and `const x` are SyntaxErrors
        // if the scope of the slot declares x (a parameter too). `var x` is a
        // SyntaxError if a block between the slot and the var scope declares x.
        // It is also a SyntaxError if the var scope has a lexical binding x.
        let analysis = Builder::scopes((*(*this).ctx_).builder);
        let here = ScopeAnalysis::ScopeOf(analysis, (*(*this).ctx_).slot.owner) as *const Scope;
        if !hoists && (*(*this).ctx_).depth == 0 && !here.is_null() && !(*here).parent.is_null() && ((*here).kind == scope_kind::kFunctionBody || (*(*here).parent).kind == scope_kind::kCatch) && container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_contains_string_view_string_view_ref_const_3528_9b0cd(&raw const (*(*here).parent).by_name.base.base, &raw const name) {
            // `function f(x = 1) { let x; }` and `catch (x) { let x; }`.
            return basic_string_view::<i8, char_traits_i8>::new();
        }
        let mut scope = here;
        while !scope.is_null() {
            let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_string_view_string_view_ref_const_3522_bc6dc(&raw const (*scope).by_name.base.base, &raw const name);
            if container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
                FlatHashMapPolicy_string_view_Binding_ptr,
                map_slot_type_string_view_Binding_ptr,
            >(
                &raw const it,
                &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::end_const::<
                    map_slot_type_string_view_Binding_ptr,
                >(&raw const (*scope).by_name.base.base),
            ) {
                if !hoists {
                    return if scope == here && (*(*this).ctx_).depth == 0 {
                        basic_string_view::<i8, char_traits_i8>::new()
                    } else {
                        name
                    };
                }
                let b = (*container_internal_raw_hash_set_const_iterator_3b3d9::<
                    FlatHashMapPolicy_string_view_Binding_ptr,
                    map_slot_type_string_view_Binding_ptr,
                >::op_arrow(&raw const it))
                .second as *const Binding;
                let var_like = (*b).kind == binding_kind::kVar
                    || (*b).kind == binding_kind::kParameter
                    || (*b).kind == binding_kind::kFunction;
                return if Scope::is_var_scope(scope) && var_like {
                    name
                } else {
                    basic_string_view::<i8, char_traits_i8>::new()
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
    pub unsafe fn ImplicitGlobalAllowed(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        // No binding of this name can be in scope. The assignment must create a
        // property of the global object. It must not store to a constant or into
        // the TDZ of a lexical binding.
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*v).name, name) {
                return false;
            }
        }
        if !Builder_Slot::valid(&raw const (*(*this).ctx_).slot) {
            return true;
        }
        let analysis = Builder::scopes((*(*this).ctx_).builder);
        let mut scope = ScopeAnalysis::ScopeOf(analysis, (*(*this).ctx_).slot.owner) as *const Scope;
        while !scope.is_null() {
            if container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_contains_string_view_string_view_ref_const_3528_9b0cd(&raw const (*scope).by_name.base.base, &raw const name) || Scope::is_dynamic(scope) {
                return false;
            }
            scope = (*scope).parent;
        }
        true
    }

    /// Statements for a nested body (function/loop), via the generator set.
    pub unsafe fn Body(
        ret: *mut __Cr_vector_Statement_ptr_35b77,
        this: *mut Self,
        nested: *mut GenContext,
        count: i32,
    ) {
        *ret = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(ret);
        if (*nested).depth > (*nested).max_depth {
            core::mem::forget(_body);
            return;
        }
        (*nested).out = ret;
        GeneratorSet::Generate((*(*this).ctx_).generators, nested, count, ret);
        (*nested).out = std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>();
        (*nested).body_used = true;
        core::mem::forget(_body);
    }
}

pub static kCallSpreadChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCallSpreadChance() {
    Tunable::ctor(
        kCallSpreadChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.call.spread_chance".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a call appends a spread of a visible array variable to its arguments".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCallTypedArgumentChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCallTypedArgumentChance() {
    Tunable::ctor(
        kCallTypedArgumentChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.call.typed_argument_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the argument for a typed parameter has the type of the parameter".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

impl CodeGen {
    /// Arguments for parameters of the given types: most arguments have the
    /// type of their parameter, the others have any type.
    pub unsafe fn ArgumentsFor(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        this: *mut Self,
        types: *const vector_JsType,
    ) {
        let r = Self::rng(this);
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(ret);
        __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(ret, vector_JsType::size(types));
        for type_ in rt::values(vector_JsType::begin_const(types).__i_, vector_JsType::end_const(types).__i_) {
            if type_ != js_type::kUnknown && Random::Chance(r, Tunable::call(kCallTypedArgumentChance.p())) {
                // A visible variable of the type first: it gives the same value (and
                // the same map) to each call.
                let id = Self::Variable(this, type_);
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    ret,
                    if !id.is_null() { id as *mut Expression } else { Self::Value(this, type_, 1) },
                );
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, Self::Value(this, js_type::kUnknown, 1));
            }
        }
        core::mem::forget(_args);
    }

    /// A call of `callee` with random arguments. If `callee` names a function
    /// with known parameter types (Builder::InfoOf), the arguments follow them.
    pub unsafe fn CallWithArguments(this: *mut Self, callee: *mut Expression, max_args: i32) -> *mut CallExpression {
        let mut info: *const BindingInfo = std::ptr::null::<BindingInfo>();
        let id = Node::As::<Identifier, { Identifier::kKind }>(callee as *mut Node);
        if !id.is_null() {
            info = Builder::InfoOf((*(*this).ctx_).builder, (*id).name);
        }
        let mut args = rt::room!(__Cr_vector_Expression_ptr_1a37f);
        if !info.is_null() && !vector_JsType::empty(&raw const (*info).parameters) {
            Self::ArgumentsFor(&raw mut args, this, &raw const (*info).parameters);
        } else {
            Self::Arguments_i32(&raw mut args, this, 0, max_args);
        }
        let _args = rt::guard(&raw mut args);
        if Random::Chance(Self::rng(this), Tunable::call(kCallSpreadChance.p())) {
            let id = Self::Variable(this, js_type::kArray);
            if !id.is_null() {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut args,
                    Spread(Self::tree(this), id as *mut Expression) as *mut Expression,
                );
            }
        }
        Call(
            Self::tree(this),
            callee,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
        )
    }
}

/// Expression and small-statement synthesis shared by all generators and by
/// the expression-level mutators. Everything is typed only by the coarse
/// JsType guesses; the V8 parser remains the validity oracle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGen {
    pub ctx_: *mut GenContext,
}

impl CodeGen {
    #[inline]
    pub unsafe fn new(ctx: *mut GenContext) -> Self { Self { ctx_: ctx } }

    #[inline]
    pub unsafe fn ctx(this: *mut Self) -> *mut GenContext { (*this).ctx_ }

    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { GenContext::tree((*this).ctx_) }

    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut Random { GenContext::rng((*this).ctx_) }

    #[inline]
    pub unsafe fn env(this: *mut Self) -> *const Environment { (*(*this).ctx_).env }

    /// Wraps an expression in a statement.
    #[inline]
    pub unsafe fn Stmt(this: *mut Self, e: *mut Expression) -> *mut Statement {
        ExprStmt(Self::tree(this), e) as *mut Statement
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGen_ExprDepthGuard {
    pub depth: *mut i32,
}

impl rt::Destroy for CodeGen_ExprDepthGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGen_ExprDepthGuard) { CodeGen_ExprDepthGuard::dtor(this) }
}

impl CodeGen_ExprDepthGuard {
    #[inline]
    pub unsafe fn new(c: *mut GenContext) -> Self {
        let this = Self { depth: &raw mut (*c).expr_depth };
        *this.depth = (*this.depth).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).depth = (*(*this).depth).wrapping_sub(1); }
}
