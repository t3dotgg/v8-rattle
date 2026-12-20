// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen_typed.cc

use crate::experimental::redline::core_::ast_builder::{
    Array, ArrowExpr, Call, CallMethod, Id, Member, New, Num, Object, Prop, Str,
};
use crate::experimental::redline::core_::builder::{JsType, js_type};
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, Environment, Iterable, arg_kind,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{Expression, Identifier, Node};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, CodeGen_ExprDepthGuard};
use crate::experimental::redline::generators::generator::GenContext;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair};
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, vector_8dc0, vector_BuiltinFunction,
    vector_BuiltinGlobal, vector_JsType, vector_OptionKey, vector_Variable, vector_const_BuiltinGlobal_ptr,
    vector_const_Variable_ptr, vector_string_view,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;

pub static kArgumentReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentReuseChance() {
    Tunable::ctor(kArgumentReuseChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.argument.reuse_chance".as_ptr(), __size_: 29, _of: std::marker::PhantomData }, 0.9, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a typed object argument is a visible variable of its type, if there is one (Fuzzilli: 0.9)".as_ptr(), __size_: 107, _of: std::marker::PhantomData });
}

pub static kArgumentReusePrimitiveChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentReusePrimitiveChance() {
    Tunable::ctor(
        kArgumentReusePrimitiveChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.reuse_primitive_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that an integer, index or length argument is a visible number variable, if there is one"
                    .as_ptr(),
            __size_: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentOptionalStopChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentOptionalStopChance() {
    Tunable::ctor(
        kArgumentOptionalStopChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.optional_stop_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a typed call stops at an optional parameter (Fuzzilli: 0.5)".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentMaxRestValues: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentMaxRestValues() {
    Tunable::ctor(
        kArgumentMaxRestValues.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.max_rest_values".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most values that a rest parameter takes".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentIndexMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentIndexMax() {
    Tunable::ctor(
        kArgumentIndexMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.index_max".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of a new index argument".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentLengthMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentLengthMax() {
    Tunable::ctor(
        kArgumentLengthMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.length_max".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        16.0,
        0.0,
        4096.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of a new length or count argument".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentBoundaryChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentBoundaryChance() {
    Tunable::ctor(
        kArgumentBoundaryChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.boundary_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a new index or length argument is an interesting integer instead of a small one"
                    .as_ptr(),
            __size_: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentRangeEdgeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentRangeEdgeChance() {
    Tunable::ctor(
        kArgumentRangeEdgeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.range_edge_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.01,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a new range argument is one past the end of its range".as_ptr(),
            __size_: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentCallbackVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentCallbackVariableChance() {
    Tunable::ctor(
        kArgumentCallbackVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.callback_variable_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callback argument is a visible function variable instead of a new arrow"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentEnumInvalidChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentEnumInvalidChance() {
    Tunable::ctor(
        kArgumentEnumInvalidChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.enum_invalid_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.02,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an enum argument is a random string that the builtin rejects".as_ptr(),
            __size_: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentOptionKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentOptionKeyChance() {
    Tunable::ctor(
        kArgumentOptionKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.option_key_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an options bag has each key".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentIterableMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentIterableMaxElements() {
    Tunable::ctor(
        kArgumentIterableMaxElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.iterable_max_elements".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements of a new iterable argument".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentTypedArrayMinLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentTypedArrayMinLength() {
    Tunable::ctor(
        kArgumentTypedArrayMinLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.typed_array_min_length".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"smallest length of a new typed array argument".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentTypedArrayMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentTypedArrayMaxLength() {
    Tunable::ctor(
        kArgumentTypedArrayMaxLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.typed_array_max_length".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        16.0,
        1.0,
        4096.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest length of a new typed array argument".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentMaxDepth() {
    Tunable::ctor(
        kArgumentMaxDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.argument.max_depth".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"nesting depth at which typed arguments stop making new instances".as_ptr(),
            __size_: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArgumentFactoryChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArgumentFactoryChance() {
    Tunable::ctor(kArgumentFactoryChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.argument.factory_chance".as_ptr(), __size_: 31, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a new instance comes from a static factory of the model (Temporal.PlainDate.from) instead of `new`".as_ptr(), __size_: 115, _of: std::marker::PhantomData });
}

pub static kTypedReceiverRecentChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTypedReceiverRecentChance() {
    Tunable::ctor(
        kTypedReceiverRecentChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.typed_receiver.recent_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a typed receiver is one of the 4 most recent typed variables".as_ptr(),
            __size_: 77,
            _of: std::marker::PhantomData,
        },
    );
}

/// True for the types whose values are objects that the model knows well
/// enough to pick them as typed arguments with the high reuse probability.
pub unsafe fn IsObjectKind(type_: JsType) -> bool {
    match type_ {
        js_type::kUnknown
        | js_type::kNumber
        | js_type::kString
        | js_type::kBoolean
        | js_type::kBigInt
        | js_type::kSymbol
        | js_type::kNullish => false,
        _ => true,
    }
}

impl CodeGen {
    /// `Name`, or `A.B` for a dotted global of the model (`Temporal.PlainDate`).
    pub unsafe fn GlobalPath(this: *mut Self, path: basic_string_view<i8, char_traits_i8>) -> *mut Expression {
        let mut dot = path.find(b'.' as i8, 0);
        let mut e = Id(Self::tree(this), path.__Cr_substr_usize_usize_const_620df(0, dot)) as *mut Expression;
        while dot != usize::MAX {
            let next = path.find(b'.' as i8, dot.wrapping_add(1));
            let part = path.__Cr_substr_usize_usize_const_620df(
                dot.wrapping_add(1),
                if next == usize::MAX { usize::MAX } else { next.wrapping_sub(dot).wrapping_sub(1) },
            );
            e = Member(Self::tree(this), e, part) as *mut Expression;
            dot = next;
        }
        e
    }

    /// A visible variable whose type has methods of its own in the model (not
    /// a plain object or function), or nullptr.
    pub unsafe fn TypedReceiver(this: *mut Self) -> *mut Identifier {
        let mut candidates = vector_const_Variable_ptr::new();
        let _candidates = rt::guard(&raw mut candidates);
        for v in rt::each(
            vector_Variable::begin(&raw mut (*(*this).ctx_).visible).__i_,
            vector_Variable::end(&raw mut (*(*this).ctx_).visible).__i_,
        ) {
            match (*v).type_ {
                js_type::kUnknown
                | js_type::kObject
                | js_type::kFunction
                | js_type::kClass
                | js_type::kNullish
                | js_type::kBoolean => continue,
                _ => {}
            }
            let bt = Environment::ForType(Self::env(this), (*v).type_);
            if !bt.is_null() && !vector_BuiltinFunction::empty(&raw const (*bt).methods) {
                vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
            }
        }
        if vector_const_Variable_ptr::empty(&raw const candidates) {
            return std::ptr::null_mut::<Identifier>();
        }
        let r = Self::rng(this);
        let index: usize = if Random::Chance(r, Tunable::call(kTypedReceiverRecentChance.p())) {
            Random::Index(r, vector_const_Variable_ptr::size(&raw const candidates).min(4))
        } else {
            Random::Index(r, vector_const_Variable_ptr::size(&raw const candidates))
        };
        Id(Self::tree(this), (**vector_const_Variable_ptr::op_index(&raw mut candidates, index)).name)
    }

    /// Values for a typed parameter list. The list can stop at an optional
    /// parameter, and a rest parameter takes 0 to 2 values.
    pub unsafe fn ArgumentsFor_span_const_ArgSpec(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        this: *mut Self,
        params: __Cr_span_af3c9<ArgSpec, *const ArgSpec>,
        depth: i32,
    ) {
        let r = Self::rng(this);
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(ret);
        for spec_ in rt::each(params.begin().__i_, params.__Cr_end_const_2c54d().__i_) {
            if (*spec_).optional && Random::Chance(r, Tunable::call(kArgumentOptionalStopChance.p())) {
                break;
            }
            if (*spec_).rest {
                let n = Random::Range(r, 0, Tunable::AsInt(kArgumentMaxRestValues.p()) as isize) as i32;
                for _ in 0..n {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        ret,
                        Self::ArgumentFor(this, spec_, depth),
                    );
                }
                break;
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, Self::ArgumentFor(this, spec_, depth));
        }
        core::mem::forget(_args);
    }

    // --- typed builtin arguments (Fuzzilli: findOrGenerateArguments and
    // generateTypeInternal, ProgramBuilder.swift:709-1084) ----------------------

    /// A value for one typed parameter: a visible variable of the kind, or a
    /// new value of the kind. A new value can be an enum string, an options
    /// bag, or an instance that its typed constructor makes.
    pub unsafe fn ArgumentFor(this: *mut Self, spec_: *const ArgSpec, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        let r = Self::rng(this);
        let mut t = Self::tree(this);
        if Self::TooDeep(this) || depth > Tunable::AsInt(kArgumentMaxDepth.p()) {
            if Self::TooDeep(this) && (*spec_).kind == arg_kind::kIterable && (*spec_).type_ == js_type::kPromise {
                return {
                    let mut t_3 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                    Array(t, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [CallMethod(
                                        t,
                                        Id(
                                            t,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"Promise".as_ptr(),
                                                __size_: 7,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"resolve".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_2.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_3 = [Num(t, 0.0) as *mut Expression];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_2.live()
                                        },
                                    ) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    }) as *mut Expression
                };
            }
            // Deep enough: a simple value of the coarse type ends the recursion.
            let type_: JsType = if (*spec_).kind == arg_kind::kInstance || (*spec_).kind == arg_kind::kValue {
                (*spec_).type_
            } else {
                js_type::kUnknown
            };
            let id = Self::Variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
            return Num(t, 0.0) as *mut Expression;
        }
        let small = CodeGen_ArgumentFor_Lambda { r, this_: this, t: &raw mut t };
        match (*spec_).kind {
            arg_kind::kAny => return Self::Value(this, js_type::kUnknown, depth),
            arg_kind::kValue => {
                if IsObjectKind((*spec_).type_) && Random::Chance(r, Tunable::call(kArgumentReuseChance.p())) {
                    let id = Self::Variable(this, (*spec_).type_);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                return Self::Value(this, (*spec_).type_, depth);
            }
            arg_kind::kInteger | arg_kind::kIndex | arg_kind::kLength => {
                if Random::Chance(r, Tunable::call(kArgumentReusePrimitiveChance.p())) {
                    let id = Self::Variable(this, js_type::kNumber);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                if (*spec_).kind == arg_kind::kInteger {
                    return Self::Integer(this);
                }
                return CodeGen_ArgumentFor_Lambda::call(
                    &raw const small,
                    if (*spec_).kind == arg_kind::kIndex {
                        Tunable::AsInt(kArgumentIndexMax.p())
                    } else {
                        Tunable::AsInt(kArgumentLengthMax.p())
                    },
                );
            }
            arg_kind::kRange => {
                let mut value = Random::Range(r, (*spec_).min as isize, (*spec_).max as isize);
                if Random::Chance(r, Tunable::call(kArgumentRangeEdgeChance.p())) {
                    value = if Random::Coin(r) {
                        ((*spec_).min as isize).wrapping_sub(1)
                    } else {
                        ((*spec_).max as isize).wrapping_add(1)
                    };
                }
                return Num(t, value as f64) as *mut Expression;
            }
            arg_kind::kIterable => {
                if Random::Chance(r, Tunable::call(kArgumentReuseChance.p())) {
                    let id = Self::Variable(this, js_type::kArray);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                let mut elements = __Cr_vector_Expression_ptr_1a37f::new();
                let _elements = rt::guard(&raw mut elements);
                let mut n = Random::Range(r, 0, Tunable::AsInt(kArgumentIterableMaxElements.p()) as isize) as i32;
                if (*spec_).type_ == js_type::kPromise && n == 0 {
                    n = 1; // Promise.any([]) rejects, and nothing handles it.
                }
                for _ in 0..n {
                    let mut e = Self::Value(
                        this,
                        if (*spec_).type_ == js_type::kPromise { js_type::kUnknown } else { (*spec_).type_ },
                        depth.wrapping_add(1),
                    );
                    if (*spec_).type_ == js_type::kPromise && Random::Coin(r) {
                        // Promises and plain values for the combinators.
                        {
                            let mut t_6 = rt::room!([*mut Expression; 1]);
                            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                            e = CallMethod(
                                t,
                                Id(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Promise".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                ) as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"resolve".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_5.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_6 = [e];
                                                &raw const t_6
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_5.live()
                                },
                            ) as *mut Expression;
                        }
                    }
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut elements, e);
                }
                let array =
                    Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements)).0)
                        as *mut Expression;
                match Random::Index(r, 6) {
                    0 => {
                        return {
                            let mut t_8 = rt::room!([*mut Expression; 1]);
                            rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                            New(
                                t,
                                Id(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Set".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ) as *mut Expression,
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_7.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_8 = [array];
                                                &raw const t_8
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_7.live()
                                },
                            ) as *mut Expression
                        };
                    }
                    1 => {
                        return CallMethod(
                            t,
                            array,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"values".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                        ) as *mut Expression;
                    }
                    _ => return array,
                }
            }
            arg_kind::kCallback => {
                if Random::Chance(r, Tunable::call(kArgumentCallbackVariableChance.p())) {
                    let id = Self::Variable(this, js_type::kFunction);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                rt::local!(nested, GenContext);
                GenContext::Nested(nested, (*this).ctx_, true, true, false, false);
                let _nested = rt::guard(nested);
                rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
                Self::Parameters(
                    params,
                    this,
                    nested,
                    (*spec_).min,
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
                let callback = ArrowExpr(
                    t,
                    &mut rt::scoped(vector_string_view::new()).0,
                    Self::Expression(&raw mut inner, 2),
                    false,
                );
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
                    &raw mut (*callback).base_FunctionData.params,
                    params,
                );
                return callback as *mut Expression;
            }
            arg_kind::kOptions => {
                let bag = Environment::Options(Self::env(this), (*spec_).name);
                if bag.is_null() {
                    return Self::ObjectLiteral(this, depth);
                }
                rt::local!(chosen, vector_bool);
                vector_bool::ctor_bool_ref(chosen, vector_OptionKey::size(&raw const (*bag).keys), &false);
                let _chosen = rt::guard(chosen);
                let mut count: i32 = 0;
                let mut i: usize = 0;
                while i < vector_bool::size(chosen) {
                    if (*vector_OptionKey::op_index_const(&raw const (*bag).keys, i)).required
                        || Random::Chance(r, Tunable::call(kArgumentOptionKeyChance.p()))
                    {
                        __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(chosen, i), true);
                        count = count.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                while count < (*bag).min_keys && count < vector_bool::size(chosen) as i32 {
                    let mut i = Random::Index(r, vector_bool::size(chosen));
                    if !vector_bool::op_index(chosen, i).to_bool() {
                        __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(chosen, i), true);
                        count = count.wrapping_add(1);
                    }
                }
                let mut properties = __Cr_vector_Node_ptr_bfb49::new();
                let _properties = rt::guard(&raw mut properties);
                let mut i: usize = 0;
                while i < vector_bool::size(chosen) {
                    if vector_bool::op_index(chosen, i).to_bool() {
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut properties,
                            Prop(
                                t,
                                (*vector_OptionKey::op_index_const(&raw const (*bag).keys, i)).key,
                                Self::ArgumentFor(
                                    this,
                                    &raw const (*vector_OptionKey::op_index_const(&raw const (*bag).keys, i)).value,
                                    depth.wrapping_add(1),
                                ),
                            ) as *mut Node,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                return Object(t, &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut properties)).0)
                    as *mut Expression;
            }
            arg_kind::kEnum => {
                let list = Environment::Enum(Self::env(this), (*spec_).name);
                if list.is_null()
                    || vector_string_view::empty(&raw const (*list).values)
                    || Random::Chance(r, Tunable::call(kArgumentEnumInvalidChance.p()))
                {
                    return Self::String_(this);
                }
                return Str(t, *Random::Pick::<basic_string_view<i8, char_traits_i8>>(r, &raw const (*list).values))
                    as *mut Expression;
            }
            arg_kind::kInstance => {
                if Random::Chance(r, Tunable::call(kArgumentReuseChance.p())) {
                    let id = Self::Variable(this, (*spec_).type_);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                let mut e = Self::Instance(this, (*spec_).type_, depth.wrapping_add(1));
                if !e.is_null() {
                    return e;
                }
                return Self::Value(this, (*spec_).type_, depth);
            }
            _ => {}
        }
        Self::Value(this, js_type::kUnknown, depth)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGen_ArgumentFor_Lambda {
    pub r: *mut Random,
    pub this_: *mut CodeGen,
    pub t: *mut *mut Tree,
}

impl CodeGen_ArgumentFor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, max: i32) -> *mut Expression {
        if Random::Chance((*this).r, Tunable::call(kArgumentBoundaryChance.p())) {
            return CodeGen::Integer((*this).this_);
        }
        Num(*(*this).t, Random::Range((*this).r, 0, max as isize) as f64) as *mut Expression
    }
}

impl CodeGen {
    /// A new object of a builtin type of the model (`new DataView(buf)`,
    /// `Temporal.PlainDate.from(...)`, `[].values()`), or nullptr.
    pub unsafe fn Instance(this: *mut Self, type_: JsType, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(CodeGen_ExprDepthGuard::new((*this).ctx_));
        if Self::TooDeep(this) {
            return std::ptr::null_mut::<Expression>();
        }
        let r = Self::rng(this);
        let t = Self::tree(this);
        match type_ {
            js_type::kIterator => {
                // Iterator is abstract: take the iterator of an iterable.
                let source = Self::ArgumentFor(this, &Iterable(js_type::kUnknown), depth);
                return {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                    rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                    (if Random::Coin(r) {
                        CallMethod(
                            t,
                            Id(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"Iterator".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"from".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_1.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_2 = [source];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                        )
                    } else {
                        CallMethod(
                            t,
                            Self::ArrayLiteral(this, depth),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"values".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                            {
                                *t_3.p() = __Cr_vector_Expression_ptr_1a37f::new();
                                t_3.live()
                            },
                        )
                    }) as *mut Expression
                };
            }
            js_type::kTypedArray => {
                // An integer element type, so that Atomics accepts it.
                let kind =
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[
                                c"Int8Array".as_ptr(),
                                c"Uint8Array".as_ptr(),
                                c"Int16Array".as_ptr(),
                                c"Uint16Array".as_ptr(),
                                c"Int32Array".as_ptr(),
                                c"Uint32Array".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size_: 6,
                        },
                    ));
                return {
                    let mut t_5 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                    New(t, Id(t, kind) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_5 = [Num(
                                        t,
                                        Random::Range(
                                            r,
                                            Tunable::AsInt(kArgumentTypedArrayMinLength.p()) as isize,
                                            Tunable::AsInt(kArgumentTypedArrayMaxLength.p()) as isize,
                                        ) as f64,
                                    ) as *mut Expression];
                                    &raw const t_5
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_4.live()
                    }) as *mut Expression
                };
            }
            js_type::kArray => return Self::ArrayLiteral(this, depth),
            js_type::kUnknown
            | js_type::kNumber
            | js_type::kString
            | js_type::kBoolean
            | js_type::kBigInt
            | js_type::kSymbol
            | js_type::kNullish
            | js_type::kRegExp
            | js_type::kObject
            | js_type::kFunction => return Self::Value(this, type_, depth),
            _ => {}
        }
        // A static factory that returns the type (Temporal.PlainDate.from(..),
        // Temporal.Now.instant()), or a typed constructor.
        if Random::Chance(r, Tunable::call(kArgumentFactoryChance.p())) {
            let mut factories = vector_8dc0::new();
            let _factories = rt::guard(&raw mut factories);
            let range_1 = Environment::globals(Self::env(this));
            for g in
                rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_)
            {
                for f in rt::each(
                    vector_BuiltinFunction::begin_const(&raw const (*g).static_methods).__i_,
                    vector_BuiltinFunction::end_const(&raw const (*g).static_methods).__i_,
                ) {
                    if (*f).result == type_ && !(*f).params.empty() {
                        vector_8dc0::__Cr_push_back_T_780bf(
                            &raw mut factories,
                            pair::<*const BuiltinGlobal, *const BuiltinFunction>::__Cr_new_T_T_155_a811d(g, f),
                        );
                    }
                }
            }
            if !vector_8dc0::empty(&raw const factories) {
                let parts = Random::Pick_83::<pair<*const BuiltinGlobal, *const BuiltinFunction>>(r, &raw mut factories)
                    as *const pair<*const BuiltinGlobal, *const BuiltinFunction>;
                let g = __Cr_get_T_604_b0417::<*const BuiltinGlobal, *const BuiltinFunction>(parts);
                let f = __Cr_get_T_604_94f2d::<*const BuiltinGlobal, *const BuiltinFunction>(parts);
                return {
                    rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
                    Call(t, Member(t, Self::GlobalPath(this, (**g).name), (**f).name) as *mut Expression, {
                        Self::ArgumentsFor_span_const_ArgSpec(t_6.p(), this, (**f).params, depth);
                        t_6.live()
                    }) as *mut Expression
                };
            }
        }
        rt::local!(constructors, vector_const_BuiltinGlobal_ptr);
        Environment::ConstructorsOf(constructors, Self::env(this), type_);
        let _constructors = rt::guard(constructors);
        if vector_const_BuiltinGlobal_ptr::empty(constructors) {
            return std::ptr::null_mut::<Expression>();
        }
        let g = *Random::Pick_83::<*const BuiltinGlobal>(r, constructors);
        if (*g).params.empty() {
            let f = BuiltinFunction {
                name: (*g).name,
                min_args: (*g).min_args,
                max_args: (*g).max_args,
                result: (*g).instance_type,
                args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
                params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d(),
            };
            return {
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                New(t, Self::GlobalPath(this, (*g).name), {
                    Self::Arguments(t_7.p(), this, &raw const f);
                    t_7.live()
                }) as *mut Expression
            };
        }
        {
            rt::temp!(t_8, __Cr_vector_Expression_ptr_1a37f);
            New(t, Self::GlobalPath(this, (*g).name), {
                Self::ArgumentsFor_span_const_ArgSpec(t_8.p(), this, (*g).params, depth);
                t_8.live()
            }) as *mut Expression
        }
    }
}
