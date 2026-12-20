// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/typing_generators.cc, experimental/redline/generators/typing_generators.h

use crate::experimental::redline::copies::lib::functional;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, assign, binary, block, break_, call, call_method, const_, counted_loop, declare, expr_stmt, id, let_, make,
    member, num, object, prop, prop_expression, rest, return_, seq, str_, try_, update, with_default, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderSlot, JsType};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrayPattern, AssignOp, BinaryOp, Expression, ForInStatement, ForOfStatement, FunctionDeclaration, Identifier,
    Node, ObjectPattern, Property, Statement, UpdateOp, VariableKind,
};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::{Scope, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement, GeneratorSet};
use crate::experimental::redline::generators::generators::FnGenerator;
use crate::lib::algorithm::find_ptr___wrap_iter;
use crate::lib::functional::function;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringViewBasicStringViewConstBinding;
use crate::lib::vector::{
    VectorBuiltinGlobalAllocator, VectorExpressionPtrAllocator, VectorExpressionPtrVectorAllocator,
    VectorKnownKeyAllocator, VectorNodePtrAllocator, VectorStatementPtrAllocator, VectorStringViewAllocator,
    VectorVariableAllocator, VectorVariableDeclarator,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyBase, FlatHashMapPolicyBinding};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeBinding;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set;

/// The argument lists for the calls of one function in a JIT warm-up, after
/// Fuzzilli's chooseArgumentLists() (V8CommonProfile.swift:155-194). The
/// first call gets the first list. A later call reuses an earlier list with
/// a given probability, else it gets a new list. There are at most
/// `max_lists` lists. A reused list is a copy of the same expressions, so
/// that the function sees the same types again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentLists {
    pub cg: *mut CodeGen,
    pub make: function<*mut VectorExpressionPtrAllocator>,
    pub max_lists: usize,
    pub lists: VectorExpressionPtrVectorAllocator,
}

impl ArgumentLists {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorExpressionPtrVectorAllocator::destroy_2(&raw mut (*this).lists);
        <function<*mut VectorExpressionPtrAllocator>>::destroy(&raw mut (*this).make);
    }
}

impl rt::Destroy for ArgumentLists {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArgumentLists) { ArgumentLists::destroy(this) }
}

impl ArgumentLists {
    // --- helpers
    // -------------------------------------------------------------------

    pub unsafe fn construct(
        this: *mut Self,
        cg: *mut CodeGen,
        make: *mut function<*mut VectorExpressionPtrAllocator>,
        max_lists: i32,
    ) {
        (*this).cg = cg;
        (*this).make = <function<*mut VectorExpressionPtrAllocator>>::new_move(make);
        (*this).max_lists = max_lists.max(1) as usize;
        (*this).lists = VectorExpressionPtrVectorAllocator::new();
    }

    pub unsafe fn copy(
        ret: *mut VectorExpressionPtrAllocator,
        this: *mut Self,
        list: *const VectorExpressionPtrAllocator,
    ) {
        *ret = VectorExpressionPtrAllocator::new();
        let _copy = rt::guard(ret);
        VectorExpressionPtrAllocator::reserve(ret, VectorExpressionPtrAllocator::size(list));
        let mut begin = VectorExpressionPtrAllocator::begin_const(list);
        let end = VectorExpressionPtrAllocator::end_const(list);
        while !eq_wrap_iter_wrap_iter::<*mut Expression>(begin, end) {
            let e = *begin.deref() as *const Expression;
            VectorExpressionPtrAllocator::push_back_move_move(
                ret,
                Tree::clone_node::<Expression>(CodeGen::tree((*this).cg), e),
            );
            __wrap_iter::<*const *mut Expression>::inc(&raw mut begin);
        }
        core::mem::forget(_copy);
    }

    /// The arguments for the next call.
    pub unsafe fn next(ret: *mut VectorExpressionPtrAllocator, this: *mut Self, reuse_chance: f64) {
        let r = CodeGen::rng((*this).cg);
        if VectorExpressionPtrVectorAllocator::empty(&raw const (*this).lists)
            || (VectorExpressionPtrVectorAllocator::size(&raw const (*this).lists) < (*this).max_lists
                && !Random::chance(r, reuse_chance))
        {
            {
                rt::temp!(t, VectorExpressionPtrAllocator);
                <function<*mut VectorExpressionPtrAllocator>>::call_2(t.p(), &raw const (*this).make);
                VectorExpressionPtrVectorAllocator::push_back_move(&raw mut (*this).lists, t.live());
            }
            // The stored list stays unused in the tree: each call gets a copy.
            Self::copy(ret, this, VectorExpressionPtrVectorAllocator::back(&raw mut (*this).lists));
            return;
        }
        Self::copy(
            ret,
            this,
            VectorExpressionPtrVectorAllocator::index(
                &raw mut (*this).lists,
                Random::index(r, VectorExpressionPtrVectorAllocator::size(&raw const (*this).lists)),
            ),
        );
    }

    /// Arguments of other types than the first list, for a call that makes
    /// the optimized code deoptimize. Empty if the first list is empty.
    pub unsafe fn other_types(ret: *mut VectorExpressionPtrAllocator, this: *mut Self) {
        *ret = VectorExpressionPtrAllocator::new();
        let _result = rt::guard(ret);
        if VectorExpressionPtrVectorAllocator::empty(&raw const (*this).lists) {
            core::mem::forget(_result);
            return;
        }
        let r = CodeGen::rng((*this).cg);
        let range = VectorExpressionPtrVectorAllocator::front(&raw mut (*this).lists);
        let mut begin = VectorExpressionPtrAllocator::begin(range);
        let end = VectorExpressionPtrAllocator::end(range);
        while !eq_wrap_iter::<*mut Expression>(begin, end) {
            let arg = *begin.deref() as *const Expression;
            let old_type = argument_type(CodeGen::ctx((*this).cg), arg);
            let mut type_ = old_type;
            while type_ == old_type {
                type_ = *(OTHER_TYPES_TYPES.p() as *const JsType)
                    .add(Random::index(r, size_of::<[JsType; 8]>() / size_of::<JsType>()));
            }
            VectorExpressionPtrAllocator::push_back_move_move(ret, CodeGen::value((*this).cg, type_, 1));
            __wrap_iter::<*mut *mut Expression>::inc_2(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}

pub static OTHER_TYPES_TYPES: rt::Const<[JsType; 8]> = rt::Const::new([
    JsType::Number,
    JsType::String,
    JsType::Boolean,
    JsType::Object,
    JsType::Array,
    JsType::Nullish,
    JsType::BigInt,
    JsType::Function,
]);

/// The type of an argument expression: the type of the visible variable
/// that it names, or the guess for the expression.
pub unsafe fn argument_type(ctx: *const GenContext, argument: *const Expression) -> JsType {
    let id = Node::as_const::<Identifier, { Identifier::KIND as u8 }>(argument as *const Node);
    if !id.is_null() {
        for v in rt::each(
            VectorVariableAllocator::begin_const(&raw const (*ctx).visible).__i,
            VectorVariableAllocator::end_const(&raw const (*ctx).visible).__i,
        ) {
            if eq((*v).name, (*id).name) {
                return (*v).type_;
            }
        }
    }
    Builder::guess_type(argument)
}

pub static ITERABLE_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_max_length() {
    Tunable::construct(
        ITERABLE_MAX_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Iterable.max_length".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most values of a new Map, Set, generator or custom iterable that a destructuring source makes"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

/// `{[Symbol.iterator]: function() { let i = 0; return {next: function() {
/// return {done: i >= n, value: i++}; }}; }}`: a custom iterable with a
/// counter (Fuzzilli's IteratorGenerator, CodeGenerators.swift:3550).
pub unsafe fn custom_iterable(ctx: *mut GenContext, length: i32) -> *mut Expression {
    let t = GenContext::tree(ctx);
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let result: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 2]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [
                        prop(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"done".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            },
                            binary(
                                t,
                                BinaryOp::GreaterThanEq,
                                id(t, counter) as *mut Expression,
                                num(t, length as f64) as *mut Expression,
                            ) as *mut Expression,
                        ) as *mut Node,
                        prop(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"value".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            update(t, UpdateOp::Increment, false, id(t, counter) as *mut Expression) as *mut Expression,
                        ) as *mut Node,
                    ];
                    &raw const t_2
                } as *const *mut Node,
                __size: 2,
            },
        );
        object(t, t_3.live()) as *mut Expression
    };
    let next: *mut Expression = {
        rt::temp!(t_2, VectorStringViewAllocator);
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        ast_builder::function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                *t_2.p() = VectorStringViewAllocator::new();
                t_2.live()
            },
            {
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_4 = [return_(t, result) as *mut Statement];
                            &raw const t_4
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                t_3.live()
            },
            false,
            false,
        ) as *mut Expression
    };
    let iterator: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"next".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        next,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    };
    let method: *mut Expression = {
        rt::temp!(t_2, VectorStringViewAllocator);
        let mut t_3 = rt::room!([*mut Statement; 2]);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        ast_builder::function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                *t_2.p() = VectorStringViewAllocator::new();
                t_2.live()
            },
            {
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_3 = [
                                let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement,
                                return_(t, iterator) as *mut Statement,
                            ];
                            &raw const t_3
                        } as *const *mut Statement,
                        __size: 2,
                    },
                );
                t_4.live()
            },
            false,
            false,
        ) as *mut Expression
    };
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [prop_expression(
                        t,
                        member(
                            t,
                            id(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Symbol".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"iterator".as_ptr(),
                                __size: 8,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        method,
                        /* computed= */ true,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    }
}

/// An iterable of any kind. It is a visible array, string, Map, Set or typed
/// array, or an iterator over one of them. It can also be a new Map or Set,
/// a generator object, or an object with a [Symbol.iterator] method.
pub unsafe fn iterable_source(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let length: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(ITERABLE_MAX_LENGTH.p()).wrapping_sub(1), 0.5));
    match Random::index(r, 9) {
        0 => {
            let v = CodeGen::variable(cg, JsType::Array);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        1 => {
            let v = CodeGen::variable(cg, JsType::String);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        2 => {
            let v = CodeGen::variable(cg, if Random::coin(r) { JsType::Map } else { JsType::Set });
            if !v.is_null() {
                return if Random::coin(r) {
                    v as *mut Expression
                } else {
                    call_method(
                        t,
                        v as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[c"entries".as_ptr(), c"keys".as_ptr(), c"values".as_ptr()]
                                    as *const [*const i8; 3]
                                    as *const *const i8,
                                __size: 3,
                            },
                        )),
                        &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                    ) as *mut Expression
                };
            }
        }
        3 => {
            let v = CodeGen::variable(cg, JsType::TypedArray);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        4 => {
            // new Map([[k, v], ...])
            rt::scoped!(VectorExpressionPtrAllocator, entries = VectorExpressionPtrAllocator::new());
            for _ in 0..length {
                {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1), CodeGen::value(cg, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut entries,
                        array(t, t_3.live()) as *mut Expression,
                    );
                }
            }
            return {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Map".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut entries);
                                    t_4 = [array(t, t_2.live()) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            };
        }
        5 => {
            return {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                make(
                    t,
                    id(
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
                                    t_2 = [CodeGen::array_literal(cg, 1)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            };
        }
        6 => {
            // A generator object of a function that yields some values.
            rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
            for _ in 0..length {
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut body,
                    expr_stmt(t, yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression)
                        as *mut Statement,
                );
            }
            return call(
                t,
                ast_builder::function(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                    false,
                    true,
                ) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression;
        }
        7 => return custom_iterable(ctx, length),
        _ => {}
    }
    CodeGen::array_literal(cg, 1)
}

pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

/// A visible function, or a new function declaration (appended to `out`)
/// if none is visible and the depth allows one. nullptr if neither exists.
/// `*is_generator` tells if the function is a new generator function.
pub unsafe fn existing_or_new_function(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    is_generator: *mut bool,
) -> *mut Identifier {
    *is_generator = false;
    let f = CodeGen::variable(cg, JsType::Function);
    if !f.is_null() {
        return f;
    }
    let declare = GeneratorSet::find(
        (*ctx).generators,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"FunctionDecl".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    );
    if declare.is_null() || (*ctx).depth >= (*ctx).max_depth {
        return std::ptr::null_mut::<Identifier>();
    }
    rt::scoped!(VectorStatementPtrAllocator, decl = VectorStatementPtrAllocator::new());
    if !FnGenerator::generate(declare as *mut FnGenerator, ctx, &raw mut decl)
        || VectorStatementPtrAllocator::empty(&raw const decl)
    {
        return std::ptr::null_mut::<Identifier>();
    }
    let fn_ = Node::as_::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(
        *VectorStatementPtrAllocator::front(&raw mut decl) as *mut Node,
    );
    if fn_.is_null() || (*fn_).base_function_data.name.is_null() {
        return std::ptr::null_mut::<Identifier>();
    }
    // Only the declaration: the loop makes the calls.
    VectorStatementPtrAllocator::push_back_move_move(out, fn_ as *mut Statement);
    *is_generator = (*fn_).base_function_data.is_generator;
    id(t(ctx), (*(*fn_).base_function_data.name).name)
}

// --- functions and JIT
// ---------------------------------------------------------

pub static HOT_LOOP_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_hot_loop_iterations() {
    Tunable::construct(
        HOT_LOOP_ITERATIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HotLoop.iterations".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        1e02,
        2.0,
        1e04,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"iterations of the loop that calls the function".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOT_LOOP_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_hot_loop_guard_chance() {
    Tunable::construct(HOT_LOOP_GUARD_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.HotLoop.guard_chance".as_ptr(), __size: 31, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the call is in a try block whose handler ends the loop, so that an exception does not end the program".as_ptr(), __size: 118, _of: std::marker::PhantomData });
}

/// Fuzzilli's ForceJITCompilationThroughLoopGenerator
/// (V8CommonProfile.swift:142-151). A loop calls an existing function many
/// times with the same arguments. The function then gets stable feedback,
/// and the JIT tiers compile it without a %Optimize... call.
pub unsafe fn gen_hot_loop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut is_generator = false;
    let f = existing_or_new_function(ctx, cg, out, &raw mut is_generator);
    if f.is_null() {
        return false;
    }
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(loop_ = GenContext::inner(ctx, true, false));
    GenContext::declare(loop_, counter, JsType::Number, true);
    let mut lcg = CodeGen::new(loop_);
    // One call expression: each iteration evaluates the same arguments.
    let mut call =
        CodeGen::call_with_arguments(&raw mut lcg, id(t, (*f).name) as *mut Expression, 3) as *mut Expression;
    if is_generator {
        // The call only makes the generator object. next() runs the body.
        call = call_method(
            t,
            call,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"next".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression;
    }
    let mut body = CodeGen::stmt(&raw mut lcg, call);
    if Random::chance(r, Tunable::call(HOT_LOOP_GUARD_CHANCE.p())) {
        // A function that throws once usually throws in each iteration, so
        // the handler ends the loop.
        {
            let mut t_3 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_3 = [body];
                        &raw const t_3
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            body = try_(
                t,
                t_5.live(),
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"e".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [break_(t, basic_string_view::<i8, CharTraitsI8>::new()) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement;
        }
    }
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_5, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::push_back_move_move(
            out,
            counted_loop(
                t,
                counter,
                num(t, Tunable::as_int(HOT_LOOP_ITERATIONS.p()) as f64) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [body];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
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
pub unsafe fn has_mutable_variable(ctx: *const GenContext) -> bool {
    for v in rt::each(
        VectorVariableAllocator::begin_const(&raw const (*ctx).visible).__i,
        VectorVariableAllocator::end_const(&raw const (*ctx).visible).__i,
    ) {
        if !(*v).is_constant
            && !eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            )
            && !eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"eval".as_ptr(),
                    __size: 4,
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
pub unsafe fn pattern_property(
    ctx: *mut GenContext,
    name: basic_string_view<i8, CharTraitsI8>,
    value: *mut Expression,
) -> *mut Property {
    let t = GenContext::tree(ctx);
    if is_identifier_name(name) {
        return prop(t, name, value);
    }
    if name.starts_with_str_2(c"Symbol.".as_ptr()) {
        return prop_expression(
            t,
            member(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                name.substr_i8(7, usize::MAX),
            ) as *mut Expression,
            value,
            /* computed= */ true,
        );
    }
    prop_expression(t, str_(t, name) as *mut Expression, value, /* computed= */ false)
}

/// Names for the properties of an object pattern: the known keys of the
/// source first, if any (Fuzzilli's randomProperty()), then names of the
/// environment. No name is used twice.
pub unsafe fn pattern_keys(
    ret: *mut VectorStringViewAllocator,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    source: *const Expression,
    count: i32,
) {
    rt::scoped!(VectorStringViewAllocator, known = VectorStringViewAllocator::new());
    let id = Node::as_const::<Identifier, { Identifier::KIND as u8 }>(source as *const Node);
    if !id.is_null() {
        let info = Builder::info_of((*ctx).builder, (*id).name);
        if !info.is_null() {
            for key in rt::each(
                VectorKnownKeyAllocator::begin_const(&raw const (*info).keys).__i,
                VectorKnownKeyAllocator::end_const(&raw const (*info).keys).__i,
            ) {
                VectorStringViewAllocator::push_back(&raw mut known, (*key).name);
            }
        }
    }
    *ret = VectorStringViewAllocator::new();
    let _keys = rt::guard(ret);
    for _ in 0..count {
        let name: basic_string_view<i8, CharTraitsI8> =
            if !VectorStringViewAllocator::empty(&raw const known) && Random::coin(GenContext::rng(ctx)) {
                *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(GenContext::rng(ctx), &raw mut known)
            } else {
                CodeGen::property_name(cg)
            };
        if !eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"__proto__".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) && eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
            find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                VectorStringViewAllocator::begin(ret),
                VectorStringViewAllocator::end(ret),
                &raw const name,
            ),
            VectorStringViewAllocator::end(ret),
        ) {
            VectorStringViewAllocator::push_back(ret, name);
        }
    }
    core::mem::forget(_keys);
}

pub static DESTRUCTURING_ASSIGN_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_array_chance() {
    Tunable::construct(
        DESTRUCTURING_ASSIGN_ARRAY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DestructuringAssign.array_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of an array pattern rather than an object pattern".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_ASSIGN_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_max_elements() {
    Tunable::construct(
        DESTRUCTURING_ASSIGN_MAX_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DestructuringAssign.max_elements".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements and holes of an array pattern".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_ASSIGN_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_element_chance() {
    Tunable::construct(
        DESTRUCTURING_ASSIGN_ELEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DestructuringAssign.element_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an element of an array pattern has a target rather than a hole".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_ASSIGN_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_max_properties() {
    Tunable::construct(
        DESTRUCTURING_ASSIGN_MAX_PROPERTIES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DestructuringAssign.max_properties".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most properties of an object pattern".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_ASSIGN_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_rest_chance() {
    Tunable::construct(
        DESTRUCTURING_ASSIGN_REST_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DestructuringAssign.rest_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.33,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the pattern ends with a ...rest target".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_ASSIGN_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_default_chance() {
    Tunable::construct(
        DESTRUCTURING_ASSIGN_DEFAULT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DestructuringAssign.default_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a target gets a default value".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's DestructArrayAndReassignGenerator and
/// DestructObjectAndReassignGenerator (CodeGenerators.swift:2508, :2547).
/// A destructuring assignment stores into existing variables and members:
/// `[a, o.p, , ...r] = iterable;` or `({x: a, y: o[k], ...r} = obj);`.
pub unsafe fn gen_destructuring_assign(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    if !has_mutable_variable(ctx) {
        return false;
    }
    let target = GenDestructuringAssignClosure { cg, r, t: &raw mut t };
    let mut has_target = false;
    let pattern: *mut Expression;
    let source: *mut Expression;
    if Random::chance(r, Tunable::call(DESTRUCTURING_ASSIGN_ARRAY_CHANCE.p())) {
        let array = Tree::make_2::<ArrayPattern>(t, -1, -1);
        let count = Random::index(r, Tunable::as_int(DESTRUCTURING_ASSIGN_MAX_ELEMENTS.p()) as usize) as i32;
        for _ in 0..count {
            if Random::chance(r, Tunable::call(DESTRUCTURING_ASSIGN_ELEMENT_CHANCE.p())) {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*array).elements,
                    GenDestructuringAssignClosure::call(&raw const target),
                );
                has_target = true;
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*array).elements,
                    std::ptr::null_mut::<Expression>(),
                );
            }
        }
        if has_target && Random::chance(r, Tunable::call(DESTRUCTURING_ASSIGN_REST_CHANCE.p())) {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut (*array).elements,
                rest(t, CodeGen::target(cg)) as *mut Expression,
            );
        }
        pattern = array as *mut Expression;
        source = iterable_source(ctx, cg);
    } else {
        let object = Tree::make_2::<ObjectPattern>(t, -1, -1);
        source = CodeGen::object_like(cg);
        let count: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(DESTRUCTURING_ASSIGN_MAX_PROPERTIES.p()).wrapping_sub(1),
            0.5,
        ));
        {
            rt::object!(VectorStringViewAllocator, range = pattern_keys(ctx, cg, source, count));
            for key in
                rt::values(VectorStringViewAllocator::begin(range).__i, VectorStringViewAllocator::end(range).__i)
            {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut (*object).properties,
                    pattern_property(ctx, key, GenDestructuringAssignClosure::call(&raw const target)) as *mut Node,
                );
                has_target = true;
            }
        }
        if Random::chance(r, Tunable::call(DESTRUCTURING_ASSIGN_REST_CHANCE.p())) {
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut (*object).properties,
                &raw mut (*rest(t, CodeGen::target(cg))).base.base,
            );
        }
        pattern = object as *mut Expression;
    }
    VectorStatementPtrAllocator::push_back_move_move(
        out,
        CodeGen::stmt(cg, assign(t, pattern, source, AssignOp::Assign) as *mut Expression),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenDestructuringAssignClosure {
    pub cg: *mut CodeGen,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
}

impl GenDestructuringAssignClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let mut e = CodeGen::target((*this).cg);
        if Random::chance((*this).r, Tunable::call(DESTRUCTURING_ASSIGN_DEFAULT_CHANCE.p())) {
            e = with_default(*(*this).t, e, CodeGen::value((*this).cg, JsType::Unknown, 1)) as *mut Expression;
        }
        e
    }
}

pub static FOR_OF_PATTERN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_max_statements() {
    Tunable::construct(
        FOR_OF_PATTERN_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.max_statements".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the loop body".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_OBJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_object_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_OBJECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.object_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of an object pattern rather than an array pattern".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_ASSIGN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_assign_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_ASSIGN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.assign_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the loop head assigns to existing targets rather than declaring new variables"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_FOR_IN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_for_in_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_FOR_IN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.for_in_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a for-in loop: its array pattern splits each key string".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_AWAIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_await_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_AWAIT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.await_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of for await when in an async function".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_max_elements() {
    Tunable::construct(
        FOR_OF_PATTERN_MAX_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.max_elements".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements and holes of an array pattern".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_element_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_ELEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.element_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an element of an array pattern has a target rather than a hole".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_max_properties() {
    Tunable::construct(
        FOR_OF_PATTERN_MAX_PROPERTIES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.max_properties".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most properties of an object pattern".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_rest_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_REST_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.rest_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the pattern ends with a ...rest target".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_PATTERN_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_default_chance() {
    Tunable::construct(
        FOR_OF_PATTERN_DEFAULT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfPattern.default_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a target gets a default value".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

/// A source whose elements an array pattern can destructure. Its elements
/// are iterable themselves: pairs of a Map or of entries(), arrays, or the
/// characters of a string.
pub unsafe fn pairs_source(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    match Random::index(r, 5) {
        0 => {
            let v = CodeGen::variable(cg, JsType::Map);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        1 => {
            let v = CodeGen::variable(cg, JsType::String);
            if !v.is_null() {
                return v as *mut Expression;
            }
        }
        2 => {
            let mut holder = CodeGen::variable(cg, JsType::Array) as *mut Expression;
            if holder.is_null() {
                holder = CodeGen::variable(cg, JsType::Set) as *mut Expression;
            }
            if !holder.is_null() {
                return call_method(
                    t,
                    holder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"entries".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression;
            }
        }
        3 => {
            return {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Object".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"entries".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [CodeGen::object_like(cg)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            };
        }
        _ => {}
    }
    // [[v, v], [v], ...]
    rt::scoped!(VectorExpressionPtrAllocator, rows = VectorExpressionPtrAllocator::new());
    let length: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(ITERABLE_MAX_LENGTH.p()).wrapping_sub(1), 0.5));
    for _ in 0..length {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut rows, CodeGen::array_literal(cg, 1));
    }
    array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut rows)).0) as *mut Expression
}

/// A source whose elements an object pattern can destructure: elements that
/// are not null or undefined.
pub unsafe fn objects_source(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::coin(r) {
        let v = CodeGen::variable(cg, JsType::String);
        if !v.is_null() {
            return v as *mut Expression;
        }
    }
    if Random::coin(r) {
        return pairs_source(ctx, cg);
    }
    rt::scoped!(VectorExpressionPtrAllocator, objects = VectorExpressionPtrAllocator::new());
    let length: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(ITERABLE_MAX_LENGTH.p()).wrapping_sub(1), 0.5));
    for _ in 0..length {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut objects, CodeGen::object_literal(cg, 1));
    }
    array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut objects)).0) as *mut Expression
}

/// Fuzzilli's ForOfWithArrayDestructLoop and ForOfWithObjectDestructLoop
/// generators and their for-await versions (CodeGenerators.swift:2956-2974,
/// :194-254). The head of a for-of (sometimes for-in) loop is a pattern: it
/// declares new variables, or it assigns to existing variables and members.
pub unsafe fn gen_for_of_pattern(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let for_in = Random::chance(r, Tunable::call(FOR_OF_PATTERN_FOR_IN_CHANCE.p()));
    let object = !for_in && Random::chance(r, Tunable::call(FOR_OF_PATTERN_OBJECT_CHANCE.p()));
    let assign = has_mutable_variable(ctx) && Random::chance(r, Tunable::call(FOR_OF_PATTERN_ASSIGN_CHANCE.p()));
    let is_const = Random::coin(r);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    // A target of the pattern: a new name for a declaration, or an existing
    // target for an assignment.
    let target = GenForOfPatternClosure {
        assign: &raw const assign,
        cg,
        ctx,
        inner,
        is_const: &raw const is_const,
        t: &raw mut t,
        r,
    };
    let rest = GenForOfPatternClosure_2 {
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
        let p = Tree::make_2::<ObjectPattern>(t, -1, -1);
        source = objects_source(ctx, cg);
        let count: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(FOR_OF_PATTERN_MAX_PROPERTIES.p()).wrapping_sub(1),
            0.5,
        ));
        {
            rt::object!(VectorStringViewAllocator, range = pattern_keys(ctx, cg, source, count));
            for key in
                rt::values(VectorStringViewAllocator::begin(range).__i, VectorStringViewAllocator::end(range).__i)
            {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut (*p).properties,
                    pattern_property(ctx, key, GenForOfPatternClosure::call(&raw const target, JsType::Unknown))
                        as *mut Node,
                );
            }
        }
        if Random::chance(r, Tunable::call(FOR_OF_PATTERN_REST_CHANCE.p())) {
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut (*p).properties,
                GenForOfPatternClosure_2::call(&raw const rest, JsType::Object) as *mut Node,
            );
        }
        pattern = p as *mut Expression;
    } else {
        let p = Tree::make_2::<ArrayPattern>(t, -1, -1);
        source = if for_in { CodeGen::object_like(cg) } else { pairs_source(ctx, cg) };
        let count: i32 =
            1i32.wrapping_add(Random::index(r, Tunable::as_int(FOR_OF_PATTERN_MAX_ELEMENTS.p()) as usize) as i32);
        let mut has_target = false;
        for i in 0..count {
            if Random::chance(r, Tunable::call(FOR_OF_PATTERN_ELEMENT_CHANCE.p())) || i == count - 1 {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*p).elements,
                    GenForOfPatternClosure::call(
                        &raw const target,
                        if for_in { JsType::String } else { JsType::Unknown },
                    ),
                );
                has_target = true;
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*p).elements,
                    std::ptr::null_mut::<Expression>(),
                );
            }
        }
        if has_target && Random::chance(r, Tunable::call(FOR_OF_PATTERN_REST_CHANCE.p())) {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut (*p).elements,
                GenForOfPatternClosure_2::call(&raw const rest, JsType::Array),
            );
        }
        pattern = p as *mut Expression;
    }
    let mut icg = CodeGen::new(inner);
    let body: *mut Statement = {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        block(t, {
            CodeGen::body(
                t_2.p(),
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(FOR_OF_PATTERN_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            t_2.live()
        }) as *mut Statement
    };
    let mut left = pattern as *mut Node;
    if !assign {
        let decl = declare(
            t,
            if is_const { VariableKind::Const } else { VariableKind::Let },
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<Expression>(),
        );
        (**VectorVariableDeclarator::index(&raw mut (*decl).declarations, 0)).target = pattern;
        left = &raw mut (*decl).base.base;
    }
    if for_in {
        let loop_ = Tree::make::<ForInStatement>(t, -1, -1);
        (*loop_).left = left;
        (*loop_).right = source;
        (*loop_).body = body;
        VectorStatementPtrAllocator::push_back_move_move(out, loop_ as *mut Statement);
        return true;
    }
    let loop_ = Tree::make::<ForOfStatement>(t, -1, -1);
    (*loop_).left = left;
    (*loop_).right = source;
    (*loop_).body = body;
    (*loop_).is_await = (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::chance(r, Tunable::call(FOR_OF_PATTERN_AWAIT_CHANCE.p()));
    VectorStatementPtrAllocator::push_back_move_move(out, loop_ as *mut Statement);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenForOfPatternClosure {
    pub assign: *const bool,
    pub cg: *mut CodeGen,
    pub ctx: *mut GenContext,
    pub inner: *mut GenContext,
    pub is_const: *const bool,
    pub t: *mut *mut Tree,
    pub r: *mut Random,
}

impl GenForOfPatternClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: JsType) -> *mut Expression {
        let mut e: *mut Expression = if *(*this).assign {
            CodeGen::target((*this).cg)
        } else {
            let name = Builder::fresh_name(
                (*(*this).ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            GenContext::declare((*this).inner, name, type_, *(*this).is_const);
            id(*(*this).t, name) as *mut Expression
        };
        if Random::chance((*this).r, Tunable::call(FOR_OF_PATTERN_DEFAULT_CHANCE.p())) {
            e = with_default(*(*this).t, e, CodeGen::value((*this).cg, JsType::Unknown, 1)) as *mut Expression;
        }
        e
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenForOfPatternClosure_2 {
    pub assign: *const bool,
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub ctx: *mut GenContext,
    pub inner: *mut GenContext,
    pub is_const: *const bool,
}

impl GenForOfPatternClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: JsType) -> *mut Expression {
        if *(*this).assign {
            return rest(*(*this).t, CodeGen::target((*this).cg)) as *mut Expression;
        }
        let name = Builder::fresh_name(
            (*(*this).ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rest".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        GenContext::declare((*this).inner, name, type_, *(*this).is_const);
        rest(*(*this).t, id(*(*this).t, name) as *mut Expression) as *mut Expression
    }
}

// --- scopes
// ----------------------------------------------------------------------

/// Fuzzilli's NamedVariableGenerator (CodeGenerators.swift:1650): let and
/// const declarations over a small shared pool of names. At depth 0, there
/// are also var declarations and implicit globals, and a declaration can
/// shadow or redeclare a variable of the tree. Nested blocks do not shadow
/// visible variables.
pub unsafe fn gen_shared_name_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let init = CodeGen::value(cg, JsType::Unknown, 1);
    let s = CodeGen::shared_name_statement(cg, init, argument_type(ctx, init));
    if s.is_null() {
        return false;
    }
    VectorStatementPtrAllocator::push_back(out, s);
    true
}

pub static EVAL_CODE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_code_max_statements() {
    Tunable::construct(
        EVAL_CODE_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.EvalCode.max_statements".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the evaluated code".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EVAL_CODE_INDIRECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_code_indirect_chance() {
    Tunable::construct(
        EVAL_CODE_INDIRECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.EvalCode.indirect_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of an indirect eval: the code runs in the global scope and sees no local variable"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EVAL_CODE_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_code_guard_chance() {
    Tunable::construct(
        EVAL_CODE_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.EvalCode.guard_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the eval call is in a try block, so that an exception does not end the program"
                .as_ptr(),
            __size: 95,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's EvalGenerator (CodeGenerators.swift:3318): eval of generated
/// code. The generated statements are printed to a string. A direct eval
/// sees the variables of its position. An indirect eval, `(0, eval)(s)`,
/// runs the code in the global scope.
pub unsafe fn gen_eval_code(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let indirect = Random::chance(r, Tunable::call(EVAL_CODE_INDIRECT_CHANCE.p()));
    rt::object!(code = GenContext::inner(ctx, false, false));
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
    VectorStringViewAllocator::clear(&raw mut (*s).labels);
    if indirect {
        (*s).strict = false;
        (*s).has_arguments = false;
        VectorVariableAllocator::clear(&raw mut (*code).visible);
    }
    let mut ccg = CodeGen::new(code);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut ccg,
            code,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(EVAL_CODE_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    if VectorStatementPtrAllocator::empty(body) {
        return false;
    }
    let mut options = PrintOptions::new();
    options.pretty = false;
    rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
    let mut begin = VectorStatementPtrAllocator::begin(body);
    let end = VectorStatementPtrAllocator::end(body);
    while !eq_wrap_iter::<*mut Statement>(begin, end) {
        let statement = *begin.deref() as *const Statement;
        if !<basic_string<i8>>::empty(source) {
            <basic_string<i8>>::add_assign_i8(source, b' ' as i8);
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            print(t_2.p(), statement as *const Node, &raw const options);
            <basic_string<i8>>::add_assign(source, t_2.live());
        }
        __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
    }
    let mut callee = id(
        t,
        basic_string_view::<i8, CharTraitsI8> { __data: c"eval".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) as *mut Expression;
    if indirect {
        {
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_3 = [num(t, 0.0) as *mut Expression, callee];
                        &raw const t_3
                    } as *const *mut Expression,
                    __size: 2,
                },
            );
            callee = seq(t, t_2.live()) as *mut Expression;
        }
    }
    let mut call: *mut Statement = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        CodeGen::stmt(
            cg,
            ast_builder::call(t, callee, {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [str_(t, <basic_string<i8>>::to_string_view(source)) as *mut Expression];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            }) as *mut Expression,
        )
    };
    if Random::chance(r, Tunable::call(EVAL_CODE_GUARD_CHANCE.p())) {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [call];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            call = try_(
                t,
                t_3.live(),
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"e".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                {
                    *t_4.p() = VectorStatementPtrAllocator::new();
                    t_4.live()
                },
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement;
        }
    }
    VectorStatementPtrAllocator::push_back(out, call);
    true
}

pub static BUILTIN_REASSIGN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_reassign_max_statements() {
    Tunable::construct(
        BUILTIN_REASSIGN_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinReassign.max_statements".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements that run while the global has its new value".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BUILTIN_REASSIGN_CALLABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_reassign_callable_chance() {
    Tunable::construct(
        BUILTIN_REASSIGN_CALLABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinReassign.callable_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the new value of the global is callable".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

/// True if `name` refers to the global object at this position. Then no
/// variable and no binding of the tree has this name, and no scope is
/// dynamic.
pub unsafe fn is_global_here(ctx: *mut GenContext, name: basic_string_view<i8, CharTraitsI8>) -> bool {
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if eq((*v).name, name) {
            return false;
        }
    }
    if !BuilderSlot::valid(&raw const (*ctx).slot) {
        return true;
    }
    let analysis = Builder::scopes((*ctx).builder);
    let mut scope = ScopeAnalysis::scope_of(analysis, (*ctx).slot.owner) as *const Scope;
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

/// Fuzzilli's BuiltinOverwriteGenerator (CodeGenerators.swift:1667): a
/// global builtin binding gets a new value (`Intl = v`), and generated code
/// runs with it. A try/finally block gives the global its old value back,
/// so that the rest of the program still finds the builtin. The catch
/// clause keeps an exception of the generated code inside the block.
pub unsafe fn gen_builtin_reassign(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    let range = Environment::globals((*ctx).env);
    for g in rt::each(
        VectorBuiltinGlobalAllocator::begin_const(range).__i,
        VectorBuiltinGlobalAllocator::end_const(range).__i,
    ) {
        if !eq(
            (*g).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"undefined".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) && !eq(
            (*g).name,
            basic_string_view::<i8, CharTraitsI8> { __data: c"NaN".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) && !eq(
            (*g).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Infinity".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) && is_identifier_name((*g).name)
            && is_global_here(ctx, (*g).name)
        {
            VectorStringViewAllocator::push_back(&raw mut names, (*g).name);
        }
    }
    if VectorStringViewAllocator::empty(&raw const names) {
        return false;
    }
    let global = *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut names);
    let saved = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"saved".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    rt::object!(inner = GenContext::inner(ctx, false, false));
    let mut icg = CodeGen::new(inner);
    let value: *mut Expression = if Random::chance(r, Tunable::call(BUILTIN_REASSIGN_CALLABLE_CHANCE.p())) {
        CodeGen::callable(&raw mut icg)
    } else {
        CodeGen::value(&raw mut icg, JsType::Unknown, 1)
    };
    rt::object!(
        body = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[CodeGen::stmt(
                &raw mut icg,
                assign(t, id(t, global) as *mut Expression, value, AssignOp::Assign) as *mut Expression
            )] as *const [*mut Statement; 1] as *const *mut Statement,
            __size: 1
        })
    );
    rt::object!(
        VectorStatementPtrAllocator,
        more = CodeGen::body(
            &raw mut icg,
            inner,
            Random::small_count(r, Tunable::as_int(BUILTIN_REASSIGN_MAX_STATEMENTS.p()), 0.5)
        )
    );
    VectorStatementPtrAllocator::insert_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(body)),
        VectorStatementPtrAllocator::begin(more),
        VectorStatementPtrAllocator::end(more),
    );
    rt::object!(
        restore = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[CodeGen::stmt(
                &raw mut icg,
                assign(t, id(t, global) as *mut Expression, id(t, saved) as *mut Expression, AssignOp::Assign)
                    as *mut Expression
            )] as *const [*mut Statement; 1] as *const *mut Statement,
            __size: 1
        })
    );
    {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        let mut t_4 = rt::room!([*mut Statement; 2]);
        rt::temp!(t_5, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_5.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_4 = [
                        const_(t, saved, id(t, global) as *mut Expression) as *mut Statement,
                        try_(
                            t,
                            {
                                *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                                t_2.live()
                            },
                            Builder::fresh_name(
                                (*ctx).builder,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"e".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ),
                            {
                                *t_3.p() = VectorStatementPtrAllocator::new();
                                t_3.live()
                            },
                            restore,
                        ) as *mut Statement,
                    ];
                    &raw const t_4
                } as *const *mut Statement,
                __size: 2,
            },
        );
        VectorStatementPtrAllocator::push_back_move_move(out, block(t, t_5.live()) as *mut Statement);
    }
    true
}

/// Adds the generators of typing_generators.cc with `add` (name,
/// description, weight, requirements, function).
pub unsafe fn register_typing_generators(add: *const functional::function) {
    functional::function::call(
        add,
        c"HotLoop".as_ptr(),
        c"for (let i = 0; i < 100; i++) f(args); with the same args".as_ptr(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_hot_loop),
    );
    functional::function::call(
        add,
        c"DestructuringAssign".as_ptr(),
        c"[a, o.p, ...r] = iterable / ({x: a, ...r} = o)".as_ptr(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_destructuring_assign),
    );
    functional::function::call(
        add,
        c"ForOfPattern".as_ptr(),
        c"for (const [a, , b] of pairs) / for ({x: o.p} of objs)".as_ptr(),
        0.8,
        GenRequirement::Recursive as u32,
        Some(gen_for_of_pattern),
    );
    functional::function::call(
        add,
        c"EvalCode".as_ptr(),
        c"eval(\"<generated code>\") / (0, eval)(\"...\")".as_ptr(),
        0.4,
        GenRequirement::Recursive as u32,
        Some(gen_eval_code),
    );
    functional::function::call(
        add,
        c"SharedNameDecl".as_ptr(),
        c"var a = v / let b = v / c = v over a shared name pool".as_ptr(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_shared_name_decl),
    );
    functional::function::call(
        add,
        c"BuiltinReassign".as_ptr(),
        c"{ const s = Intl; try { Intl = v; ... } catch {} finally { Intl = s; } }".as_ptr(),
        0.4,
        GenRequirement::Recursive as u32,
        Some(gen_builtin_reassign),
    );
}
