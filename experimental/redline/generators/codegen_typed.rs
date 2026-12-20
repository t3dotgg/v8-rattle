// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen_typed.cc

use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    arrow_expr, call, call_method, id, make, member, num, object, prop, str_,
};
use crate::experimental::redline::core_::builder::JsType;
use crate::experimental::redline::core_::environment::{
    ArgKind, ArgSpec, BuiltinFunction, BuiltinGlobal, Environment, iterable,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{Expression, Identifier, Node};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, ExprDepthGuard};
use crate::experimental::redline::generators::generator::GenContext;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::span;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorBuiltinFunction, VectorBuiltinGlobalAllocator, VectorBuiltinGlobalPtrAllocator,
    VectorBuiltinGlobalPtrPairAllocator, VectorExpressionPtrAllocator, VectorJsType, VectorNodePtrAllocator,
    VectorOptionKey, VectorStringViewAllocator, VectorVariableAllocator, VectorVariablePtrAllocator,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;

pub static ARGUMENT_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_reuse_chance() {
    Tunable::construct(ARGUMENT_REUSE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.argument.reuse_chance".as_ptr(), __size: 29, _of: std::marker::PhantomData }, 0.9, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a typed object argument is a visible variable of its type, if there is one (Fuzzilli: 0.9)".as_ptr(), __size: 107, _of: std::marker::PhantomData });
}

pub static ARGUMENT_REUSE_PRIMITIVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_reuse_primitive_chance() {
    Tunable::construct(
        ARGUMENT_REUSE_PRIMITIVE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.reuse_primitive_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that an integer, index or length argument is a visible number variable, if there is one"
                    .as_ptr(),
            __size: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_OPTIONAL_STOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_optional_stop_chance() {
    Tunable::construct(
        ARGUMENT_OPTIONAL_STOP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.optional_stop_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a typed call stops at an optional parameter (Fuzzilli: 0.5)".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_MAX_REST_VALUES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_max_rest_values() {
    Tunable::construct(
        ARGUMENT_MAX_REST_VALUES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.max_rest_values".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most values that a rest parameter takes".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_INDEX_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_index_max() {
    Tunable::construct(
        ARGUMENT_INDEX_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.index_max".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of a new index argument".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_LENGTH_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_length_max() {
    Tunable::construct(
        ARGUMENT_LENGTH_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.length_max".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        16.0,
        0.0,
        4096.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of a new length or count argument".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_BOUNDARY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_boundary_chance() {
    Tunable::construct(
        ARGUMENT_BOUNDARY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.boundary_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new index or length argument is an interesting integer instead of a small one"
                .as_ptr(),
            __size: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_RANGE_EDGE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_range_edge_chance() {
    Tunable::construct(
        ARGUMENT_RANGE_EDGE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.range_edge_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.01,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new range argument is one past the end of its range".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_CALLBACK_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_callback_variable_chance() {
    Tunable::construct(
        ARGUMENT_CALLBACK_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.callback_variable_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callback argument is a visible function variable instead of a new arrow"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_ENUM_INVALID_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_enum_invalid_chance() {
    Tunable::construct(
        ARGUMENT_ENUM_INVALID_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.enum_invalid_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.02,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an enum argument is a random string that the builtin rejects".as_ptr(),
            __size: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_OPTION_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_option_key_chance() {
    Tunable::construct(
        ARGUMENT_OPTION_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.option_key_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an options bag has each key".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_ITERABLE_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_iterable_max_elements() {
    Tunable::construct(
        ARGUMENT_ITERABLE_MAX_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.iterable_max_elements".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements of a new iterable argument".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_TYPED_ARRAY_MIN_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_typed_array_min_length() {
    Tunable::construct(
        ARGUMENT_TYPED_ARRAY_MIN_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.typed_array_min_length".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest length of a new typed array argument".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_TYPED_ARRAY_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_typed_array_max_length() {
    Tunable::construct(
        ARGUMENT_TYPED_ARRAY_MAX_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.typed_array_max_length".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        16.0,
        1.0,
        4096.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest length of a new typed array argument".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_max_depth() {
    Tunable::construct(
        ARGUMENT_MAX_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.argument.max_depth".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"nesting depth at which typed arguments stop making new instances".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARGUMENT_FACTORY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_factory_chance() {
    Tunable::construct(ARGUMENT_FACTORY_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.argument.factory_chance".as_ptr(), __size: 31, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a new instance comes from a static factory of the model (Temporal.PlainDate.from) instead of `new`".as_ptr(), __size: 115, _of: std::marker::PhantomData });
}

pub static TYPED_RECEIVER_RECENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_receiver_recent_chance() {
    Tunable::construct(
        TYPED_RECEIVER_RECENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.typed_receiver.recent_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a typed receiver is one of the 4 most recent typed variables".as_ptr(),
            __size: 77,
            _of: std::marker::PhantomData,
        },
    );
}

/// True for the types whose values are objects that the model knows well
/// enough to pick them as typed arguments with the high reuse probability.
pub unsafe fn is_object_kind(type_: JsType) -> bool {
    match type_ {
        JsType::Unknown
        | JsType::Number
        | JsType::String
        | JsType::Boolean
        | JsType::BigInt
        | JsType::Symbol
        | JsType::Nullish => false,
        _ => true,
    }
}

impl CodeGen {
    /// `Name`, or `A.B` for a dotted global of the model (`Temporal.PlainDate`).
    pub unsafe fn global_path(this: *mut Self, path: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
        let mut dot = path.find_i8(b'.' as i8, 0);
        let mut e = id(Self::tree(this), path.substr_i8(0, dot)) as *mut Expression;
        while dot != usize::MAX {
            let next = path.find_i8(b'.' as i8, dot + 1);
            let part = path.substr_i8(
                dot + 1,
                if next == usize::MAX { usize::MAX } else { next.wrapping_sub(dot).wrapping_sub(1) },
            );
            e = member(Self::tree(this), e, part) as *mut Expression;
            dot = next;
        }
        e
    }

    /// A visible variable whose type has methods of its own in the model (not
    /// a plain object or function), or nullptr.
    pub unsafe fn typed_receiver(this: *mut Self) -> *mut Identifier {
        rt::scoped!(VectorVariablePtrAllocator, candidates = VectorVariablePtrAllocator::new());
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*(*this).ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*(*this).ctx).visible).__i,
        ) {
            match (*v).type_ {
                JsType::Unknown
                | JsType::Object
                | JsType::Function
                | JsType::Class
                | JsType::Nullish
                | JsType::Boolean => continue,
                _ => {}
            }
            let bt = Environment::for_type(Self::env(this), (*v).type_);
            if !bt.is_null() && !VectorBuiltinFunction::empty(&raw const (*bt).methods) {
                VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
            }
        }
        if VectorVariablePtrAllocator::empty(&raw const candidates) {
            return std::ptr::null_mut::<Identifier>();
        }
        let r = Self::rng(this);
        let index: usize = if Random::chance(r, Tunable::call(TYPED_RECEIVER_RECENT_CHANCE.p())) {
            Random::index(r, VectorVariablePtrAllocator::size(&raw const candidates).min(4))
        } else {
            Random::index(r, VectorVariablePtrAllocator::size(&raw const candidates))
        };
        id(Self::tree(this), (**VectorVariablePtrAllocator::index(&raw mut candidates, index)).name)
    }

    /// Values for a typed parameter list. The list can stop at an optional
    /// parameter, and a rest parameter takes 0 to 2 values.
    pub unsafe fn arguments_for_arg_spec(
        ret: *mut VectorExpressionPtrAllocator,
        this: *mut Self,
        params: span<ArgSpec, *const ArgSpec>,
        depth: i32,
    ) {
        let r = Self::rng(this);
        *ret = VectorExpressionPtrAllocator::new();
        let _args = rt::guard(ret);
        for spec_ in rt::each(params.begin().__i, params.end().__i) {
            if (*spec_).optional && Random::chance(r, Tunable::call(ARGUMENT_OPTIONAL_STOP_CHANCE.p())) {
                break;
            }
            if (*spec_).rest {
                let n = Random::range(r, 0, Tunable::as_int(ARGUMENT_MAX_REST_VALUES.p()) as isize) as i32;
                for _ in 0..n {
                    VectorExpressionPtrAllocator::push_back_move_move(ret, Self::argument_for(this, spec_, depth));
                }
                break;
            }
            VectorExpressionPtrAllocator::push_back_move_move(ret, Self::argument_for(this, spec_, depth));
        }
        core::mem::forget(_args);
    }

    // --- typed builtin arguments (Fuzzilli: findOrGenerateArguments and
    // generateTypeInternal, ProgramBuilder.swift:709-1084) ----------------------

    /// A value for one typed parameter: a visible variable of the kind, or a
    /// new value of the kind. A new value can be an enum string, an options
    /// bag, or an instance that its typed constructor makes.
    pub unsafe fn argument_for(this: *mut Self, spec_: *const ArgSpec, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        let r = Self::rng(this);
        let mut t = Self::tree(this);
        if Self::too_deep(this) || depth > Tunable::as_int(ARGUMENT_MAX_DEPTH.p()) {
            if Self::too_deep(this)
                && matches!((*spec_).kind, ArgKind::Iterable)
                && matches!((*spec_).type_, JsType::Promise)
            {
                return {
                    let mut t_3 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_5, VectorExpressionPtrAllocator);
                    ast_builder::array(t, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_4 = [call_method(
                                        t,
                                        ast_builder::id(
                                            t,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"Promise".as_ptr(),
                                                __size: 7,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"resolve".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_2.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_3 = [num(t, 0.0) as *mut Expression];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 1,
                                                },
                                            );
                                            t_2.live()
                                        },
                                    ) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    }) as *mut Expression
                };
            }
            // Deep enough: a simple value of the coarse type ends the recursion.
            let type_: JsType = if matches!((*spec_).kind, ArgKind::Instance | ArgKind::Value) {
                (*spec_).type_
            } else {
                JsType::Unknown
            };
            let id = Self::variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
            return num(t, 0.0) as *mut Expression;
        }
        let small = ArgumentForClosure { r, this_: this, t: &raw mut t };
        match (*spec_).kind {
            ArgKind::Any => Self::value(this, JsType::Unknown, depth),
            ArgKind::Value => {
                if is_object_kind((*spec_).type_) && Random::chance(r, Tunable::call(ARGUMENT_REUSE_CHANCE.p())) {
                    let id = Self::variable(this, (*spec_).type_);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                Self::value(this, (*spec_).type_, depth)
            }
            ArgKind::Integer | ArgKind::Index | ArgKind::Length => {
                if Random::chance(r, Tunable::call(ARGUMENT_REUSE_PRIMITIVE_CHANCE.p())) {
                    let id = Self::variable(this, JsType::Number);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                if matches!((*spec_).kind, ArgKind::Integer) {
                    return Self::integer(this);
                }
                ArgumentForClosure::call(
                    &raw const small,
                    if matches!((*spec_).kind, ArgKind::Index) {
                        Tunable::as_int(ARGUMENT_INDEX_MAX.p())
                    } else {
                        Tunable::as_int(ARGUMENT_LENGTH_MAX.p())
                    },
                )
            }
            ArgKind::Range => {
                let mut value = Random::range(r, (*spec_).min as isize, (*spec_).max as isize);
                if Random::chance(r, Tunable::call(ARGUMENT_RANGE_EDGE_CHANCE.p())) {
                    value = if Random::coin(r) { (*spec_).min as isize - 1 } else { (*spec_).max as isize + 1 };
                }
                num(t, value as f64) as *mut Expression
            }
            ArgKind::Iterable => {
                if Random::chance(r, Tunable::call(ARGUMENT_REUSE_CHANCE.p())) {
                    let id = Self::variable(this, JsType::Array);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
                let mut n = Random::range(r, 0, Tunable::as_int(ARGUMENT_ITERABLE_MAX_ELEMENTS.p()) as isize) as i32;
                if matches!((*spec_).type_, JsType::Promise) && n == 0 {
                    n = 1; // Promise.any([]) rejects, and nothing handles it.
                }
                for _ in 0..n {
                    let mut e = Self::value(
                        this,
                        if matches!((*spec_).type_, JsType::Promise) { JsType::Unknown } else { (*spec_).type_ },
                        depth.wrapping_add(1),
                    );
                    if matches!((*spec_).type_, JsType::Promise) && Random::coin(r) {
                        // Promises and plain values for the combinators.
                        {
                            let mut t_2 = rt::room!([*mut Expression; 1]);
                            rt::temp!(t_5, VectorExpressionPtrAllocator);
                            e = call_method(
                                t,
                                ast_builder::id(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Promise".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                ) as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"resolve".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [e];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_5.live()
                                },
                            ) as *mut Expression;
                        }
                    }
                    VectorExpressionPtrAllocator::push_back(&raw mut elements, e);
                }
                let array =
                    ast_builder::array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0)
                        as *mut Expression;
                match Random::index(r, 6) {
                    0 => {
                        let mut t_2 = rt::room!([*mut Expression; 1]);
                        rt::temp!(t_3, VectorExpressionPtrAllocator);
                        make(
                            t,
                            ast_builder::id(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Set".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [array];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                        ) as *mut Expression
                    }
                    1 => call_method(
                        t,
                        array,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"values".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                    ) as *mut Expression,
                    _ => array,
                }
            }
            ArgKind::Callback => {
                if Random::chance(r, Tunable::call(ARGUMENT_CALLBACK_VARIABLE_CHANCE.p())) {
                    let id = Self::variable(this, JsType::Function);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                rt::object!(nested = GenContext::nested((*this).ctx, true, true, false, false));
                rt::object!(
                    VectorExpressionPtrAllocator,
                    params = Self::parameters(
                        this,
                        nested,
                        (*spec_).min,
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
                    t,
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    Self::expression(&raw mut inner, 2),
                    false,
                );
                VectorExpressionPtrAllocator::assign_move(&raw mut (*callback).base_function_data.params, params);
                callback as *mut Expression
            }
            ArgKind::Options => {
                let bag = Environment::options(Self::env(this), (*spec_).name);
                if bag.is_null() {
                    return Self::object_literal(this, depth);
                }
                rt::object!(
                    chosen =
                        VectorBoolAllocator::construct_with_x(VectorOptionKey::size(&raw const (*bag).keys), &false)
                );
                let mut count: i32 = 0;
                let mut i: usize = 0;
                while i < VectorBoolAllocator::size(chosen) {
                    if (*VectorOptionKey::index_const(&raw const (*bag).keys, i)).required
                        || Random::chance(r, Tunable::call(ARGUMENT_OPTION_KEY_CHANCE.p()))
                    {
                        __bit_reference::<VectorBoolAllocator>::assign(
                            &mut VectorBoolAllocator::index(chosen, i),
                            true,
                        );
                        count = count.wrapping_add(1);
                    }
                    i += 1;
                }
                while count < (*bag).min_keys && count < VectorBoolAllocator::size(chosen) as i32 {
                    let mut i = Random::index(r, VectorBoolAllocator::size(chosen));
                    if !VectorBoolAllocator::index(chosen, i).to_bool() {
                        __bit_reference::<VectorBoolAllocator>::assign(
                            &mut VectorBoolAllocator::index(chosen, i),
                            true,
                        );
                        count += 1;
                    }
                }
                rt::scoped!(VectorNodePtrAllocator, properties = VectorNodePtrAllocator::new());
                let mut i: usize = 0;
                while i < VectorBoolAllocator::size(chosen) {
                    if VectorBoolAllocator::index(chosen, i).to_bool() {
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut properties,
                            prop(
                                t,
                                (*VectorOptionKey::index_const(&raw const (*bag).keys, i)).key,
                                Self::argument_for(
                                    this,
                                    &raw const (*VectorOptionKey::index_const(&raw const (*bag).keys, i)).value,
                                    depth.wrapping_add(1),
                                ),
                            ) as *mut Node,
                        );
                    }
                    i += 1;
                }
                object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut properties)).0) as *mut Expression
            }
            ArgKind::Enum => {
                let list = Environment::enum_(Self::env(this), (*spec_).name);
                if list.is_null()
                    || VectorStringViewAllocator::empty(&raw const (*list).values)
                    || Random::chance(r, Tunable::call(ARGUMENT_ENUM_INVALID_CHANCE.p()))
                {
                    return Self::string(this);
                }
                str_(t, *Random::pick::<basic_string_view<i8, CharTraitsI8>>(r, &raw const (*list).values))
                    as *mut Expression
            }
            ArgKind::Instance => {
                if Random::chance(r, Tunable::call(ARGUMENT_REUSE_CHANCE.p())) {
                    let id = Self::variable(this, (*spec_).type_);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                let mut e = Self::instance(this, (*spec_).type_, depth.wrapping_add(1));
                if !e.is_null() {
                    return e;
                }
                Self::value(this, (*spec_).type_, depth)
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentForClosure {
    pub r: *mut Random,
    pub this_: *mut CodeGen,
    pub t: *mut *mut Tree,
}

impl ArgumentForClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, max: i32) -> *mut Expression {
        if Random::chance((*this).r, Tunable::call(ARGUMENT_BOUNDARY_CHANCE.p())) {
            return CodeGen::integer((*this).this_);
        }
        num(*(*this).t, Random::range((*this).r, 0, max as isize) as f64) as *mut Expression
    }
}

impl CodeGen {
    /// A new object of a builtin type of the model (`new DataView(buf)`,
    /// `Temporal.PlainDate.from(...)`, `[].values()`), or nullptr.
    pub unsafe fn instance(this: *mut Self, type_: JsType, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return std::ptr::null_mut::<Expression>();
        }
        let r = Self::rng(this);
        let t = Self::tree(this);
        match type_ {
            JsType::Iterator => {
                // Iterator is abstract: take the iterator of an iterable.
                let source = Self::argument_for(this, &iterable(JsType::Unknown), depth);
                return {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_4, VectorExpressionPtrAllocator);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    (if Random::coin(r) {
                        call_method(
                            t,
                            id(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Iterator".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"from".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [source];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size: 1,
                                    },
                                );
                                t_4.live()
                            },
                        )
                    } else {
                        call_method(
                            t,
                            Self::array_literal(this, depth),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"values".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                            {
                                *t_3.p() = VectorExpressionPtrAllocator::new();
                                t_3.live()
                            },
                        )
                    }) as *mut Expression
                };
            }
            JsType::TypedArray => {
                // An integer element type, so that Atomics accepts it.
                let kind = basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"Int8Array".as_ptr(),
                            c"Uint8Array".as_ptr(),
                            c"Int16Array".as_ptr(),
                            c"Uint16Array".as_ptr(),
                            c"Int32Array".as_ptr(),
                            c"Uint32Array".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size: 6,
                    },
                ));
                return {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_4, VectorExpressionPtrAllocator);
                    make(t, id(t, kind) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [num(
                                        t,
                                        Random::range(
                                            r,
                                            Tunable::as_int(ARGUMENT_TYPED_ARRAY_MIN_LENGTH.p()) as isize,
                                            Tunable::as_int(ARGUMENT_TYPED_ARRAY_MAX_LENGTH.p()) as isize,
                                        ) as f64,
                                    ) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    }) as *mut Expression
                };
            }
            JsType::Array => return Self::array_literal(this, depth),
            JsType::Unknown
            | JsType::Number
            | JsType::String
            | JsType::Boolean
            | JsType::BigInt
            | JsType::Symbol
            | JsType::Nullish
            | JsType::RegExp
            | JsType::Object
            | JsType::Function => return Self::value(this, type_, depth),
            _ => {}
        }
        // A static factory that returns the type (Temporal.PlainDate.from(..),
        // Temporal.now.instant()), or a typed constructor.
        if Random::chance(r, Tunable::call(ARGUMENT_FACTORY_CHANCE.p())) {
            rt::scoped!(VectorBuiltinGlobalPtrPairAllocator, factories = VectorBuiltinGlobalPtrPairAllocator::new());
            let range = Environment::globals(Self::env(this));
            for g in rt::each(
                VectorBuiltinGlobalAllocator::begin_const(range).__i,
                VectorBuiltinGlobalAllocator::end_const(range).__i,
            ) {
                for f in rt::each(
                    VectorBuiltinFunction::begin_const(&raw const (*g).static_methods).__i,
                    VectorBuiltinFunction::end_const(&raw const (*g).static_methods).__i,
                ) {
                    if (*f).result == type_ && !(*f).params.empty() {
                        VectorBuiltinGlobalPtrPairAllocator::push_back_move_move(
                            &raw mut factories,
                            pair::<*const BuiltinGlobal, *const BuiltinFunction>::with_u1(g, f),
                        );
                    }
                }
            }
            if !VectorBuiltinGlobalPtrPairAllocator::empty(&raw const factories) {
                let parts =
                    Random::pick_ref::<pair<*const BuiltinGlobal, *const BuiltinFunction>>(r, &raw mut factories)
                        as *const pair<*const BuiltinGlobal, *const BuiltinFunction>;
                let g = &raw const (*parts).first;
                let f = &raw const (*parts).second;
                return {
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    call(t, member(t, Self::global_path(this, (**g).name), (**f).name) as *mut Expression, {
                        Self::arguments_for_arg_spec(t_2.p(), this, (**f).params, depth);
                        t_2.live()
                    }) as *mut Expression
                };
            }
        }
        rt::object!(
            VectorBuiltinGlobalPtrAllocator,
            constructors = Environment::constructors_of(Self::env(this), type_)
        );
        if VectorBuiltinGlobalPtrAllocator::empty(constructors) {
            return std::ptr::null_mut::<Expression>();
        }
        let g = *Random::pick_ref::<*const BuiltinGlobal>(r, constructors);
        if (*g).params.empty() {
            let f = BuiltinFunction {
                name: (*g).name,
                min_args: (*g).min_args,
                max_args: (*g).max_args,
                result: (*g).instance_type,
                args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            return {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                make(t, Self::global_path(this, (*g).name), {
                    Self::arguments(t_2.p(), this, &raw const f);
                    t_2.live()
                }) as *mut Expression
            };
        }
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            make(t, Self::global_path(this, (*g).name), {
                Self::arguments_for_arg_spec(t_2.p(), this, (*g).params, depth);
                t_2.live()
            }) as *mut Expression
        }
    }
}
