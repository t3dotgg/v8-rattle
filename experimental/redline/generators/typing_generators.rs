// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/typing_generators.cc, experimental/redline/generators/typing_generators.h

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__functional::function::function_fn;
use crate::experimental::redline::core_::ast_builder::{
    Array, Assign, Binary, Block, Break, Call, CallMethod, Const, CountedLoop, Declare, ExprStmt, Function, Id, Let,
    Member, New, Num, Object, Prop, Prop_Expression_ptr, Rest, Return, Seq, Str, Try, Update, WithDefault, Yield,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Slot, JsType, js_type};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    Expression, FunctionDeclaration, Identifier, Node, Property, Statement, assign_op, binary_op, update_op,
    variable_kind,
};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::{Scope, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{GenContext, GeneratorSet, kNoRequirement, kRecursive};
use crate::experimental::redline::generators::generators::FnGenerator;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77,
    vector_BuiltinGlobal, vector_KnownKey, vector_Variable, vector_VariableDeclarator_ptr, vector_string_view,
    vector_vector_Expression_ptr,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_string_view_Binding_ptr;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_60269;

impl ArgumentLists {
    // --- helpers
    // -------------------------------------------------------------------

    pub unsafe fn ctor(
        this: *mut Self,
        cg: *mut CodeGen,
        make: *mut __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>,
        max_lists: i32,
    ) {
        (*this).cg_ = cg;
        (*this).make_ = __Cr_function_703b7::<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>::__Cr_new_function_fn_ref_9fa4c(make);
        (*this).max_lists_ = max_lists.max(1) as usize;
        (*this).lists_ = vector_vector_Expression_ptr::new();
    }

    pub unsafe fn Copy_(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        this: *mut Self,
        list: *const __Cr_vector_Expression_ptr_1a37f,
    ) {
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _copy = rt::guard(ret);
        __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(ret, __Cr_vector_Expression_ptr_1a37f::size(list));
        let mut begin_1 = __Cr_vector_Expression_ptr_1a37f::begin_const(list);
        let end_1 = __Cr_vector_Expression_ptr_1a37f::end_const(list);
        while !__Cr_op_eq_T_T_1f82b::<*mut Expression>(begin_1, end_1) {
            let e = *begin_1.op_deref() as *const Expression;
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                ret,
                Tree::Clone__T::<Expression>(CodeGen::tree((*this).cg_), e),
            );
            __wrap_iter::<*const *mut Expression>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        core::mem::forget(_copy);
    }

    /// The arguments for the next call.
    pub unsafe fn Next(ret: *mut __Cr_vector_Expression_ptr_1a37f, this: *mut Self, reuse_chance: f64) {
        let r = CodeGen::rng((*this).cg_);
        if vector_vector_Expression_ptr::empty(&raw const (*this).lists_)
            || (vector_vector_Expression_ptr::size(&raw const (*this).lists_) < (*this).max_lists_
                && !Random::Chance(r, reuse_chance))
        {
            {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                __Cr_function_703b7::<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>::__Cr_call_const_05d61(t_1.p(), &raw const (*this).make_);
                vector_vector_Expression_ptr::__Cr_push_back_T_5c91b(&raw mut (*this).lists_, t_1.live());
            }
            // The stored list stays unused in the tree: each call gets a copy.
            Self::Copy_(ret, this, vector_vector_Expression_ptr::back(&raw mut (*this).lists_));
            return;
        }
        Self::Copy_(
            ret,
            this,
            vector_vector_Expression_ptr::op_index(
                &raw mut (*this).lists_,
                Random::Index(r, vector_vector_Expression_ptr::size(&raw const (*this).lists_)),
            ),
        );
    }

    /// Arguments of other types than the first list, for a call that makes
    /// the optimized code deoptimize. Empty if the first list is empty.
    pub unsafe fn OtherTypes(ret: *mut __Cr_vector_Expression_ptr_1a37f, this: *mut Self) {
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _result = rt::guard(ret);
        if vector_vector_Expression_ptr::empty(&raw const (*this).lists_) {
            core::mem::forget(_result);
            return;
        }
        let r = CodeGen::rng((*this).cg_);
        let range_1 = vector_vector_Expression_ptr::front(&raw mut (*this).lists_);
        let mut begin_1 = __Cr_vector_Expression_ptr_1a37f::begin(range_1);
        let end_1 = __Cr_vector_Expression_ptr_1a37f::end(range_1);
        while !__Cr_op_eq_T_T_bc68b::<*mut Expression>(begin_1, end_1) {
            let arg = *begin_1.op_deref() as *const Expression;
            let old_type = ArgumentType(CodeGen::ctx((*this).cg_), arg);
            let mut type_ = old_type;
            while type_ == old_type {
                type_ = *(ArgumentLists_OtherTypes_kTypes.p() as *const JsType)
                    .add(Random::Index(r, size_of::<[JsType; 8]>() / size_of::<JsType>()));
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, CodeGen::Value((*this).cg_, type_, 1));
            __wrap_iter::<*mut *mut Expression>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }
}

pub static ArgumentLists_OtherTypes_kTypes: rt::Const<[JsType; 8]> = rt::Const::new([
    js_type::kNumber,
    js_type::kString,
    js_type::kBoolean,
    js_type::kObject,
    js_type::kArray,
    js_type::kNullish,
    js_type::kBigInt,
    js_type::kFunction,
]);

/// The type of an argument expression: the type of the visible variable
/// that it names, or the guess for the expression.
pub unsafe fn ArgumentType(ctx: *const GenContext, argument: *const Expression) -> JsType {
    let id = Node::As_const::<Identifier, { Identifier::kKind }>(argument as *const Node);
    if !id.is_null() {
        for v in rt::each(
            vector_Variable::begin_const(&raw const (*ctx).visible).__i_,
            vector_Variable::end_const(&raw const (*ctx).visible).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*v).name, (*id).name) {
                return (*v).type_;
            }
        }
    }
    Builder::GuessType_Expression_ptr(argument)
}

pub static kIterableMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableMaxLength() {
    Tunable::ctor(
        kIterableMaxLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Iterable.max_length".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most values of a new Map, Set, generator or custom iterable that a destructuring source makes"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

/// `{[Symbol.iterator]: function() { let i = 0; return {next: function() {
/// return {done: i >= n, value: i++}; }}; }}`: a custom iterable with a
/// counter (Fuzzilli's IteratorGenerator, CodeGenerators.swift:3550).
pub unsafe fn CustomIterable(ctx: *mut GenContext, length: i32) -> *mut Expression {
    let t = GenContext::tree(ctx);
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let result: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 2]);
        rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_2 = [
                        Prop(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"done".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                            Binary(
                                t,
                                binary_op::kGreaterThanEq,
                                Id(t, counter) as *mut Expression,
                                Num(t, length as f64) as *mut Expression,
                            ) as *mut Expression,
                        ) as *mut Node,
                        Prop(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"value".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            Update(t, update_op::kIncrement, false, Id(t, counter) as *mut Expression)
                                as *mut Expression,
                        ) as *mut Node,
                    ];
                    &raw const t_2
                } as *const *mut Node,
                __size_: 2,
            },
        );
        Object(t, t_1.live()) as *mut Expression
    };
    let next: *mut Expression = {
        rt::temp!(t_4, vector_string_view);
        let mut t_5 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            {
                *t_4.p() = vector_string_view::new();
                t_4.live()
            },
            {
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_3.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_5 = [Return(t, result) as *mut Statement];
                            &raw const t_5
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                t_3.live()
            },
            false,
            false,
        ) as *mut Expression
    };
    let iterator: *mut Expression = {
        let mut t_7 = rt::room!([*mut Node; 1]);
        rt::temp!(t_6, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_6.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_7 = [Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"next".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                        next,
                    ) as *mut Node];
                    &raw const t_7
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_6.live()) as *mut Expression
    };
    let method: *mut Expression = {
        rt::temp!(t_9, vector_string_view);
        let mut t_10 = rt::room!([*mut Statement; 2]);
        rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
        Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            {
                *t_9.p() = vector_string_view::new();
                t_9.live()
            },
            {
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_8.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_10 = [
                                Let(t, counter, Num(t, 0.0) as *mut Expression) as *mut Statement,
                                Return(t, iterator) as *mut Statement,
                            ];
                            &raw const t_10
                        } as *const *mut Statement,
                        __size_: 2,
                    },
                );
                t_8.live()
            },
            false,
            false,
        ) as *mut Expression
    };
    {
        let mut t_12 = rt::room!([*mut Node; 1]);
        rt::temp!(t_11, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_11.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_12 = [Prop_Expression_ptr(
                        t,
                        Member(
                            t,
                            Id(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"Symbol".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"iterator".as_ptr(),
                                __size_: 8,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        method,
                        /* computed= */ true,
                    ) as *mut Node];
                    &raw const t_12
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_11.live()) as *mut Expression
    }
}

/// An iterable of any kind. It is a visible array, string, Map, Set or typed
/// array, or an iterator over one of them. It can also be a new Map or Set,
/// a generator object, or an object with a [Symbol.iterator] method.
pub unsafe fn IterableSource(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let length: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableMaxLength.p()).wrapping_sub(1), 0.5));
    match Random::Index(r, 9) {
        0 => {
            let v = CodeGen::Variable(cg, js_type::kArray);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        1 => {
            let v = CodeGen::Variable(cg, js_type::kString);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        2 => {
            let v = CodeGen::Variable(cg, if Random::Coin(r) { js_type::kMap } else { js_type::kSet });
            if !v.is_null() {
                return if Random::Coin(r) {
                    v as *mut Expression
                } else {
                    CallMethod(
                        t,
                        v as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[c"entries".as_ptr(), c"keys".as_ptr(), c"values".as_ptr()]
                                    as *const [*const i8; 3]
                                    as *const *const i8,
                                __size_: 3,
                            },
                        )),
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                    ) as *mut Expression
                };
            }
        }
        3 => {
            let v = CodeGen::Variable(cg, js_type::kTypedArray);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        4 => {
            // new Map([[k, v], ...])
            let mut entries = __Cr_vector_Expression_ptr_1a37f::new();
            let _entries = rt::guard(&raw mut entries);
            for _ in 0..length {
                {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [
                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                ];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut entries,
                        Array(t, t_1.live()) as *mut Expression,
                    );
                }
            }
            return {
                rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                let mut t_5 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Map".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    *t_4.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut entries);
                                    t_5 = [Array(t, t_4.live()) as *mut Expression];
                                    &raw const t_5
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            };
        }
        5 => {
            return {
                let mut t_7 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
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
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_7 = [CodeGen::ArrayLiteral(cg, 1)];
                                    &raw const t_7
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_6.live()
                    },
                ) as *mut Expression
            };
        }
        6 => {
            // A generator object of a function that yields some values.
            let mut body = __Cr_vector_Statement_ptr_35b77::new();
            let _body = rt::guard(&raw mut body);
            for _ in 0..length {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut body,
                    ExprStmt(t, Yield(t, CodeGen::Value(cg, js_type::kUnknown, 1), false) as *mut Expression)
                        as *mut Statement,
                );
            }
            return Call(
                t,
                Function(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                    false,
                    true,
                ) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression;
        }
        7 => return CustomIterable(ctx, length),
        _ => {}
    }
    CodeGen::ArrayLiteral(cg, 1)
}

pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

/// A visible function, or a new function declaration (appended to `out`)
/// if none is visible and the depth allows one. nullptr if neither exists.
/// `*is_generator` tells if the function is a new generator function.
pub unsafe fn ExistingOrNewFunction(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    is_generator: *mut bool,
) -> *mut Identifier {
    *is_generator = false;
    let f = CodeGen::Variable(cg, js_type::kFunction);
    if !f.is_null() {
        return f;
    }
    let declare = GeneratorSet::Find(
        (*ctx).generators,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"FunctionDecl".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    );
    if declare.is_null() || (*ctx).depth >= (*ctx).max_depth {
        return std::ptr::null_mut::<Identifier>();
    }
    let mut decl = __Cr_vector_Statement_ptr_35b77::new();
    let _decl = rt::guard(&raw mut decl);
    if !FnGenerator::Generate(declare as *mut FnGenerator, ctx, &raw mut decl)
        || __Cr_vector_Statement_ptr_35b77::empty(&raw const decl)
    {
        return std::ptr::null_mut::<Identifier>();
    }
    let fn_ = Node::As::<FunctionDeclaration, { FunctionDeclaration::kKind }>(*__Cr_vector_Statement_ptr_35b77::front(
        &raw mut decl,
    ) as *mut Node);
    if fn_.is_null() || (*fn_).base_FunctionData.name.is_null() {
        return std::ptr::null_mut::<Identifier>();
    }
    // Only the declaration: the loop makes the calls.
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, fn_ as *mut Statement);
    *is_generator = (*fn_).base_FunctionData.is_generator;
    Id(T(ctx), (*(*fn_).base_FunctionData.name).name)
}

// --- functions and JIT
// ---------------------------------------------------------

pub static kHotLoopIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHotLoopIterations() {
    Tunable::ctor(
        kHotLoopIterations.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HotLoop.iterations".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        1e02,
        2.0,
        1e04,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"iterations of the loop that calls the function".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHotLoopGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHotLoopGuardChance() {
    Tunable::ctor(kHotLoopGuardChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.HotLoop.guard_chance".as_ptr(), __size_: 31, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the call is in a try block whose handler ends the loop, so that an exception does not end the program".as_ptr(), __size_: 118, _of: std::marker::PhantomData });
}

/// Fuzzilli's ForceJITCompilationThroughLoopGenerator
/// (V8CommonProfile.swift:142-151). A loop calls an existing function many
/// times with the same arguments. The function then gets stable feedback,
/// and the JIT tiers compile it without a %Optimize... call.
pub unsafe fn GenHotLoop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut is_generator = false;
    let f = ExistingOrNewFunction(ctx, cg, out, &raw mut is_generator);
    if f.is_null() {
        return false;
    }
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(loop_, GenContext);
    GenContext::Inner(loop_, ctx, true, false);
    let _loop = rt::guard(loop_);
    GenContext::Declare(loop_, counter, js_type::kNumber, true);
    let mut lcg = CodeGen::new(loop_);
    // One call expression: each iteration evaluates the same arguments.
    let mut call = CodeGen::CallWithArguments(&raw mut lcg, Id(t, (*f).name) as *mut Expression, 3) as *mut Expression;
    if is_generator {
        // The call only makes the generator object. next() runs the body.
        call = CallMethod(
            t,
            call,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"next".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression;
    }
    let mut body = CodeGen::Stmt(&raw mut lcg, call);
    if Random::Chance(r, Tunable::call(kHotLoopGuardChance.p())) {
        // A function that throws once usually throws in each iteration, so
        // the handler ends the loop.
        {
            let mut t_3 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Statement> {
                    __begin_: {
                        t_3 = [body];
                        &raw const t_3
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            body = Try(
                t,
                t_1.live(),
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_2.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_4 = [Break(t, basic_string_view::<i8, char_traits_i8>::new()) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            ) as *mut Statement;
        }
    }
    {
        let mut t_6 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            out,
            CountedLoop(
                t,
                counter,
                Num(t, Tunable::AsInt(kHotLoopIterations.p()) as f64) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_6 = [body];
                                &raw const t_6
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Statement,
            ) as *mut Statement,
        );
    }
    true
}

// --- destructuring
// -------------------------------------------------------------

/// True if a variable that code may assign to is visible: Fuzzilli's
/// reassigning generators need one (they use randomJsVariable()).
pub unsafe fn HasMutableVariable(ctx: *const GenContext) -> bool {
    for v in rt::each(
        vector_Variable::begin_const(&raw const (*ctx).visible).__i_,
        vector_Variable::end_const(&raw const (*ctx).visible).__i_,
    ) {
        if !(*v).is_constant
            && !op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            )
            && !op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"eval".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            )
        {
            return true;
        }
    }
    false
}

/// A key for an object pattern: a property name of the environment. Names
/// like "Symbol.iterator" become computed keys, other names that are not
/// identifiers become string keys.
pub unsafe fn PatternProperty(
    ctx: *mut GenContext,
    name: basic_string_view<i8, char_traits_i8>,
    value: *mut Expression,
) -> *mut Property {
    let t = GenContext::tree(ctx);
    if IsIdentifierName(name) {
        return Prop(t, name, value);
    }
    if name.__Cr_starts_with_i8_ptr_const_e23b3(c"Symbol.".as_ptr()) {
        return Prop_Expression_ptr(
            t,
            Member(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                name.__Cr_substr_usize_usize_const_620df(7, usize::MAX),
            ) as *mut Expression,
            value,
            /* computed= */ true,
        );
    }
    Prop_Expression_ptr(t, Str(t, name) as *mut Expression, value, /* computed= */ false)
}

/// Names for the properties of an object pattern: the known keys of the
/// source first, if any (Fuzzilli's randomProperty()), then names of the
/// environment. No name is used twice.
pub unsafe fn PatternKeys(
    ret: *mut vector_string_view,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    source: *const Expression,
    count: i32,
) {
    let mut known = vector_string_view::new();
    let _known = rt::guard(&raw mut known);
    let id = Node::As_const::<Identifier, { Identifier::kKind }>(source as *const Node);
    if !id.is_null() {
        let info = Builder::InfoOf((*ctx).builder, (*id).name);
        if !info.is_null() {
            for key in rt::each(
                vector_KnownKey::begin_const(&raw const (*info).keys).__i_,
                vector_KnownKey::end_const(&raw const (*info).keys).__i_,
            ) {
                vector_string_view::__Cr_push_back_T_7444b(&raw mut known, (*key).name);
            }
        }
    }
    *ret = vector_string_view::new();
    let _keys = rt::guard(ret);
    for _ in 0..count {
        let name: basic_string_view<i8, char_traits_i8> =
            if !vector_string_view::empty(&raw const known) && Random::Coin(GenContext::rng(ctx)) {
                *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(GenContext::rng(ctx), &raw mut known)
            } else {
                CodeGen::PropertyName(cg)
            };
        if !op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"__proto__".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) && __Cr_op_eq_T_T_bc68b::<basic_string_view<i8, char_traits_i8>>(
            find_d83f(vector_string_view::begin(ret), vector_string_view::end(ret), &raw const name),
            vector_string_view::end(ret),
        ) {
            vector_string_view::__Cr_push_back_T_7444b(ret, name);
        }
    }
    core::mem::forget(_keys);
}

pub static kDestructuringAssignArrayChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignArrayChance() {
    Tunable::ctor(
        kDestructuringAssignArrayChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DestructuringAssign.array_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of an array pattern rather than an object pattern".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringAssignMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignMaxElements() {
    Tunable::ctor(
        kDestructuringAssignMaxElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DestructuringAssign.max_elements".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements and holes of an array pattern".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringAssignElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignElementChance() {
    Tunable::ctor(
        kDestructuringAssignElementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DestructuringAssign.element_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an element of an array pattern has a target rather than a hole".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringAssignMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignMaxProperties() {
    Tunable::ctor(
        kDestructuringAssignMaxProperties.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DestructuringAssign.max_properties".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most properties of an object pattern".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringAssignRestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignRestChance() {
    Tunable::ctor(
        kDestructuringAssignRestChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DestructuringAssign.rest_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.33,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the pattern ends with a ...rest target".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringAssignDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignDefaultChance() {
    Tunable::ctor(
        kDestructuringAssignDefaultChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DestructuringAssign.default_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a target gets a default value".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's DestructArrayAndReassignGenerator and
/// DestructObjectAndReassignGenerator (CodeGenerators.swift:2508, :2547).
/// A destructuring assignment stores into existing variables and members:
/// `[a, o.p, , ...r] = iterable;` or `({x: a, y: o[k], ...r} = obj);`.
pub unsafe fn GenDestructuringAssign(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    if !HasMutableVariable(ctx) {
        return false;
    }
    let target = GenDestructuringAssign_Lambda { cg, r, t: &raw mut t };
    let mut has_target = false;
    let pattern: *mut Expression;
    let source: *mut Expression;
    if Random::Chance(r, Tunable::call(kDestructuringAssignArrayChance.p())) {
        let array = Tree::New_ArrayPattern(t, -1, -1);
        let count = Random::Index(r, Tunable::AsInt(kDestructuringAssignMaxElements.p()) as usize) as i32;
        for _ in 0..count {
            if Random::Chance(r, Tunable::call(kDestructuringAssignElementChance.p())) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*array).elements,
                    GenDestructuringAssign_Lambda::call(&raw const target),
                );
                has_target = true;
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*array).elements,
                    std::ptr::null_mut::<Expression>(),
                );
            }
        }
        if has_target && Random::Chance(r, Tunable::call(kDestructuringAssignRestChance.p())) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut (*array).elements,
                Rest(t, CodeGen::Target(cg)) as *mut Expression,
            );
        }
        pattern = array as *mut Expression;
        source = IterableSource(ctx, cg);
    } else {
        let object = Tree::New_ObjectPattern(t, -1, -1);
        source = CodeGen::ObjectLike(cg);
        let count: i32 = 1i32.wrapping_add(Random::SmallCount(
            r,
            Tunable::AsInt(kDestructuringAssignMaxProperties.p()).wrapping_sub(1),
            0.5,
        ));
        {
            rt::local!(range_1, vector_string_view);
            PatternKeys(range_1, ctx, cg, source, count);
            let _range_1 = rt::guard(range_1);
            for key in rt::values(vector_string_view::begin(range_1).__i_, vector_string_view::end(range_1).__i_) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut (*object).properties,
                    PatternProperty(ctx, key, GenDestructuringAssign_Lambda::call(&raw const target)) as *mut Node,
                );
                has_target = true;
            }
        }
        if Random::Chance(r, Tunable::call(kDestructuringAssignRestChance.p())) {
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut (*object).properties,
                &raw mut (*Rest(t, CodeGen::Target(cg))).base.base,
            );
        }
        pattern = object as *mut Expression;
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        out,
        CodeGen::Stmt(cg, Assign(t, pattern, source, assign_op::kAssign) as *mut Expression),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenDestructuringAssign_Lambda {
    pub cg: *mut CodeGen,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
}

impl GenDestructuringAssign_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let mut e = CodeGen::Target((*this).cg);
        if Random::Chance((*this).r, Tunable::call(kDestructuringAssignDefaultChance.p())) {
            e = WithDefault(*(*this).t, e, CodeGen::Value((*this).cg, js_type::kUnknown, 1)) as *mut Expression;
        }
        e
    }
}

pub static kForOfPatternMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternMaxStatements() {
    Tunable::ctor(
        kForOfPatternMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.max_statements".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the loop body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternObjectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternObjectChance() {
    Tunable::ctor(
        kForOfPatternObjectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.object_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of an object pattern rather than an array pattern".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternAssignChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternAssignChance() {
    Tunable::ctor(
        kForOfPatternAssignChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.assign_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the loop head assigns to existing targets rather than declaring new variables"
                .as_ptr(),
            __size_: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternForInChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternForInChance() {
    Tunable::ctor(
        kForOfPatternForInChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.for_in_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a for-in loop: its array pattern splits each key string".as_ptr(),
            __size_: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternAwaitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternAwaitChance() {
    Tunable::ctor(
        kForOfPatternAwaitChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.await_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of for await when in an async function".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternMaxElements() {
    Tunable::ctor(
        kForOfPatternMaxElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.max_elements".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements and holes of an array pattern".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternElementChance() {
    Tunable::ctor(
        kForOfPatternElementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.element_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an element of an array pattern has a target rather than a hole".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternMaxProperties() {
    Tunable::ctor(
        kForOfPatternMaxProperties.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.max_properties".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most properties of an object pattern".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternRestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternRestChance() {
    Tunable::ctor(
        kForOfPatternRestChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.rest_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the pattern ends with a ...rest target".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfPatternDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternDefaultChance() {
    Tunable::ctor(
        kForOfPatternDefaultChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfPattern.default_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a target gets a default value".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

/// A source whose elements an array pattern can destructure. Its elements
/// are iterable themselves: pairs of a Map or of entries(), arrays, or the
/// characters of a string.
pub unsafe fn PairsSource(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    match Random::Index(r, 5) {
        0 => {
            let v = CodeGen::Variable(cg, js_type::kMap);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        1 => {
            let v = CodeGen::Variable(cg, js_type::kString);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        2 => {
            let mut holder = CodeGen::Variable(cg, js_type::kArray) as *mut Expression;
            if holder.is_null() {
                holder = CodeGen::Variable(cg, js_type::kSet) as *mut Expression;
            }
            if !holder.is_null() {
                return CallMethod(
                    t,
                    holder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"entries".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression;
            }
        }
        3 => {
            return {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Object".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"entries".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [CodeGen::ObjectLike(cg)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            };
        }
        _ => {}
    }
    // [[v, v], [v], ...]
    let mut rows = __Cr_vector_Expression_ptr_1a37f::new();
    let _rows = rt::guard(&raw mut rows);
    let length: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableMaxLength.p()).wrapping_sub(1), 0.5));
    for _ in 0..length {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut rows, CodeGen::ArrayLiteral(cg, 1));
    }
    Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut rows)).0) as *mut Expression
}

/// A source whose elements an object pattern can destructure: elements that
/// are not null or undefined.
pub unsafe fn ObjectsSource(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::Coin(r) {
        let v = CodeGen::Variable(cg, js_type::kString);
        if !v.is_null() {
            return v as *mut Expression;
        }
    }
    if Random::Coin(r) {
        return PairsSource(ctx, cg);
    }
    let mut objects = __Cr_vector_Expression_ptr_1a37f::new();
    let _objects = rt::guard(&raw mut objects);
    let length: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableMaxLength.p()).wrapping_sub(1), 0.5));
    for _ in 0..length {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut objects, CodeGen::ObjectLiteral(cg, 1));
    }
    Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut objects)).0) as *mut Expression
}

/// Fuzzilli's ForOfWithArrayDestructLoop and ForOfWithObjectDestructLoop
/// generators and their for-await versions (CodeGenerators.swift:2956-2974,
/// :194-254). The head of a for-of (sometimes for-in) loop is a pattern: it
/// declares new variables, or it assigns to existing variables and members.
pub unsafe fn GenForOfPattern(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let for_in = Random::Chance(r, Tunable::call(kForOfPatternForInChance.p()));
    let object = !for_in && Random::Chance(r, Tunable::call(kForOfPatternObjectChance.p()));
    let assign = HasMutableVariable(ctx) && Random::Chance(r, Tunable::call(kForOfPatternAssignChance.p()));
    let is_const = Random::Coin(r);
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    // A target of the pattern: a new name for a declaration, or an existing
    // target for an assignment.
    let target = GenForOfPattern_Lambda_492 {
        assign: &raw const assign,
        cg,
        ctx,
        inner,
        is_const: &raw const is_const,
        t: &raw mut t,
        r,
    };
    let rest = GenForOfPattern_Lambda_506 {
        assign: &raw const assign,
        t: &raw mut t,
        cg,
        ctx,
        inner,
        is_const: &raw const is_const,
    };
    let pattern: *mut Expression;
    let source: *mut Expression;
    if object {
        let p = Tree::New_ObjectPattern(t, -1, -1);
        source = ObjectsSource(ctx, cg);
        let count: i32 = 1i32.wrapping_add(Random::SmallCount(
            r,
            Tunable::AsInt(kForOfPatternMaxProperties.p()).wrapping_sub(1),
            0.5,
        ));
        {
            rt::local!(range_1, vector_string_view);
            PatternKeys(range_1, ctx, cg, source, count);
            let _range_1 = rt::guard(range_1);
            for key in rt::values(vector_string_view::begin(range_1).__i_, vector_string_view::end(range_1).__i_) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut (*p).properties,
                    PatternProperty(ctx, key, GenForOfPattern_Lambda_492::call(&raw const target, js_type::kUnknown))
                        as *mut Node,
                );
            }
        }
        if Random::Chance(r, Tunable::call(kForOfPatternRestChance.p())) {
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut (*p).properties,
                GenForOfPattern_Lambda_506::call(&raw const rest, js_type::kObject) as *mut Node,
            );
        }
        pattern = p as *mut Expression;
    } else {
        let p = Tree::New_ArrayPattern(t, -1, -1);
        source = if for_in { CodeGen::ObjectLike(cg) } else { PairsSource(ctx, cg) };
        let count: i32 =
            1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kForOfPatternMaxElements.p()) as usize) as i32);
        let mut has_target = false;
        for i in 0..count {
            if Random::Chance(r, Tunable::call(kForOfPatternElementChance.p())) || i == count.wrapping_sub(1) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*p).elements,
                    GenForOfPattern_Lambda_492::call(
                        &raw const target,
                        if for_in { js_type::kString } else { js_type::kUnknown },
                    ),
                );
                has_target = true;
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*p).elements,
                    std::ptr::null_mut::<Expression>(),
                );
            }
        }
        if has_target && Random::Chance(r, Tunable::call(kForOfPatternRestChance.p())) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut (*p).elements,
                GenForOfPattern_Lambda_506::call(&raw const rest, js_type::kArray),
            );
        }
        pattern = p as *mut Expression;
    }
    let mut icg = CodeGen::new(inner);
    let body: *mut Statement = {
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        Block(t, {
            CodeGen::Body(
                t_1.p(),
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kForOfPatternMaxStatements.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            t_1.live()
        }) as *mut Statement
    };
    let mut left = pattern as *mut Node;
    if !assign {
        let decl = Declare(
            t,
            if is_const { variable_kind::kConst } else { variable_kind::kLet },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            std::ptr::null_mut::<Expression>(),
        );
        (**vector_VariableDeclarator_ptr::op_index(&raw mut (*decl).declarations, 0)).target = pattern;
        left = &raw mut (*decl).base.base;
    }
    if for_in {
        let loop_ = Tree::New_ForInStatement(t, -1, -1);
        (*loop_).left = left;
        (*loop_).right = source;
        (*loop_).body = body;
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, loop_ as *mut Statement);
        return true;
    }
    let loop_ = Tree::New_ForOfStatement(t, -1, -1);
    (*loop_).left = left;
    (*loop_).right = source;
    (*loop_).body = body;
    (*loop_).is_await = (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::Chance(r, Tunable::call(kForOfPatternAwaitChance.p()));
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, loop_ as *mut Statement);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenForOfPattern_Lambda_492 {
    pub assign: *const bool,
    pub cg: *mut CodeGen,
    pub ctx: *mut GenContext,
    pub inner: *mut GenContext,
    pub is_const: *const bool,
    pub t: *mut *mut Tree,
    pub r: *mut Random,
}

impl GenForOfPattern_Lambda_492 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: JsType) -> *mut Expression {
        let mut e: *mut Expression = if *(*this).assign {
            CodeGen::Target((*this).cg)
        } else {
            let name = Builder::FreshName(
                (*(*this).ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            GenContext::Declare((*this).inner, name, type_, *(*this).is_const);
            Id(*(*this).t, name) as *mut Expression
        };
        if Random::Chance((*this).r, Tunable::call(kForOfPatternDefaultChance.p())) {
            e = WithDefault(*(*this).t, e, CodeGen::Value((*this).cg, js_type::kUnknown, 1)) as *mut Expression;
        }
        e
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenForOfPattern_Lambda_506 {
    pub assign: *const bool,
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub ctx: *mut GenContext,
    pub inner: *mut GenContext,
    pub is_const: *const bool,
}

impl GenForOfPattern_Lambda_506 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: JsType) -> *mut Expression {
        if *(*this).assign {
            return Rest(*(*this).t, CodeGen::Target((*this).cg)) as *mut Expression;
        }
        let name = Builder::FreshName(
            (*(*this).ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"rest".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        GenContext::Declare((*this).inner, name, type_, *(*this).is_const);
        Rest(*(*this).t, Id(*(*this).t, name) as *mut Expression) as *mut Expression
    }
}

// --- scopes
// ----------------------------------------------------------------------

/// Fuzzilli's NamedVariableGenerator (CodeGenerators.swift:1650): let and
/// const declarations over a small shared pool of names. At depth 0, there
/// are also var declarations and implicit globals, and a declaration can
/// shadow or redeclare a variable of the tree. Nested blocks do not shadow
/// visible variables.
pub unsafe fn GenSharedNameDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let init = CodeGen::Value(cg, js_type::kUnknown, 1);
    let s = CodeGen::SharedNameStatement(cg, init, ArgumentType(ctx, init));
    if s.is_null() {
        return false;
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, s);
    true
}

pub static kEvalCodeMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalCodeMaxStatements() {
    Tunable::ctor(
        kEvalCodeMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.EvalCode.max_statements".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the evaluated code".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kEvalCodeIndirectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalCodeIndirectChance() {
    Tunable::ctor(
        kEvalCodeIndirectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.EvalCode.indirect_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of an indirect eval: the code runs in the global scope and sees no local variable"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kEvalCodeGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalCodeGuardChance() {
    Tunable::ctor(
        kEvalCodeGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.EvalCode.guard_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the eval call is in a try block, so that an exception does not end the program"
                .as_ptr(),
            __size_: 95,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's EvalGenerator (CodeGenerators.swift:3318): eval of generated
/// code. The generated statements are printed to a string. A direct eval
/// sees the variables of its position. An indirect eval, `(0, eval)(s)`,
/// runs the code in the global scope.
pub unsafe fn GenEvalCode(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let indirect = Random::Chance(r, Tunable::call(kEvalCodeIndirectChance.p()));
    rt::local!(code, GenContext);
    GenContext::Inner(code, ctx, false, false);
    let _code = rt::guard(code);
    // Eval code is a script: no return, yield, await, break, continue or
    // super access, and no enclosing labels.
    let s = &raw mut (*code).syntax;
    (*s).in_function = false;
    (*s).in_async = false;
    (*s).in_generator = false;
    (*s).in_loop = false;
    (*s).in_switch = false;
    (*s).in_method = false;
    (*s).in_constructor = false;
    (*s).has_super_class = false;
    (*s).in_static_block = false;
    (*s).in_class_field = false;
    vector_string_view::__Cr_clear_b473f(&raw mut (*s).labels);
    if indirect {
        (*s).strict = false;
        (*s).has_arguments = false;
        vector_Variable::__Cr_clear_b473f(&raw mut (*code).visible);
    }
    let mut ccg = CodeGen::new(code);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut ccg,
        code,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kEvalCodeMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    if __Cr_vector_Statement_ptr_35b77::empty(body) {
        return false;
    }
    let mut options = PrintOptions::new();
    options.pretty = false;
    rt::local!(source, string);
    string::ctor(source);
    let _source = rt::guard(source);
    let mut begin_1 = __Cr_vector_Statement_ptr_35b77::begin(body);
    let end_1 = __Cr_vector_Statement_ptr_35b77::end(body);
    while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_1, end_1) {
        let statement = *begin_1.op_deref() as *const Statement;
        if !string::__Cr_empty_const_672c8(source) {
            string::op_add_assign(source, b' ' as i8);
        }
        {
            rt::temp!(t_1, string);
            Print(t_1.p(), statement as *const Node, &raw const options);
            string::op_add_assign_string_ref(source, t_1.live());
        }
        __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_1);
    }
    let mut callee = Id(
        t,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"eval".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    if indirect {
        {
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_2.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_3 = [Num(t, 0.0) as *mut Expression, callee];
                        &raw const t_3
                    } as *const *mut Expression,
                    __size_: 2,
                },
            );
            callee = Seq(t, t_2.live()) as *mut Expression;
        }
    }
    let mut call: *mut Statement = {
        let mut t_5 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
        CodeGen::Stmt(
            cg,
            Call(t, callee, {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_4.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_5 = [Str(t, string::to_string_view(source)) as *mut Expression];
                            &raw const t_5
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_4.live()
            }) as *mut Expression,
        )
    };
    if Random::Chance(r, Tunable::call(kEvalCodeGuardChance.p())) {
        {
            let mut t_7 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
            rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                t_6.p(),
                initializer_list::<*mut Statement> {
                    __begin_: {
                        t_7 = [call];
                        &raw const t_7
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            call = Try(
                t,
                t_6.live(),
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                {
                    *t_8.p() = __Cr_vector_Statement_ptr_35b77::new();
                    t_8.live()
                },
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            ) as *mut Statement;
        }
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, call);
    true
}

pub static kBuiltinReassignMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinReassignMaxStatements() {
    Tunable::ctor(
        kBuiltinReassignMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinReassign.max_statements".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements that run while the global has its new value".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBuiltinReassignCallableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinReassignCallableChance() {
    Tunable::ctor(
        kBuiltinReassignCallableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinReassign.callable_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the new value of the global is callable".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

/// True if `name` refers to the global object at this position. Then no
/// variable and no binding of the tree has this name, and no scope is
/// dynamic.
pub unsafe fn IsGlobalHere(ctx: *mut GenContext, name: basic_string_view<i8, char_traits_i8>) -> bool {
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if op_eq_i8_char_traits_i8_1((*v).name, name) {
            return false;
        }
    }
    if !Builder_Slot::valid(&raw const (*ctx).slot) {
        return true;
    }
    let analysis = Builder::scopes((*ctx).builder);
    let mut scope = ScopeAnalysis::ScopeOf(analysis, (*ctx).slot.owner) as *const Scope;
    while !scope.is_null() {
        if container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_contains_string_view_string_view_ref_const_3528_9b0cd(&raw const (*scope).by_name.base.base, &raw const name) || Scope::is_dynamic(scope) {
            return false;
        }
        scope = (*scope).parent;
    }
    true
}

/// Fuzzilli's BuiltinOverwriteGenerator (CodeGenerators.swift:1667): a
/// global builtin binding gets a new value (`Intl = v`), and generated code
/// runs with it. A try/finally block gives the global its old value back,
/// so that the rest of the program still finds the builtin. The catch
/// clause keeps an exception of the generated code inside the block.
pub unsafe fn GenBuiltinReassign(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    let range_1 = Environment::globals((*ctx).env);
    for g in rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_) {
        if !op_eq_i8_char_traits_i8_1(
            (*g).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"undefined".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) && !op_eq_i8_char_traits_i8_1(
            (*g).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"NaN".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) && !op_eq_i8_char_traits_i8_1(
            (*g).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Infinity".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) && IsIdentifierName((*g).name)
            && IsGlobalHere(ctx, (*g).name)
        {
            vector_string_view::__Cr_push_back_T_7444b(&raw mut names, (*g).name);
        }
    }
    if vector_string_view::empty(&raw const names) {
        return false;
    }
    let global = *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut names);
    let saved = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"saved".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, false, false);
    let _inner = rt::guard(inner);
    let mut icg = CodeGen::new(inner);
    let value: *mut Expression = if Random::Chance(r, Tunable::call(kBuiltinReassignCallableChance.p())) {
        CodeGen::Callable(&raw mut icg)
    } else {
        CodeGen::Value(&raw mut icg, js_type::kUnknown, 1)
    };
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
        body,
        initializer_list::<*mut Statement> {
            __begin_: &[CodeGen::Stmt(
                &raw mut icg,
                Assign(t, Id(t, global) as *mut Expression, value, assign_op::kAssign) as *mut Expression,
            )] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _body = rt::guard(body);
    rt::local!(more, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        more,
        &raw mut icg,
        inner,
        Random::SmallCount(r, Tunable::AsInt(kBuiltinReassignMaxStatements.p()), 0.5),
    );
    let _more = rt::guard(more);
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
        body,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(body)),
        __Cr_vector_Statement_ptr_35b77::begin(more),
        __Cr_vector_Statement_ptr_35b77::end(more),
    );
    rt::local!(restore, __Cr_vector_Statement_ptr_35b77);
    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
        restore,
        initializer_list::<*mut Statement> {
            __begin_: &[CodeGen::Stmt(
                &raw mut icg,
                Assign(t, Id(t, global) as *mut Expression, Id(t, saved) as *mut Expression, assign_op::kAssign)
                    as *mut Expression,
            )] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _restore = rt::guard(restore);
    {
        rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        let mut t_4 = rt::room!([*mut Statement; 2]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<*mut Statement> {
                __begin_: {
                    t_4 = [
                        Const(t, saved, Id(t, global) as *mut Expression) as *mut Statement,
                        Try(
                            t,
                            {
                                *t_2.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                                t_2.live()
                            },
                            Builder::FreshName(
                                (*ctx).builder,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"e".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ),
                            {
                                *t_3.p() = __Cr_vector_Statement_ptr_35b77::new();
                                t_3.live()
                            },
                            restore,
                        ) as *mut Statement,
                    ];
                    &raw const t_4
                } as *const *mut Statement,
                __size_: 2,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, Block(t, t_1.live()) as *mut Statement);
    }
    true
}

/// Adds the generators of typing_generators.cc with `add` (name,
/// description, weight, requirements, function).
pub unsafe fn RegisterTypingGenerators(add: *const function_fn) {
    function_fn::call(
        add,
        c"HotLoop".as_ptr(),
        c"for (let i = 0; i < 100; i++) f(args); with the same args".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenHotLoop),
    );
    function_fn::call(
        add,
        c"DestructuringAssign".as_ptr(),
        c"[a, o.p, ...r] = iterable / ({x: a, ...r} = o)".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenDestructuringAssign),
    );
    function_fn::call(
        add,
        c"ForOfPattern".as_ptr(),
        c"for (const [a, , b] of pairs) / for ({x: o.p} of objs)".as_ptr(),
        0.8,
        kRecursive,
        Some(GenForOfPattern),
    );
    function_fn::call(
        add,
        c"EvalCode".as_ptr(),
        c"eval(\"<generated code>\") / (0, eval)(\"...\")".as_ptr(),
        0.4,
        kRecursive,
        Some(GenEvalCode),
    );
    function_fn::call(
        add,
        c"SharedNameDecl".as_ptr(),
        c"var a = v / let b = v / c = v over a shared name pool".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenSharedNameDecl),
    );
    function_fn::call(
        add,
        c"BuiltinReassign".as_ptr(),
        c"{ const s = Intl; try { Intl = v; ... } catch {} finally { Intl = s; } }".as_ptr(),
        0.4,
        kRecursive,
        Some(GenBuiltinReassign),
    );
}

/// The argument lists for the calls of one function in a JIT warm-up, after
/// Fuzzilli's chooseArgumentLists() (V8CommonProfile.swift:155-194). The
/// first call gets the first list. A later call reuses an earlier list with
/// a given probability, else it gets a new list. There are at most
/// `max_lists` lists. A reused list is a copy of the same expressions, so
/// that the function sees the same types again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentLists {
    pub cg_: *mut CodeGen,
    pub make_: __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>,
    pub max_lists_: usize,
    pub lists_: vector_vector_Expression_ptr,
}

impl rt::Destroy for ArgumentLists {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArgumentLists) { ArgumentLists::dtor(this) }
}

impl ArgumentLists {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_Expression_ptr::__Cr_dtor_ac359(&raw mut (*this).lists_);
        __Cr_function_703b7::<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>::__Cr_dtor_b4cd3(
            &raw mut (*this).make_,
        );
    }
}
