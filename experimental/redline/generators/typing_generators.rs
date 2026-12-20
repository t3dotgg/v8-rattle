// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/typing_generators.cc, experimental/redline/generators/typing_generators.h

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__functional::function::{__Cr_function_fn_69b7d, __Cr_function_fn_78d48};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_Statement_ptr_ptr, __wrap_iter_const_Expression_ptr_ptr,
    __wrap_iter_const_Statement_ptr_ptr, op_eq___wrap_iter_Expression_ptr_ptr_ref,
    op_eq___wrap_iter_Statement_ptr_ptr_ref, op_eq___wrap_iter_const_Expression_ptr_ptr_ref,
    op_eq___wrap_iter_string_view_ptr_ref,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_BuiltinGlobal, vector_Expression_ptr, vector_KnownKey, vector_Node_ptr, vector_Statement_ptr,
    vector_Variable, vector_VariableDeclarator_ptr, vector_vector_Expression_ptr,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_Expression_ptr, initializer_list_Node_ptr, initializer_list_Statement_ptr,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_5e23;
use crate::experimental::redline::core_::ast_builder::{
    Array, Assign, Binary, Block, Break, Call, CallMethod, Const, CountedLoop, Declare, ExprStmt, Function, Id, Let,
    Member, New, Num, Object, Prop, Prop_Expression_ptr, Rest, Return, Seq, Str, Try, Update, WithDefault, Yield,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Context, Builder_Slot, JsType, js_type};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Property, Statement, assign_op, binary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::{Scope, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{GenContext, GeneratorSet, kNoRequirement, kRecursive};
use crate::experimental::redline::generators::generators::FnGenerator;
use crate::lib::initializer_list::initializer_list_const_i8_ptr;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__vector::vector::vector_string_view;

impl ArgumentLists {
    pub unsafe fn ctor(this: *mut Self, cg: *mut CodeGen, make: *mut __Cr_function_fn_78d48, max_lists: i32) {
        (*this).cg_ = cg;
        (*this).make_ = __Cr_function_fn_78d48::new(make);
        (*this).max_lists_ = max_lists.max(1) as usize;
        (*this).lists_ = vector_vector_Expression_ptr::new();
    }

    pub unsafe fn Copy_(ret: *mut vector_Expression_ptr, this: *mut Self, list: *const vector_Expression_ptr) {
        *ret = vector_Expression_ptr::new();
        let _copy = rt::guard(ret);
        vector_Expression_ptr::reserve(ret, vector_Expression_ptr::size(list));
        let mut begin_1 = vector_Expression_ptr::begin_const(list);
        let end_1 = vector_Expression_ptr::end_const(list);
        while !op_eq___wrap_iter_const_Expression_ptr_ptr_ref(begin_1, end_1) {
            let e = *begin_1.op_deref() as *const Expression;
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                ret,
                &mut Tree::Clone__Expression(CodeGen::tree((*this).cg_), e),
            );
            __wrap_iter_const_Expression_ptr_ptr::op_inc(&raw mut begin_1);
        }
        _copy.forget();
    }

    pub unsafe fn Next(ret: *mut vector_Expression_ptr, this: *mut Self, reuse_chance: f64) {
        let r: *mut Random = CodeGen::rng((*this).cg_);
        if vector_vector_Expression_ptr::empty(&raw const (*this).lists_)
            || (vector_vector_Expression_ptr::size(&raw const (*this).lists_) < (*this).max_lists_
                && !Random::Chance(r, reuse_chance))
        {
            {
                rt::temp!(t_1, vector_Expression_ptr);
                __Cr_function_fn_78d48::call(t_1.p(), &raw const (*this).make_);
                vector_vector_Expression_ptr::push_back(&raw mut (*this).lists_, t_1.live());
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

    pub unsafe fn OtherTypes(ret: *mut vector_Expression_ptr, this: *mut Self) {
        *ret = vector_Expression_ptr::new();
        let _result = rt::guard(ret);
        if vector_vector_Expression_ptr::empty(&raw const (*this).lists_) {
            _result.forget();
            return;
        }
        let r: *mut Random = CodeGen::rng((*this).cg_);
        let range_1: *mut vector_Expression_ptr = vector_vector_Expression_ptr::front(&raw mut (*this).lists_);
        let mut begin_1 = vector_Expression_ptr::begin(range_1);
        let end_1 = vector_Expression_ptr::end(range_1);
        while !op_eq___wrap_iter_Expression_ptr_ptr_ref(begin_1, end_1) {
            let arg = *begin_1.op_deref() as *const Expression;
            let old_type = ArgumentType(CodeGen::ctx((*this).cg_), arg);
            let mut type_ = old_type;
            while type_ == old_type {
                type_ = *(ArgumentLists_OtherTypes_kTypes.p() as *const JsType)
                    .add(Random::Index(r, size_of::<[JsType; 8]>() / size_of::<JsType>()));
            }
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                ret,
                &mut CodeGen::Value((*this).cg_, type_, 1),
            );
            __wrap_iter_Expression_ptr_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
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

pub unsafe fn ArgumentType(ctx: *const GenContext, argument: *const Expression) -> JsType {
    let id = Node::As_Identifier_const(argument as *const Node);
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
        string_view { __data_: c"generators.Iterable.max_length".as_ptr(), __size_: 30 },
        4.0,
        1.0,
        64.0,
        string_view {
            __data_: c"most values of a new Map, Set, generator or custom iterable that a destructuring source makes"
                .as_ptr(),
            __size_: 93,
        },
    );
}

// `{[Symbol.iterator]: function() { let i = 0; return {next: function() {
// return {done: i >= n, value: i++}; }}; }}`: a custom iterable with a
// counter (Fuzzilli's IteratorGenerator, CodeGenerators.swift:3550).
pub unsafe fn CustomIterable(ctx: *mut GenContext, length: i32) -> *mut Expression {
    let t = GenContext::tree(ctx);
    let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"i".as_ptr(), __size_: 1 });
    let result: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 2]);
        rt::temp!(t_1, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_1.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_2 = [
                        Prop(
                            t,
                            string_view { __data_: c"done".as_ptr(), __size_: 4 },
                            Binary(
                                t,
                                binary_op::kGreaterThanEq,
                                Id(t, counter) as *mut Expression,
                                Num(t, length as f64) as *mut Expression,
                            ) as *mut Expression,
                        ) as *mut Node,
                        Prop(
                            t,
                            string_view { __data_: c"value".as_ptr(), __size_: 5 },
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
        rt::temp!(t_3, vector_Statement_ptr);
        Function(
            t,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            {
                *t_4.p() = vector_string_view::new();
                t_4.live()
            },
            {
                vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                    t_3.p(),
                    initializer_list_Statement_ptr {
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
        rt::temp!(t_6, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_6.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_7 = [Prop(t, string_view { __data_: c"next".as_ptr(), __size_: 4 }, next) as *mut Node];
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
        rt::temp!(t_8, vector_Statement_ptr);
        Function(
            t,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            {
                *t_9.p() = vector_string_view::new();
                t_9.live()
            },
            {
                vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                    t_8.p(),
                    initializer_list_Statement_ptr {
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
        rt::temp!(t_11, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_11.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_12 = [Prop_Expression_ptr(
                        t,
                        Member(
                            t,
                            Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression,
                            string_view { __data_: c"iterator".as_ptr(), __size_: 8 },
                        ) as *mut Expression,
                        method,
                        true,
                    ) as *mut Node];
                    &raw const t_12
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_11.live()) as *mut Expression
    }
}

pub unsafe fn IterableSource(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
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
                        string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                            r,
                            initializer_list_const_i8_ptr {
                                __begin_: &[c"entries".as_ptr(), c"keys".as_ptr(), c"values".as_ptr()]
                                    as *const [*const i8; 3]
                                    as *const *const i8,
                                __size_: 3,
                            },
                        )),
                        &mut rt::scoped(vector_Expression_ptr::new()).0,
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
            let mut entries = vector_Expression_ptr::new();
            let _entries = rt::guard(&raw mut entries);
            for _ in 0..length {
                {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_1, vector_Expression_ptr);
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_1.p(),
                        initializer_list_Expression_ptr {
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
                    vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                        &raw mut entries,
                        &mut (Array(t, t_1.live()) as *mut Expression),
                    );
                }
            }
            return {
                rt::temp!(t_4, vector_Expression_ptr);
                let mut t_5 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, vector_Expression_ptr);
                New(t, Id(t, string_view { __data_: c"Map".as_ptr(), __size_: 3 }) as *mut Expression, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_3.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                *t_4.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut entries);
                                t_5 = [Array(t, t_4.live()) as *mut Expression];
                                &raw const t_5
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression
            };
        }
        5 => {
            return {
                let mut t_7 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_6, vector_Expression_ptr);
                New(t, Id(t, string_view { __data_: c"Set".as_ptr(), __size_: 3 }) as *mut Expression, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_6.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_7 = [CodeGen::ArrayLiteral(cg, 1)];
                                &raw const t_7
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_6.live()
                }) as *mut Expression
            };
        }
        6 => {
            // A generator object of a function that yields some values.
            let mut body = vector_Statement_ptr::new();
            let _body = rt::guard(&raw mut body);
            for _ in 0..length {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    &raw mut body,
                    &mut (ExprStmt(t, Yield(t, CodeGen::Value(cg, js_type::kUnknown, 1), false) as *mut Expression)
                        as *mut Statement),
                );
            }
            return Call(
                t,
                Function(
                    t,
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                    false,
                    true,
                ) as *mut Expression,
                &mut rt::scoped(vector_Expression_ptr::new()).0,
            ) as *mut Expression;
        }
        7 => return CustomIterable(ctx, length),
        _ => {}
    }
    CodeGen::ArrayLiteral(cg, 1)
}

pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

// A visible function, or a new function declaration (appended to `out`)
// if none is visible and the depth allows one. nullptr if neither exists.
// `*is_generator` tells if the function is a new generator function.
pub unsafe fn ExistingOrNewFunction(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector_Statement_ptr,
    is_generator: *mut bool,
) -> *mut Identifier {
    *is_generator = false;
    let f = CodeGen::Variable(cg, js_type::kFunction);
    if !f.is_null() {
        return f;
    }
    let declare = GeneratorSet::Find((*ctx).generators, string_view { __data_: c"FunctionDecl".as_ptr(), __size_: 12 });
    if declare.is_null() || (*ctx).depth >= (*ctx).max_depth {
        return std::ptr::null_mut::<Identifier>();
    }
    let mut decl = vector_Statement_ptr::new();
    let _decl = rt::guard(&raw mut decl);
    if !FnGenerator::Generate(declare as *mut FnGenerator, ctx, &raw mut decl)
        || vector_Statement_ptr::empty(&raw const decl)
    {
        return std::ptr::null_mut::<Identifier>();
    }
    let fn_ = Node::As_FunctionDeclaration(*vector_Statement_ptr::front(&raw mut decl) as *mut Node);
    if fn_.is_null() || (*fn_).base_FunctionData.name.is_null() {
        return std::ptr::null_mut::<Identifier>();
    }
    // Only the declaration: the loop makes the calls.
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(out, &mut (fn_ as *mut Statement));
    *is_generator = (*fn_).base_FunctionData.is_generator;
    Id(T(ctx), (*(*fn_).base_FunctionData.name).name)
}

pub static kHotLoopIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHotLoopIterations() {
    Tunable::ctor(
        kHotLoopIterations.p(),
        string_view { __data_: c"generators.HotLoop.iterations".as_ptr(), __size_: 29 },
        1e02,
        2.0,
        1e04,
        string_view { __data_: c"iterations of the loop that calls the function".as_ptr(), __size_: 46 },
    );
}

pub static kHotLoopGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHotLoopGuardChance() {
    Tunable::ctor(kHotLoopGuardChance.p(), string_view { __data_: c"generators.HotLoop.guard_chance".as_ptr(), __size_: 31 }, 0.5, 0.0, 1.0, string_view { __data_: c"probability that the call is in a try block whose handler ends the loop, so that an exception does not end the program".as_ptr(), __size_: 118 });
}

pub unsafe fn GenHotLoop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut is_generator: bool = false;
    let f = ExistingOrNewFunction(ctx, cg, out, &raw mut is_generator);
    if f.is_null() {
        return false;
    }
    let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"i".as_ptr(), __size_: 1 });
    rt::large!(loop_, GenContext);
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
            string_view { __data_: c"next".as_ptr(), __size_: 4 },
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression;
    }
    let mut body = CodeGen::Stmt(&raw mut lcg, call);
    if Random::Chance(r, Tunable::call(kHotLoopGuardChance.p())) {
        // A function that throws once usually throws in each iteration, so
        // the handler ends the loop.
        {
            let mut t_3 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_1.p(),
                initializer_list_Statement_ptr {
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
                Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                {
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_2.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_4 = [Break(t, string_view::__Cr_new_41bb1()) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement;
        }
    }
    {
        let mut t_6 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_5, vector_Statement_ptr);
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            out,
            &mut (CountedLoop(
                t,
                counter,
                Num(t, Tunable::AsInt(kHotLoopIterations.p()) as f64) as *mut Expression,
                Block(t, {
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_5.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_6 = [body];
                                &raw const t_6
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Statement,
            ) as *mut Statement),
        );
    }
    true
}

// True if a variable that code may assign to is visible: Fuzzilli's
// reassigning generators need one (they use randomJsVariable()).
pub unsafe fn HasMutableVariable(ctx: *const GenContext) -> bool {
    for v in rt::each(
        vector_Variable::begin_const(&raw const (*ctx).visible).__i_,
        vector_Variable::end_const(&raw const (*ctx).visible).__i_,
    ) {
        if !(*v).is_constant
            && !op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"arguments".as_ptr(), __size_: 9 })
            && !op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"eval".as_ptr(), __size_: 4 })
        {
            return true;
        }
    }
    false
}

// A key for an object pattern: a property name of the environment. Names
// like "Symbol.iterator" become computed keys, other names that are not
// identifiers become string keys.
pub unsafe fn PatternProperty(ctx: *mut GenContext, name: string_view, value: *mut Expression) -> *mut Property {
    let t = GenContext::tree(ctx);
    if IsIdentifierName(name) {
        return Prop(t, name, value);
    }
    if string_view::__Cr_starts_with_i8_ptr_const_e23b3(&raw const name, c"Symbol.".as_ptr()) {
        return Prop_Expression_ptr(
            t,
            Member(
                t,
                Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression,
                name.__Cr_substr_usize_usize_const_620df(7, usize::MAX),
            ) as *mut Expression,
            value,
            true,
        );
    }
    Prop_Expression_ptr(t, Str(t, name) as *mut Expression, value, false)
}

// Names for the properties of an object pattern: the known keys of the
// source first, if any (Fuzzilli's randomProperty()), then names of the
// environment. No name is used twice.
pub unsafe fn PatternKeys(
    ret: *mut vector_string_view,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    source: *const Expression,
    count: i32,
) {
    let mut known = vector_string_view::new();
    let _known = rt::guard(&raw mut known);
    let id = Node::As_Identifier_const(source as *const Node);
    if !id.is_null() {
        let info = Builder::InfoOf((*ctx).builder, (*id).name);
        if !info.is_null() {
            let range_1: *const vector_KnownKey = &raw const (*info).keys;
            for key in rt::each(vector_KnownKey::begin_const(range_1).__i_, vector_KnownKey::end_const(range_1).__i_) {
                vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut known, &raw const (*key).name);
            }
        }
    }
    *ret = vector_string_view::new();
    let _keys = rt::guard(ret);
    for _ in 0..count {
        let name: string_view = if !vector_string_view::empty(&raw const known) && Random::Coin(GenContext::rng(ctx)) {
            *Random::Pick_string_view_83(GenContext::rng(ctx), &raw mut known)
        } else {
            CodeGen::PropertyName(cg)
        };
        if !op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"__proto__".as_ptr(), __size_: 9 })
            && op_eq___wrap_iter_string_view_ptr_ref(
                find_d83f(vector_string_view::begin(ret), vector_string_view::end(ret), &raw const name),
                vector_string_view::end(ret),
            )
        {
            vector_string_view::__Cr_push_back_string_view_ref_d2951(ret, &raw const name);
        }
    }
    _keys.forget();
}

pub static kDestructuringAssignArrayChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignArrayChance() {
    Tunable::ctor(
        kDestructuringAssignArrayChance.p(),
        string_view { __data_: c"generators.DestructuringAssign.array_chance".as_ptr(), __size_: 43 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability of an array pattern rather than an object pattern".as_ptr(), __size_: 61 },
    );
}

pub static kDestructuringAssignMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignMaxElements() {
    Tunable::ctor(
        kDestructuringAssignMaxElements.p(),
        string_view { __data_: c"generators.DestructuringAssign.max_elements".as_ptr(), __size_: 43 },
        5.0,
        1.0,
        16.0,
        string_view { __data_: c"most elements and holes of an array pattern".as_ptr(), __size_: 43 },
    );
}

pub static kDestructuringAssignElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignElementChance() {
    Tunable::ctor(
        kDestructuringAssignElementChance.p(),
        string_view { __data_: c"generators.DestructuringAssign.element_chance".as_ptr(), __size_: 45 },
        0.7,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an element of an array pattern has a target rather than a hole".as_ptr(),
            __size_: 79,
        },
    );
}

pub static kDestructuringAssignMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignMaxProperties() {
    Tunable::ctor(
        kDestructuringAssignMaxProperties.p(),
        string_view { __data_: c"generators.DestructuringAssign.max_properties".as_ptr(), __size_: 45 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most properties of an object pattern".as_ptr(), __size_: 36 },
    );
}

pub static kDestructuringAssignRestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignRestChance() {
    Tunable::ctor(
        kDestructuringAssignRestChance.p(),
        string_view { __data_: c"generators.DestructuringAssign.rest_chance".as_ptr(), __size_: 42 },
        0.33,
        0.0,
        1.0,
        string_view { __data_: c"probability that the pattern ends with a ...rest target".as_ptr(), __size_: 55 },
    );
}

pub static kDestructuringAssignDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringAssignDefaultChance() {
    Tunable::ctor(
        kDestructuringAssignDefaultChance.p(),
        string_view { __data_: c"generators.DestructuringAssign.default_chance".as_ptr(), __size_: 45 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that a target gets a default value".as_ptr(), __size_: 46 },
    );
}

pub unsafe fn GenDestructuringAssign(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = T(ctx);
    if !HasMutableVariable(ctx) {
        return false;
    }
    let target = GenDestructuringAssign_Lambda { cg, r, t: &raw mut t };
    let mut has_target: bool = false;
    let mut pattern: *mut Expression = std::ptr::null_mut::<Expression>();
    let mut source: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kDestructuringAssignArrayChance.p())) {
        let array = Tree::New_ArrayPattern(t, -1, -1);
        let count = Random::Index(r, Tunable::AsInt(kDestructuringAssignMaxElements.p()) as usize) as i32;
        for _ in 0..count {
            if Random::Chance(r, Tunable::call(kDestructuringAssignElementChance.p())) {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut (*array).elements,
                    &mut GenDestructuringAssign_Lambda::call(&raw const target),
                );
                has_target = true;
            } else {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut (*array).elements,
                    &mut std::ptr::null_mut::<Expression>(),
                );
            }
        }
        if has_target && Random::Chance(r, Tunable::call(kDestructuringAssignRestChance.p())) {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut (*array).elements,
                &mut (Rest(t, CodeGen::Target(cg)) as *mut Expression),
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
            let mut range_1 = rt::room!(vector_string_view);
            PatternKeys(&raw mut range_1, ctx, cg, source, count);
            let ___range3 = rt::guard(&raw mut range_1);
            for key in rt::values(
                vector_string_view::begin(&raw mut range_1).__i_,
                vector_string_view::end(&raw mut range_1).__i_,
            ) {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut (*object).properties,
                    &mut (PatternProperty(ctx, key, GenDestructuringAssign_Lambda::call(&raw const target))
                        as *mut Node),
                );
                has_target = true;
            }
        }
        if Random::Chance(r, Tunable::call(kDestructuringAssignRestChance.p())) {
            vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                &raw mut (*object).properties,
                &mut &raw mut (*Rest(t, CodeGen::Target(cg))).base.base,
            );
        }
        pattern = object as *mut Expression;
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        out,
        &mut CodeGen::Stmt(cg, Assign(t, pattern, source, assign_op::kAssign) as *mut Expression),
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
        string_view { __data_: c"generators.ForOfPattern.max_statements".as_ptr(), __size_: 38 },
        3.0,
        1.0,
        64.0,
        string_view { __data_: c"most statements in the loop body".as_ptr(), __size_: 32 },
    );
}

pub static kForOfPatternObjectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternObjectChance() {
    Tunable::ctor(
        kForOfPatternObjectChance.p(),
        string_view { __data_: c"generators.ForOfPattern.object_chance".as_ptr(), __size_: 37 },
        0.4,
        0.0,
        1.0,
        string_view { __data_: c"probability of an object pattern rather than an array pattern".as_ptr(), __size_: 61 },
    );
}

pub static kForOfPatternAssignChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternAssignChance() {
    Tunable::ctor(
        kForOfPatternAssignChance.p(),
        string_view { __data_: c"generators.ForOfPattern.assign_chance".as_ptr(), __size_: 37 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the loop head assigns to existing targets rather than declaring new variables"
                .as_ptr(),
            __size_: 94,
        },
    );
}

pub static kForOfPatternForInChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternForInChance() {
    Tunable::ctor(
        kForOfPatternForInChance.p(),
        string_view { __data_: c"generators.ForOfPattern.for_in_chance".as_ptr(), __size_: 37 },
        0.15,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of a for-in loop: its array pattern splits each key string".as_ptr(),
            __size_: 70,
        },
    );
}

pub static kForOfPatternAwaitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternAwaitChance() {
    Tunable::ctor(
        kForOfPatternAwaitChance.p(),
        string_view { __data_: c"generators.ForOfPattern.await_chance".as_ptr(), __size_: 36 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability of for await when in an async function".as_ptr(), __size_: 50 },
    );
}

pub static kForOfPatternMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternMaxElements() {
    Tunable::ctor(
        kForOfPatternMaxElements.p(),
        string_view { __data_: c"generators.ForOfPattern.max_elements".as_ptr(), __size_: 36 },
        4.0,
        1.0,
        16.0,
        string_view { __data_: c"most elements and holes of an array pattern".as_ptr(), __size_: 43 },
    );
}

pub static kForOfPatternElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternElementChance() {
    Tunable::ctor(
        kForOfPatternElementChance.p(),
        string_view { __data_: c"generators.ForOfPattern.element_chance".as_ptr(), __size_: 38 },
        0.8,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an element of an array pattern has a target rather than a hole".as_ptr(),
            __size_: 79,
        },
    );
}

pub static kForOfPatternMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternMaxProperties() {
    Tunable::ctor(
        kForOfPatternMaxProperties.p(),
        string_view { __data_: c"generators.ForOfPattern.max_properties".as_ptr(), __size_: 38 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most properties of an object pattern".as_ptr(), __size_: 36 },
    );
}

pub static kForOfPatternRestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternRestChance() {
    Tunable::ctor(
        kForOfPatternRestChance.p(),
        string_view { __data_: c"generators.ForOfPattern.rest_chance".as_ptr(), __size_: 35 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that the pattern ends with a ...rest target".as_ptr(), __size_: 55 },
    );
}

pub static kForOfPatternDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfPatternDefaultChance() {
    Tunable::ctor(
        kForOfPatternDefaultChance.p(),
        string_view { __data_: c"generators.ForOfPattern.default_chance".as_ptr(), __size_: 38 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that a target gets a default value".as_ptr(), __size_: 46 },
    );
}

// A source whose elements an array pattern can destructure. Its elements
// are iterable themselves: pairs of a Map or of entries(), arrays, or the
// characters of a string.
pub unsafe fn PairsSource(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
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
                    string_view { __data_: c"entries".as_ptr(), __size_: 7 },
                    &mut rt::scoped(vector_Expression_ptr::new()).0,
                ) as *mut Expression;
            }
        }
        3 => {
            return {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, vector_Expression_ptr);
                CallMethod(
                    t,
                    Id(t, string_view { __data_: c"Object".as_ptr(), __size_: 6 }) as *mut Expression,
                    string_view { __data_: c"entries".as_ptr(), __size_: 7 },
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_1.p(),
                            initializer_list_Expression_ptr {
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
    let mut rows = vector_Expression_ptr::new();
    let _rows = rt::guard(&raw mut rows);
    let length: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableMaxLength.p()).wrapping_sub(1), 0.5));
    for _ in 0..length {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut rows,
            &mut CodeGen::ArrayLiteral(cg, 1),
        );
    }
    Array(t, &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut rows)).0) as *mut Expression
}

// A source whose elements an object pattern can destructure: elements that
// are not null or undefined.
pub unsafe fn ObjectsSource(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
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
    let mut objects = vector_Expression_ptr::new();
    let _objects = rt::guard(&raw mut objects);
    let length: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableMaxLength.p()).wrapping_sub(1), 0.5));
    for _ in 0..length {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut objects,
            &mut CodeGen::ObjectLiteral(cg, 1),
        );
    }
    Array(t, &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut objects)).0)
        as *mut Expression
}

pub unsafe fn GenForOfPattern(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = T(ctx);
    let for_in = Random::Chance(r, Tunable::call(kForOfPatternForInChance.p()));
    let object: bool = !for_in && Random::Chance(r, Tunable::call(kForOfPatternObjectChance.p()));
    let assign: bool = HasMutableVariable(ctx) && Random::Chance(r, Tunable::call(kForOfPatternAssignChance.p()));
    let is_const = Random::Coin(r);
    rt::large!(inner, GenContext);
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
    let mut pattern: *mut Expression = std::ptr::null_mut::<Expression>();
    let mut source: *mut Expression = std::ptr::null_mut::<Expression>();
    if object {
        let p = Tree::New_ObjectPattern(t, -1, -1);
        source = ObjectsSource(ctx, cg);
        let count: i32 = 1i32.wrapping_add(Random::SmallCount(
            r,
            Tunable::AsInt(kForOfPatternMaxProperties.p()).wrapping_sub(1),
            0.5,
        ));
        {
            let mut range_1 = rt::room!(vector_string_view);
            PatternKeys(&raw mut range_1, ctx, cg, source, count);
            let ___range3 = rt::guard(&raw mut range_1);
            for key in rt::values(
                vector_string_view::begin(&raw mut range_1).__i_,
                vector_string_view::end(&raw mut range_1).__i_,
            ) {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut (*p).properties,
                    &mut (PatternProperty(
                        ctx,
                        key,
                        GenForOfPattern_Lambda_492::call(&raw const target, js_type::kUnknown),
                    ) as *mut Node),
                );
            }
        }
        if Random::Chance(r, Tunable::call(kForOfPatternRestChance.p())) {
            vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                &raw mut (*p).properties,
                &mut (GenForOfPattern_Lambda_506::call(&raw const rest, js_type::kObject) as *mut Node),
            );
        }
        pattern = p as *mut Expression;
    } else {
        let p = Tree::New_ArrayPattern(t, -1, -1);
        source = if for_in { CodeGen::ObjectLike(cg) } else { PairsSource(ctx, cg) };
        let count: i32 =
            1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kForOfPatternMaxElements.p()) as usize) as i32);
        let mut has_target: bool = false;
        for i in 0..count {
            if Random::Chance(r, Tunable::call(kForOfPatternElementChance.p())) || i == count.wrapping_sub(1) {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut (*p).elements,
                    &mut GenForOfPattern_Lambda_492::call(
                        &raw const target,
                        if for_in { js_type::kString } else { js_type::kUnknown },
                    ),
                );
                has_target = true;
            } else {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut (*p).elements,
                    &mut std::ptr::null_mut::<Expression>(),
                );
            }
        }
        if has_target && Random::Chance(r, Tunable::call(kForOfPatternRestChance.p())) {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut (*p).elements,
                &mut GenForOfPattern_Lambda_506::call(&raw const rest, js_type::kArray),
            );
        }
        pattern = p as *mut Expression;
    }
    let mut icg = CodeGen::new(inner);
    let body: *mut Statement = {
        rt::temp!(t_1, vector_Statement_ptr);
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
            string_view { __data_: c"x".as_ptr(), __size_: 1 },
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
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(out, &mut (loop_ as *mut Statement));
        return true;
    }
    let loop_ = Tree::New_ForOfStatement(t, -1, -1);
    (*loop_).left = left;
    (*loop_).right = source;
    (*loop_).body = body;
    (*loop_).is_await = (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::Chance(r, Tunable::call(kForOfPatternAwaitChance.p()));
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(out, &mut (loop_ as *mut Statement));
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
        let mut e: *mut Expression = std::ptr::null_mut::<Expression>();
        if *(*this).assign {
            e = CodeGen::Target((*this).cg);
        } else {
            let name = Builder::FreshName((*(*this).ctx).builder, string_view { __data_: c"d".as_ptr(), __size_: 1 });
            GenContext::Declare((*this).inner, name, type_, *(*this).is_const);
            e = Id(*(*this).t, name) as *mut Expression;
        }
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
        let name = Builder::FreshName((*(*this).ctx).builder, string_view { __data_: c"rest".as_ptr(), __size_: 4 });
        GenContext::Declare((*this).inner, name, type_, *(*this).is_const);
        Rest(*(*this).t, Id(*(*this).t, name) as *mut Expression) as *mut Expression
    }
}

pub unsafe fn GenSharedNameDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let init = CodeGen::Value(cg, js_type::kUnknown, 1);
    let s = CodeGen::SharedNameStatement(cg, init, ArgumentType(ctx, init));
    if s.is_null() {
        return false;
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const s);
    true
}

pub static kEvalCodeMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalCodeMaxStatements() {
    Tunable::ctor(
        kEvalCodeMaxStatements.p(),
        string_view { __data_: c"generators.EvalCode.max_statements".as_ptr(), __size_: 34 },
        3.0,
        1.0,
        32.0,
        string_view { __data_: c"most generated statements in the evaluated code".as_ptr(), __size_: 47 },
    );
}

pub static kEvalCodeIndirectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalCodeIndirectChance() {
    Tunable::ctor(
        kEvalCodeIndirectChance.p(),
        string_view { __data_: c"generators.EvalCode.indirect_chance".as_ptr(), __size_: 35 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of an indirect eval: the code runs in the global scope and sees no local variable"
                .as_ptr(),
            __size_: 93,
        },
    );
}

pub static kEvalCodeGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalCodeGuardChance() {
    Tunable::ctor(
        kEvalCodeGuardChance.p(),
        string_view { __data_: c"generators.EvalCode.guard_chance".as_ptr(), __size_: 32 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the eval call is in a try block, so that an exception does not end the program"
                .as_ptr(),
            __size_: 95,
        },
    );
}

pub unsafe fn GenEvalCode(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let indirect = Random::Chance(r, Tunable::call(kEvalCodeIndirectChance.p()));
    rt::large!(code, GenContext);
    GenContext::Inner(code, ctx, false, false);
    let _code = rt::guard(code);
    // Eval code is a script: no return, yield, await, break, continue or
    // super access, and no enclosing labels.
    let s: *mut Builder_Context = &raw mut (*code).syntax;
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
    vector_string_view::clear(&raw mut (*s).labels);
    if indirect {
        (*s).strict = false;
        (*s).has_arguments = false;
        vector_Variable::clear(&raw mut (*code).visible);
    }
    let mut ccg = CodeGen::new(code);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut ccg,
        code,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kEvalCodeMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(&raw mut body);
    if vector_Statement_ptr::empty(&raw const body) {
        return false;
    }
    let mut options = PrintOptions::new();
    options.pretty = false;
    let mut source = rt::room!(string);
    string::ctor(&raw mut source);
    let _source = rt::guard(&raw mut source);
    let mut begin_1 = vector_Statement_ptr::begin(&raw mut body);
    let end_1 = vector_Statement_ptr::end(&raw mut body);
    while !op_eq___wrap_iter_Statement_ptr_ptr_ref(begin_1, end_1) {
        let statement = *begin_1.op_deref() as *const Statement;
        if !string::empty(&raw const source) {
            string::op_add_assign(&raw mut source, b' ' as i8);
        }
        {
            rt::temp!(t_1, string);
            Print(t_1.p(), statement as *const Node, &raw const options);
            string::op_add_assign_string_ref(&raw mut source, t_1.live())
        };
        __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut begin_1);
    }
    let mut callee = Id(t, string_view { __data_: c"eval".as_ptr(), __size_: 4 }) as *mut Expression;
    if indirect {
        {
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_2, vector_Expression_ptr);
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_2.p(),
                initializer_list_Expression_ptr {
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
        rt::temp!(t_4, vector_Expression_ptr);
        CodeGen::Stmt(
            cg,
            Call(t, callee, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_4.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_5 = [Str(t, string::to_string_view(&raw const source)) as *mut Expression];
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
            rt::temp!(t_6, vector_Statement_ptr);
            rt::temp!(t_8, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_6.p(),
                initializer_list_Statement_ptr {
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
                Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                {
                    *t_8.p() = vector_Statement_ptr::new();
                    t_8.live()
                },
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement;
        }
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const call);
    true
}

pub static kBuiltinReassignMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinReassignMaxStatements() {
    Tunable::ctor(
        kBuiltinReassignMaxStatements.p(),
        string_view { __data_: c"generators.BuiltinReassign.max_statements".as_ptr(), __size_: 41 },
        3.0,
        0.0,
        32.0,
        string_view {
            __data_: c"most generated statements that run while the global has its new value".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kBuiltinReassignCallableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinReassignCallableChance() {
    Tunable::ctor(
        kBuiltinReassignCallableChance.p(),
        string_view { __data_: c"generators.BuiltinReassign.callable_chance".as_ptr(), __size_: 42 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that the new value of the global is callable".as_ptr(), __size_: 56 },
    );
}

// True if `name` refers to the global object at this position. Then no
// variable and no binding of the tree has this name, and no scope is
// dynamic.
pub unsafe fn IsGlobalHere(ctx: *mut GenContext, name: string_view) -> bool {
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
    let analysis: *mut ScopeAnalysis = Builder::scopes((*ctx).builder);
    let mut scope = ScopeAnalysis::ScopeOf(analysis, (*ctx).slot.owner) as *const Scope;
    while !scope.is_null() {
        if raw_hash_set_5e23::contains_string_view(&raw const (*scope).by_name.base.base, &raw const name)
            || Scope::is_dynamic(scope)
        {
            return false;
        }
        scope = (*scope).parent;
    }
    true
}

pub unsafe fn GenBuiltinReassign(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    let range_1: *const vector_BuiltinGlobal = Environment::globals((*ctx).env);
    for g in rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_) {
        if !op_eq_i8_char_traits_i8_1((*g).name, string_view { __data_: c"undefined".as_ptr(), __size_: 9 })
            && !op_eq_i8_char_traits_i8_1((*g).name, string_view { __data_: c"NaN".as_ptr(), __size_: 3 })
            && !op_eq_i8_char_traits_i8_1((*g).name, string_view { __data_: c"Infinity".as_ptr(), __size_: 8 })
            && IsIdentifierName((*g).name)
            && IsGlobalHere(ctx, (*g).name)
        {
            vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut names, &raw const (*g).name);
        }
    }
    if vector_string_view::empty(&raw const names) {
        return false;
    }
    let global = *Random::Pick_string_view_83(r, &raw mut names);
    let saved = Builder::FreshName((*ctx).builder, string_view { __data_: c"saved".as_ptr(), __size_: 5 });
    rt::large!(inner, GenContext);
    GenContext::Inner(inner, ctx, false, false);
    let _inner = rt::guard(inner);
    let mut icg = CodeGen::new(inner);
    let value: *mut Expression = if Random::Chance(r, Tunable::call(kBuiltinReassignCallableChance.p())) {
        CodeGen::Callable(&raw mut icg)
    } else {
        CodeGen::Value(&raw mut icg, js_type::kUnknown, 1)
    };
    let mut body = rt::room!(vector_Statement_ptr);
    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
        &raw mut body,
        initializer_list_Statement_ptr {
            __begin_: &[CodeGen::Stmt(
                &raw mut icg,
                Assign(t, Id(t, global) as *mut Expression, value, assign_op::kAssign) as *mut Expression,
            )] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _body = rt::guard(&raw mut body);
    let mut more = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut more,
        &raw mut icg,
        inner,
        Random::SmallCount(r, Tunable::AsInt(kBuiltinReassignMaxStatements.p()), 0.5),
    );
    let _more = rt::guard(&raw mut more);
    vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
        &raw mut body,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(&raw mut body)),
        vector_Statement_ptr::begin(&raw mut more),
        vector_Statement_ptr::end(&raw mut more),
    );
    let mut restore = rt::room!(vector_Statement_ptr);
    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
        &raw mut restore,
        initializer_list_Statement_ptr {
            __begin_: &[CodeGen::Stmt(
                &raw mut icg,
                Assign(t, Id(t, global) as *mut Expression, Id(t, saved) as *mut Expression, assign_op::kAssign)
                    as *mut Expression,
            )] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _restore = rt::guard(&raw mut restore);
    {
        rt::temp!(t_2, vector_Statement_ptr);
        rt::temp!(t_3, vector_Statement_ptr);
        let mut t_4 = rt::room!([*mut Statement; 2]);
        rt::temp!(t_1, vector_Statement_ptr);
        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
            t_1.p(),
            initializer_list_Statement_ptr {
                __begin_: {
                    t_4 = [
                        Const(t, saved, Id(t, global) as *mut Expression) as *mut Statement,
                        Try(
                            t,
                            {
                                *t_2.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                                t_2.live()
                            },
                            Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                            {
                                *t_3.p() = vector_Statement_ptr::new();
                                t_3.live()
                            },
                            &raw mut restore,
                        ) as *mut Statement,
                    ];
                    &raw const t_4
                } as *const *mut Statement,
                __size_: 2,
            },
        );
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            out,
            &mut (Block(t, t_1.live()) as *mut Statement),
        );
    }
    true
}

pub unsafe fn RegisterTypingGenerators(add: *const __Cr_function_fn_69b7d) {
    __Cr_function_fn_69b7d::call(
        add,
        c"HotLoop".as_ptr(),
        c"for (let i = 0; i < 100; i++) f(args); with the same args".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenHotLoop),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"DestructuringAssign".as_ptr(),
        c"[a, o.p, ...r] = iterable / ({x: a, ...r} = o)".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenDestructuringAssign),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"ForOfPattern".as_ptr(),
        c"for (const [a, , b] of pairs) / for ({x: o.p} of objs)".as_ptr(),
        0.8,
        kRecursive,
        Some(GenForOfPattern),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"EvalCode".as_ptr(),
        c"eval(\"<generated code>\") / (0, eval)(\"...\")".as_ptr(),
        0.4,
        kRecursive,
        Some(GenEvalCode),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"SharedNameDecl".as_ptr(),
        c"var a = v / let b = v / c = v over a shared name pool".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenSharedNameDecl),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"BuiltinReassign".as_ptr(),
        c"{ const s = Intl; try { Intl = v; ... } catch {} finally { Intl = s; } }".as_ptr(),
        0.4,
        kRecursive,
        Some(GenBuiltinReassign),
    );
}

// The argument lists for the calls of one function in a JIT warm-up, after
// Fuzzilli's chooseArgumentLists() (V8CommonProfile.swift:155-194). The
// first call gets the first list. A later call reuses an earlier list with
// a given probability, else it gets a new list. There are at most
// `max_lists` lists. A reused list is a copy of the same expressions, so
// that the function sees the same types again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentLists {
    pub cg_: *mut CodeGen,
    pub make_: __Cr_function_fn_78d48,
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
        vector_vector_Expression_ptr::dtor(&raw mut (*this).lists_);
        __Cr_function_fn_78d48::dtor(&raw mut (*this).make_);
    }
}
