// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/template_generators.cc

use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, binary, block, bool_, call, call_method, class_decl, class_field, class_method,
    const_, counted_loop, for_of, function, function_decl, id, index, let_, make, member, native, null, num, object,
    prop, return_, spread, str_, this_, try_, undefined,
};
use crate::experimental::redline::core_::builder::{Builder, JsType};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, Expression, FunctionDeclaration, Identifier, MemberExpression, MethodKind, Node,
    ObjectExpression, Statement, VariableKind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::lib::algorithm::find_ptr___wrap_iter;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, begin_const, end_const, eq_wrap_iter};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorF64Allocator, VectorJsType, VectorNodePtrAllocator, VectorShapesGenerator,
    VectorStatementPtrAllocator, VectorStringViewAllocator, VectorVariableAllocator,
};

pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn push(out: *mut VectorStatementPtrAllocator, s: *mut Statement) {
    VectorStatementPtrAllocator::push_back(out, s);
}

pub unsafe fn push_all(out: *mut VectorStatementPtrAllocator, statements: *const VectorStatementPtrAllocator) {
    VectorStatementPtrAllocator::insert_with_last_ptr___wrap_iter_ptr___wrap_iter(
        out,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(out)),
        VectorStatementPtrAllocator::begin_const(statements),
        VectorStatementPtrAllocator::end_const(statements),
    );
}

/// The name that the last cg.Declare() or cg.declare_guarded() registered.
pub unsafe fn last_declared(ctx: *const GenContext) -> basic_string_view<i8, CharTraitsI8> {
    (*VectorVariableAllocator::front_const(&raw const (*ctx).visible)).name
}

/// `try { body } catch (e) {}` with a fresh name for the exception.
pub unsafe fn guarded(ctx: *mut GenContext, body: *mut VectorStatementPtrAllocator) -> *mut Statement {
    try_(
        t(ctx),
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
        &mut rt::scoped(VectorStatementPtrAllocator::new()).0,
        std::ptr::null_mut::<VectorStatementPtrAllocator>(),
    ) as *mut Statement
}

/// At least one statement, and at most `max` statements.
pub unsafe fn body_size(r: *mut Random, max: i32) -> i32 {
    1i32.wrapping_add(Random::small_count(r, max.wrapping_sub(1).max(0), 0.5))
}

/// `Symbol.<name>`.
pub unsafe fn well_known_symbol(t: *mut Tree, name: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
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
        name,
    ) as *mut Expression
}

/// A name from the first `size` names of a small shared pool, like Fuzzilli's
/// custom property names (JavaScriptEnvironment.swift:307). Objects that use
/// names of one small pool often share maps and transitions.
pub unsafe fn pool_name(r: *mut Random, size: i32) -> basic_string_view<i8, CharTraitsI8> {
    let pool_size = (size_of::<[basic_string_view<i8, CharTraitsI8>; 8]>()
        / size_of::<basic_string_view<i8, CharTraitsI8>>()) as i32;
    *(POOL_NAME_POOL.p() as *const basic_string_view<i8, CharTraitsI8>)
        .add(Random::index(r, rt::clamp(size, 1i32, pool_size) as usize))
}

pub static POOL_NAME_POOL: rt::Const<[basic_string_view<i8, CharTraitsI8>; 8]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"c".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"d".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"h".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

// --- RegExpPaths ------------------------------------------------------------

pub static REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_edge_last_index_chance() {
    Tunable::construct(REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.RegExpPaths.edge_last_index_chance".as_ptr(), __size: 45, _of: std::marker::PhantomData }, 0.9, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that lastIndex is an integer from the edge-case list rather than undefined, NaN or a string".as_ptr(), __size: 103, _of: std::marker::PhantomData });
}

pub static REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_two_byte_subject_chance() {
    Tunable::construct(
        REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.RegExpPaths.two_byte_subject_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the subject is the fixed two-byte string".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_spread_match_all_chance() {
    Tunable::construct(
        REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.RegExpPaths.spread_match_all_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the iterator of Symbol.matchAll is spread into an array".as_ptr(),
            __size: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_split_numeric_limit_chance() {
    Tunable::construct(
        REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.RegExpPaths.split_numeric_limit_chance".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the limit of Symbol.split is undefined or an integer rather than a string"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static REGEXP_PATHS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_max_statements() {
    Tunable::construct(
        REGEXP_PATHS_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.RegExpPaths.max_statements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements after the regexp call, and in a replacer function".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

/// The replacement argument of Symbol.replace (V8CommonProfile.swift:713-738):
/// a string, a pattern with `$` substitutions or a function.
pub unsafe fn regexp_replacement(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 3) {
        0 => return CodeGen::string(cg),
        1 => {
            return str_(
                t,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[c"X".as_ptr(), c"$1$2$3".as_ptr(), c"$$$&$`$' $1".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                )),
            ) as *mut Expression;
        }
        _ => {}
    }
    match Random::index(r, 3) {
        0 => {
            return arrow_expr(
                t,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                str_(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"X".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                false,
            ) as *mut Expression;
        }
        1 => {
            return arrow_expr(
                t,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                num(t, 42.0) as *mut Expression,
                false,
            ) as *mut Expression;
        }
        _ => {}
    }
    // A replacer with five parameters and a generated body.
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    for _ in 0..5i32 {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut params,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::declare(nested, *VectorStringViewAllocator::back(&raw mut params), JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(&raw mut inner, nested, body_size(r, Tunable::as_int(REGEXP_PATHS_MAX_STATEMENTS.p())))
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
    );
    arrow(
        t,
        &mut rt::scoped(VectorStringViewAllocator::new_move(&raw mut params)).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        false,
    ) as *mut Expression
}

/// One call of a regexp method on `re` (V8CommonProfile.swift:687-773).
pub unsafe fn regexp_method_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut re: basic_string_view<i8, CharTraitsI8>,
    mut subject: basic_string_view<i8, CharTraitsI8>,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let symbol_call = RegExpMethodCallClosure { t: &raw mut t, subject: &raw mut subject, re: &raw mut re };
    match Random::index(r, 7) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(t, re) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"exec".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [id(t, subject) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        1 => RegExpMethodCallClosure::call(
            &raw const symbol_call,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"match".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ),
        2 => {
            let it = RegExpMethodCallClosure::call(
                &raw const symbol_call,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"matchAll".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            );
            if Random::chance(r, Tunable::call(REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE.p())) {
                return {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    array(t, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [spread(t, it) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Expression
                };
            }
            it
        }
        3 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            RegExpMethodCallClosure::call(
                &raw const symbol_call,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"replace".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [regexp_replacement(ctx, cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            )
        }
        4 => RegExpMethodCallClosure::call(
            &raw const symbol_call,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"search".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ),
        5 => {
            let limit: *mut Expression =
                if !Random::chance(r, Tunable::call(REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE.p())) {
                    str_(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"not a number".as_ptr(),
                            __size: 12,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression
                } else if Random::coin(r) {
                    undefined(t) as *mut Expression
                } else {
                    CodeGen::integer(cg)
                };
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                RegExpMethodCallClosure::call(
                    &raw const symbol_call,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"split".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [limit];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                )
            }
        }
        _ => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(t, re) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"test".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [id(t, subject) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMethodCallClosure {
    pub t: *mut *mut Tree,
    pub subject: *mut basic_string_view<i8, CharTraitsI8>,
    pub re: *mut basic_string_view<i8, CharTraitsI8>,
}

impl RegExpMethodCallClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        symbol: basic_string_view<i8, CharTraitsI8>,
        args: *mut VectorExpressionPtrAllocator,
    ) -> *mut Expression {
        VectorExpressionPtrAllocator::insert_move(
            args,
            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(args)),
            &mut (id(*(*this).t, *(*this).subject) as *mut Expression),
        );
        call(
            *(*this).t,
            index(*(*this).t, id(*(*this).t, *(*this).re) as *mut Expression, well_known_symbol(*(*this).t, symbol))
                as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
        ) as *mut Expression
    }
}

/// Fuzzilli's V8RegExpFuzzer (V8CommonProfile.swift:644-792). A function makes
/// a regexp, sets an edge-case lastIndex and calls one regexp method in a try
/// block. The program calls the function twice on the fast path. Then it calls
/// the function once more under %SetForceSlowPath(true).
pub unsafe fn gen_regexp_paths(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let fn_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    let re = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"re".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    );
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        const_(t, re, CodeGen::regexp(&raw mut f_cg)) as *mut Statement,
    );
    GenContext::declare(f_ctx, re, JsType::RegExp, true);
    // V8CommonProfile.swift:654-675.
    let last_index: *mut Expression = if Random::chance(r, Tunable::call(REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE.p())) {
        num(t, *(LAST_INDEX.p() as *const f64).add(Random::index(r, size_of::<[f64; 15]>() / size_of::<f64>())))
            as *mut Expression
    } else {
        match Random::index(r, 3) {
            0 => undefined(t) as *mut Expression,
            1 => id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"NaN".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            _ => str_(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Not a Number".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
        }
    };
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        CodeGen::stmt(
            &raw mut f_cg,
            assign(
                t,
                member(
                    t,
                    id(t, re) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"lastIndex".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                last_index,
                AssignOp::Assign,
            ) as *mut Expression,
        ),
    );
    // V8CommonProfile.swift:646 and :677-683.
    let subject = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"s".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let subject_value: *mut Expression = if Random::chance(r, Tunable::call(REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE.p())) {
        str_(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"f💩ba☃".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression
    } else {
        CodeGen::value(&raw mut f_cg, JsType::String, 1)
    };
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        const_(t, subject, subject_value) as *mut Statement,
    );
    GenContext::declare(f_ctx, subject, JsType::String, true);
    let result = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        let_(t, result, null(t) as *mut Expression) as *mut Statement,
    );
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [CodeGen::stmt(
                        &raw mut f_cg,
                        assign(
                            t,
                            id(t, result) as *mut Expression,
                            regexp_method_call(f_ctx, &raw mut f_cg, re, subject),
                            AssignOp::Assign,
                        ) as *mut Expression,
                    )];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        VectorStatementPtrAllocator::push_back_move_move(&raw mut body, guarded(ctx, t_3.live()));
    }
    GenContext::declare(f_ctx, result, JsType::Unknown, false);
    // V8CommonProfile.swift:778-780.
    {
        rt::temp!(t_3, VectorStatementPtrAllocator);
        CodeGen::body(t_3.p(), &raw mut f_cg, f_ctx, body_size(r, Tunable::as_int(REGEXP_PATHS_MAX_STATEMENTS.p())));
        push_all(&raw mut body, t_3.live());
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        return_(t, id(t, result) as *mut Expression) as *mut Statement,
    );
    push(
        out,
        function_decl(
            t,
            fn_name,
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // V8CommonProfile.swift:783-789. The calls are guarded, so that the slow
    // path is always switched off again.
    for _ in 0..2i32 {
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            CodeGen::declare_guarded(
                t_3.p(),
                cg,
                call(t, id(t, fn_name) as *mut Expression, {
                    *t_2.p() = VectorExpressionPtrAllocator::new();
                    t_2.live()
                }) as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            push_all(out, t_3.live());
        }
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"SetForceSlowPath".as_ptr(),
                        __size: 16,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [bool_(t, true) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    {
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        CodeGen::declare_guarded(
            t_3.p(),
            cg,
            call(t, id(t, fn_name) as *mut Expression, {
                *t_2.p() = VectorExpressionPtrAllocator::new();
                t_2.live()
            }) as *mut Expression,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push_all(out, t_3.live());
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"SetForceSlowPath".as_ptr(),
                        __size: 16,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [bool_(t, false) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static LAST_INDEX: rt::Const<[f64; 15]> = rt::Const::new([
    -1.0,
    0.0,
    1.0,
    2.0,
    3.0,
    4.0,
    5.0,
    6.0,
    7.0,
    8.0,
    9.0,
    5e01,
    2147483647.0,
    2147483648.0,
    4294967296.0,
]);

// --- SerializerRoundTrip ----------------------------------------------------

pub static SERIALIZER_ROUND_TRIP_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_variable_chance() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SerializerRoundTrip.variable_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability to serialize a visible variable rather than a new value".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SERIALIZER_ROUND_TRIP_FLIP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_flip_chance() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_FLIP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SerializerRoundTrip.flip_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a change flips one bit rather than replaces the byte".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SERIALIZER_ROUND_TRIP_MAX_INDEX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_max_index() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_MAX_INDEX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SerializerRoundTrip.max_index".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        99.0,
        0.0,
        4095.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest index of a changed byte".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_small_index_chance() {
    Tunable::construct(SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.SerializerRoundTrip.small_index_chance".as_ptr(), __size: 49, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the index of a changed byte is at most small_index_max, because small values have short encodings".as_ptr(), __size: 114, _of: std::marker::PhantomData });
}

pub static SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_small_index_max() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SerializerRoundTrip.small_index_max".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        15.0,
        0.0,
        4095.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest small index of a changed byte".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_max_extra_changes() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SerializerRoundTrip.max_extra_changes".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"changes of the buffer after the first one (geometric)".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

/// A new value for the serializer: a literal, or an object of a builtin type
/// that the serializer knows.
pub unsafe fn serializable_value(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    match Random::index(r, 4) {
        0 => CodeGen::object_literal(cg, 1),
        1 => CodeGen::array_literal(cg, 1),
        2 => {
            let type_ = Random::pick_initializer_list::<JsType>(
                r,
                initializer_list::<JsType> {
                    __begin: &[
                        JsType::Map,
                        JsType::Set,
                        JsType::TypedArray,
                        JsType::ArrayBuffer,
                        JsType::Date,
                        JsType::RegExp,
                        JsType::Error,
                    ] as *const [JsType; 7] as *const JsType,
                    __size: 7,
                },
            );
            let e = CodeGen::construct(cg, type_);
            if !e.is_null() {
                return e;
            }
            CodeGen::literal(cg, type_)
        }
        _ => CodeGen::value(cg, JsType::Unknown, 1),
    }
}

/// Fuzzilli's ValueSerializerFuzzer (V8CommonProfile.swift:606-640).
/// d8.serializer.serialize() writes a value to an ArrayBuffer. The program
/// flips a bit or replaces a byte through a Uint8Array view, and then
/// deserializes the buffer. Both calls can throw, so they are guarded.
pub unsafe fn gen_serializer_round_trip(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let serializer = GenSerializerRoundTripClosure { t: &raw mut t };
    let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(SERIALIZER_ROUND_TRIP_VARIABLE_CHANCE.p())) {
        value = CodeGen::variable(cg, JsType::Unknown) as *mut Expression;
    }
    if value.is_null() {
        value = serializable_value(ctx, cg);
    }
    {
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        CodeGen::declare_guarded(
            t_4.p(),
            cg,
            call_method(
                t,
                GenSerializerRoundTripClosure::call(&raw const serializer) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"serialize".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_3 = [value];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            ) as *mut Expression,
            JsType::ArrayBuffer,
            basic_string_view::<i8, CharTraitsI8> { __data: c"buf".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        push_all(out, t_4.live());
    }
    let buffer = last_declared(ctx);
    // A missing buffer (serialize threw) gives an empty view.
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::declare(
                cg,
                make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Uint8Array".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, buffer) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
                JsType::TypedArray,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"u8".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    let view = last_declared(ctx);
    // V8CommonProfile.swift:621-633.
    let changes: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES.p()), 0.5));
    for _ in 0..changes {
        let max_index: i32 = if Random::chance(r, Tunable::call(SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE.p())) {
            Tunable::as_int(SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX.p())
        } else {
            Tunable::as_int(SERIALIZER_ROUND_TRIP_MAX_INDEX.p())
        };
        let element = index(
            t,
            id(t, view) as *mut Expression,
            num(t, Random::range(r, 0, max_index as isize) as f64) as *mut Expression,
        ) as *mut Expression;
        if Random::chance(r, Tunable::call(SERIALIZER_ROUND_TRIP_FLIP_CHANCE.p())) {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        element,
                        num(t, 1i32.wrapping_shl(Random::index(r, 8) as u32) as f64) as *mut Expression,
                        AssignOp::BitXorAssign,
                    ) as *mut Expression,
                ),
            );
        } else {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(t, element, num(t, Random::index(r, 256) as f64) as *mut Expression, AssignOp::Assign)
                        as *mut Expression,
                ),
            );
        }
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        CodeGen::declare_guarded(
            t_4.p(),
            cg,
            call_method(
                t,
                GenSerializerRoundTripClosure::call(&raw const serializer) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"deserialize".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [id(t, buffer) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push_all(out, t_4.live());
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenSerializerRoundTripClosure {
    pub t: *mut *mut Tree,
}

impl GenSerializerRoundTripClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut MemberExpression {
        member(
            *(*this).t,
            id(
                *(*this).t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"serializer".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        )
    }
}

// --- fast_api_call ------------------------------------------------------------

pub static FAST_API_CALL_NO_PARAMS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_no_params_chance() {
    Tunable::construct(
        FAST_API_CALL_NO_PARAMS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.no_params_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the calling function has no parameters".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FAST_API_CALL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_max_params() {
    Tunable::construct(
        FAST_API_CALL_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.max_params".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the calling function".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FAST_API_CALL_PARAM_ARGUMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_param_argument_chance() {
    Tunable::construct(
        FAST_API_CALL_PARAM_ARGUMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.param_argument_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an argument of the API call is a parameter of the calling function".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FAST_API_CALL_EDGE_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_edge_value_chance() {
    Tunable::construct(
        FAST_API_CALL_EDGE_VALUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.edge_value_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a numeric argument is an edge value of the C integer and float types".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FAST_API_CALL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_max_statements() {
    Tunable::construct(
        FAST_API_CALL_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.max_statements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the calling function before the API call".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FAST_API_CALL_GUARD_CALLS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_guard_calls_chance() {
    Tunable::construct(
        FAST_API_CALL_GUARD_CALLS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.guard_calls_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the calls of the calling function are guarded".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FAST_API_CALL_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_turbofan_chance() {
    Tunable::construct(
        FAST_API_CALL_TURBOFAN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FastApiCall.turbofan_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

/// A method of d8.test.FastCAPI (src/d8/d8-test.cc) and the kinds of its
/// arguments. Letters i, u, l, w, f, d, b, n and s name scalar types. Letters
/// U, A, T (`typed_array`), p and x name arrays, pointers or any value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiMethod {
    pub name: *const i8,
    pub args: *const i8,
    pub typed_array: *const i8,
}

pub static FAST_API_METHODS: rt::Const<[FastApiMethod; 42]> = rt::Const::new([
    FastApiMethod { name: c"add_32bit_int".as_ptr(), args: c"iu".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"add_all".as_ptr(), args: c"iulwfd".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod {
        name: c"add_all_no_options".as_ptr(),
        args: c"iulwfd".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"add_all_annotate_enforce_range".as_ptr(),
        args: c"iulw".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"add_all_5args_enforce_range".as_ptr(),
        args: c"iiiii".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"overloaded_add_all_32bit_int".as_ptr(),
        args: c"iiiii".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"overloaded_add_all_32bit_int".as_ptr(),
        args: c"iiiiii".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"overloaded_add_all_8args".as_ptr(),
        args: c"iiiiiiii".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"overloaded_add_all_32bit_int_no_sig".as_ptr(),
        args: c"iiiiii".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod { name: c"add_all_sequence".as_ptr(), args: c"A".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"add_all_overload".as_ptr(), args: c"A".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"add_all_overload".as_ptr(), args: c"T".as_ptr(), typed_array: c"Int32Array".as_ptr() },
    FastApiMethod { name: c"add_all_overload".as_ptr(), args: c"T".as_ptr(), typed_array: c"Float64Array".as_ptr() },
    FastApiMethod {
        name: c"add_all_uint8_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"Uint8Array".as_ptr(),
    },
    FastApiMethod {
        name: c"add_all_int32_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"Int32Array".as_ptr(),
    },
    FastApiMethod {
        name: c"add_all_int64_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"BigInt64Array".as_ptr(),
    },
    FastApiMethod {
        name: c"add_all_uint64_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"BigUint64Array".as_ptr(),
    },
    FastApiMethod {
        name: c"add_all_uint32_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"Uint32Array".as_ptr(),
    },
    FastApiMethod {
        name: c"add_all_float32_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"Float32Array".as_ptr(),
    },
    FastApiMethod {
        name: c"add_all_float64_typed_array".as_ptr(),
        args: c"T".as_ptr(),
        typed_array: c"Float64Array".as_ptr(),
    },
    FastApiMethod {
        name: c"enforce_range_compare_i32".as_ptr(),
        args: c"bdd".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"enforce_range_compare_u32".as_ptr(),
        args: c"bdd".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"enforce_range_compare_i64".as_ptr(),
        args: c"bdd".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"enforce_range_compare_u64".as_ptr(),
        args: c"bdd".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod { name: c"clamp_compare_i32".as_ptr(), args: c"bdd".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"clamp_compare_u32".as_ptr(), args: c"bdd".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"clamp_compare_i64".as_ptr(), args: c"bdd".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"clamp_compare_u64".as_ptr(), args: c"bdd".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod {
        name: c"check_restricted_float32".as_ptr(),
        args: c"f".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod {
        name: c"check_restricted_float64".as_ptr(),
        args: c"d".as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
    FastApiMethod { name: c"is_fast_c_api_object".as_ptr(), args: c"x".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"call_to_number".as_ptr(), args: c"x".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"sum_int64_as_number".as_ptr(), args: c"ll".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"sum_uint64_as_number".as_ptr(), args: c"ww".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"sum_int64_as_bigint".as_ptr(), args: c"nn".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"sum_uint64_as_bigint".as_ptr(), args: c"nn".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"copy_string".as_ptr(), args: c"sU".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"get_pointer".as_ptr(), args: rt::EMPTY.as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"get_null_pointer".as_ptr(), args: rt::EMPTY.as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"pass_pointer".as_ptr(), args: c"p".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod { name: c"compare_pointers".as_ptr(), args: c"pp".as_ptr(), typed_array: std::ptr::null::<i8>() },
    FastApiMethod {
        name: c"throw_no_fallback".as_ptr(),
        args: rt::EMPTY.as_ptr(),
        typed_array: std::ptr::null::<i8>(),
    },
]);

/// A number for an argument of C type `kind`: often an edge value of the C
/// types, else a generated number.
pub unsafe fn fast_api_number(cg: *mut CodeGen, kind: i8) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    if !Random::chance(r, Tunable::call(FAST_API_CALL_EDGE_VALUE_CHANCE.p())) {
        if kind as u8 == b'f' || kind as u8 == b'd' {
            return CodeGen::value(cg, JsType::Number, 1);
        }
        return CodeGen::integer(cg);
    }
    num(t, *(FAST_API_NUMBER_EDGES.p() as *const f64).add(Random::index(r, size_of::<[f64; 20]>() / size_of::<f64>())))
        as *mut Expression
}

pub static FAST_API_NUMBER_EDGES: rt::Const<[f64; 20]> = rt::Const::new([
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    -1.5,
    127.0,
    255.0,
    65535.0,
    2147483647.0,
    -2147483648.0,
    2147483648.0,
    4294967295.0,
    4294967296.0,
    9007199254740991.0,
    -9007199254740991.0,
    1.8446744073709552e19,
    3.4028234663852886e38,
    1e308,
    5e-324,
]);

/// An argument of `kind` for a FastCAPI method. `api` is the receiver.
pub unsafe fn fast_api_argument(
    cg: *mut CodeGen,
    kind: i8,
    method: *const FastApiMethod,
    api: basic_string_view<i8, CharTraitsI8>,
) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    let small_numbers = FastApiArgumentClosure { r, cg };
    match kind as u8 {
        b'b' => CodeGen::boolean(cg),
        b'n' => CodeGen::bigint(cg),
        b's' => CodeGen::value(cg, JsType::String, 1),
        b'U' => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            make(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Uint8Array".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [num(t, Random::range(r, 0, 64) as f64) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        b'A' => {
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            FastApiArgumentClosure::call(t_3.p(), &raw const small_numbers);
            array(t, t_3.live()) as *mut Expression
        }
        b'T' => {
            rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
            let big = basic_string_view::<i8, CharTraitsI8>::from_s((*method).typed_array)
                .find_str_2(c"Big".as_ptr(), 0)
                == 0;
            let n = Random::small_count(r, Tunable::as_int(FAST_API_CALL_MAX_PARAMS.p()).wrapping_mul(2), 0.5);
            for _ in 0..n {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut elements,
                    if big { CodeGen::bigint(cg) } else { fast_api_number(cg, b'd' as i8) },
                );
            }
            {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                make(
                    t,
                    id(t, basic_string_view::<i8, CharTraitsI8>::from_s((*method).typed_array)) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut elements);
                                    t_3 = [array(t, t_2.live()) as *mut Expression];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression
            }
        }
        b'p' => {
            if Random::coin(r) {
                call_method(
                    t,
                    id(t, api) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"get_pointer".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression
            } else {
                null(t) as *mut Expression
            }
        }
        b'x' => CodeGen::value(cg, JsType::Unknown, 1),
        _ => fast_api_number(cg, kind),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiArgumentClosure {
    pub r: *mut Random,
    pub cg: *mut CodeGen,
}

impl FastApiArgumentClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorExpressionPtrAllocator, this: *const Self) {
        *ret = VectorExpressionPtrAllocator::new();
        let _elements = rt::guard(ret);
        let n = Random::small_count((*this).r, Tunable::as_int(FAST_API_CALL_MAX_PARAMS.p()).wrapping_mul(2), 0.5);
        for _ in 0..n {
            VectorExpressionPtrAllocator::push_back_move_move(ret, fast_api_number((*this).cg, b'd' as i8));
        }
        core::mem::forget(_elements);
    }
}

/// Fuzzilli's FastApiCallFuzzer (V8CommonProfile.swift:1187-1218), with the
/// methods of d8.test.FastCAPI at :97-100 and :1136-1141. A function calls a
/// method of the API object with typed arguments in a try block. The program
/// prepares the function, calls it twice, optimizes it and calls it again.
/// This port knows more methods than Fuzzilli: all the methods of
/// src/d8/d8-test.cc that work without Wasm, and the fast attribute.
pub unsafe fn gen_fast_api_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    push(
        out,
        CodeGen::declare(
            cg,
            make(
                t,
                member(
                    t,
                    member(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"d8".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"test".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"FastCAPI".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression,
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"api".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ),
    );
    let api = last_declared(ctx);
    let mut fn_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let param_count: i32 = if Random::chance(r, Tunable::call(FAST_API_CALL_NO_PARAMS_CHANCE.p())) {
        0
    } else {
        Random::range(r, 1, Tunable::as_int(FAST_API_CALL_MAX_PARAMS.p()) as isize) as i32
    };
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    for _ in 0..param_count {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut params,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::declare(f_ctx, *VectorStringViewAllocator::back(&raw mut params), JsType::Unknown, false);
    }
    let mut f_cg = CodeGen::new(f_ctx);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(&raw mut f_cg, f_ctx, body_size(r, Tunable::as_int(FAST_API_CALL_MAX_STATEMENTS.p())))
    );
    // The API call. A setter of the fast attribute has no result.
    let methods: usize = size_of::<[FastApiMethod; 42]>() / size_of::<FastApiMethod>();
    let result = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        let_(t, result, std::ptr::null_mut::<Expression>()) as *mut Statement,
    );
    let pick = Random::index(r, size_of::<[FastApiMethod; 42]>() / size_of::<FastApiMethod>() + 1);
    let call: *mut Expression = if pick == methods {
        let attribute = member(
            t,
            id(t, api) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"fast_attribute".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        if Random::coin(r) {
            attribute
        } else {
            assign(t, attribute, fast_api_number(&raw mut f_cg, b'i' as i8), AssignOp::Assign) as *mut Expression
        }
    } else {
        let method = (FAST_API_METHODS.p() as *const FastApiMethod).add(pick);
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        let mut k = (*method).args;
        while *k != 0 {
            if !VectorStringViewAllocator::empty(&raw const params)
                && Random::chance(r, Tunable::call(FAST_API_CALL_PARAM_ARGUMENT_CHANCE.p()))
            {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut args,
                    id(t, *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut params))
                        as *mut Expression,
                );
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut args,
                    fast_api_argument(&raw mut f_cg, *k, method, api),
                );
            }
            k = k.add(1);
        }
        call_method(
            t,
            id(t, api) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8>::from_s((*method).name),
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
        ) as *mut Expression
    };
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [CodeGen::stmt(
                        &raw mut f_cg,
                        assign(t, id(t, result) as *mut Expression, call, AssignOp::Assign) as *mut Expression,
                    )];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        VectorStatementPtrAllocator::push_back_move_move(body, guarded(ctx, t_3.live()));
    }
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, id(t, result) as *mut Expression) as *mut Statement,
    );
    let fn_: *mut FunctionDeclaration = {
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        function_decl(
            t,
            fn_name,
            {
                VectorStringViewAllocator::construct_copy(t_3.p(), &raw const params);
                t_3.live()
            },
            {
                *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                t_2.live()
            },
            false,
            false,
        )
    };
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // The same arguments for each call (V8CommonProfile.swift:1204-1215).
    rt::scoped!(VectorStringViewAllocator, arg_names = VectorStringViewAllocator::new());
    let arg_count = Random::range(r, 0, param_count.wrapping_add(1) as isize) as i32;
    for _ in 0..arg_count {
        push(
            out,
            CodeGen::declare(
                cg,
                fast_api_number(
                    cg,
                    Random::pick_initializer_list::<i8>(
                        r,
                        initializer_list::<i8> {
                            __begin: &[b'i' as i8, b'd' as i8] as *const [i8; 2] as *const i8,
                            __size: 2,
                        },
                    ),
                ),
                JsType::Number,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"x".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        VectorStringViewAllocator::push_back_move_move(&raw mut arg_names, last_declared(ctx));
    }
    let guard_calls = Random::chance(r, Tunable::call(FAST_API_CALL_GUARD_CALLS_CHANCE.p()));
    let call_fn = GenFastApiCallClosure {
        arg_names: &raw mut arg_names,
        t: &raw mut t,
        cg,
        fn_name: &raw mut fn_name,
        out: &raw mut out,
        guard_calls: &raw const guard_calls,
        ctx,
    };
    GenFastApiCallClosure::call(&raw const call_fn);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"PrepareFunctionForOptimization".as_ptr(),
                        __size: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenFastApiCallClosure::call(&raw const call_fn);
    GenFastApiCallClosure::call(&raw const call_fn);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    if Random::chance(r, Tunable::call(FAST_API_CALL_TURBOFAN_CHANCE.p())) {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeFunctionOnNextCall".as_ptr(),
                            __size: 26,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeMaglevOnNextCall".as_ptr(),
                            __size: 24,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenFastApiCallClosure::call(&raw const call_fn);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenFastApiCallClosure {
    pub arg_names: *mut VectorStringViewAllocator,
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub fn_name: *mut basic_string_view<i8, CharTraitsI8>,
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub guard_calls: *const bool,
    pub ctx: *mut GenContext,
}

impl GenFastApiCallClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        for a in rt::values(
            VectorStringViewAllocator::begin((*this).arg_names).__i,
            VectorStringViewAllocator::end((*this).arg_names).__i,
        ) {
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, id(*(*this).t, a) as *mut Expression);
        }
        let s = CodeGen::stmt(
            (*this).cg,
            call(
                *(*this).t,
                id(*(*this).t, *(*this).fn_name) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression,
        );
        {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            push(
                *(*this).out,
                if *(*this).guard_calls {
                    guarded((*this).ctx, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t = [s];
                                    &raw const t
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    })
                } else {
                    s
                },
            );
        }
    }
}

// --- HomomorphicFeedback ----------------------------------------------------

pub static HOMOMORPHIC_FEEDBACK_MIN_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_min_objects() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_MIN_OBJECTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.min_objects".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        5.0,
        2.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest objects".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOMOMORPHIC_FEEDBACK_MAX_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_max_objects() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_MAX_OBJECTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.max_objects".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        8.0,
        2.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most objects".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_warmup_objects() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.warmup_objects".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"objects passed to the consumer before the optimization request".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOMOMORPHIC_FEEDBACK_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_pool_size() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_POOL_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.pool_size".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"property names in the shared pool".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOMOMORPHIC_FEEDBACK_LOAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_load_chance() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_LOAD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.load_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the consumer loads the common property first".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_max_statements() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.max_statements".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the consumer".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOMOMORPHIC_FEEDBACK_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_guard_chance() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HomomorphicFeedback.guard_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the calls in the loops are guarded".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's HomomorphicFeedbackFuzzer (V8CommonProfile.swift:794-849).
/// Objects get a distinct, a common and again a distinct property from a small
/// name pool. Thus the common property is at different offsets, and some
/// objects share a map. A consumer loads the common property. It warms up on
/// some objects, is optimized and then runs on all objects. The homomorphic
/// mode of ShapeChange (generators.cc) is similar, with fresh names.
pub unsafe fn gen_homomorphic_feedback(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let pool = Tunable::as_int(HOMOMORPHIC_FEEDBACK_POOL_SIZE.p());
    let min_objects = Tunable::as_int(HOMOMORPHIC_FEEDBACK_MIN_OBJECTS.p());
    let total = Random::range(
        r,
        min_objects as isize,
        min_objects.max(Tunable::as_int(HOMOMORPHIC_FEEDBACK_MAX_OBJECTS.p())) as isize,
    ) as i32;
    let common = pool_name(r, pool);
    rt::scoped!(VectorStringViewAllocator, objects = VectorStringViewAllocator::new());
    for _ in 0..total {
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    object(t, {
                        VectorNodePtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Node> {
                                __begin: {
                                    t_2 = [prop(t, pool_name(r, pool), CodeGen::value(cg, JsType::Unknown, 1))
                                        as *mut Node];
                                    &raw const t_2
                                } as *const *mut Node,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Expression,
                    JsType::Object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"o".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        VectorStringViewAllocator::push_back_move_move(&raw mut objects, last_declared(ctx));
    }
    for pass in 0..2i32 {
        for o in rt::values(
            VectorStringViewAllocator::begin(&raw mut objects).__i,
            VectorStringViewAllocator::end(&raw mut objects).__i,
        ) {
            let name: basic_string_view<i8, CharTraitsI8> = if pass == 0 { common } else { pool_name(r, pool) };
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        member(t, id(t, o) as *mut Expression, name) as *mut Expression,
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
    }
    // V8CommonProfile.swift:819-828.
    let mut fn_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let param = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    GenContext::declare(f_ctx, param, JsType::Object, false);
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    if Random::chance(r, Tunable::call(HOMOMORPHIC_FEEDBACK_LOAD_CHANCE.p())) {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            CodeGen::declare(
                &raw mut f_cg,
                member(t, id(t, param) as *mut Expression, common) as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    {
        rt::temp!(t_3, VectorStatementPtrAllocator);
        CodeGen::body(
            t_3.p(),
            &raw mut f_cg,
            f_ctx,
            body_size(r, Tunable::as_int(HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS.p())),
        );
        push_all(&raw mut body, t_3.live());
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
    );
    {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        push(
            out,
            function_decl(
                t,
                fn_name,
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_3.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [param];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
                {
                    *t_4.p() = VectorStatementPtrAllocator::new_move(&raw mut body);
                    t_4.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // V8CommonProfile.swift:830-848.
    let guard = Random::chance(r, Tunable::call(HOMOMORPHIC_FEEDBACK_GUARD_CHANCE.p()));
    let loop_ = GenHomomorphicFeedbackClosure {
        t: &raw mut t,
        objects: &raw mut objects,
        ctx,
        cg,
        fn_name: &raw mut fn_name,
        out: &raw mut out,
        guard: &raw const guard,
    };
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"PrepareFunctionForOptimization".as_ptr(),
                        __size: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenHomomorphicFeedbackClosure::call(
        &raw const loop_,
        total.min(Tunable::as_int(HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS.p())),
    );
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"OptimizeFunctionOnNextCall".as_ptr(),
                        __size: 26,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenHomomorphicFeedbackClosure::call(&raw const loop_, total);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenHomomorphicFeedbackClosure {
    pub t: *mut *mut Tree,
    pub objects: *mut VectorStringViewAllocator,
    pub ctx: *mut GenContext,
    pub cg: *mut CodeGen,
    pub fn_name: *mut basic_string_view<i8, CharTraitsI8>,
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub guard: *const bool,
}

impl GenHomomorphicFeedbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, count: i32) {
        rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
        for i in 0..count {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut elements,
                id(*(*this).t, *VectorStringViewAllocator::index((*this).objects, i as usize)) as *mut Expression,
            );
        }
        let x = Builder::fresh_name(
            (*(*this).ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let call: *mut Statement = {
            let mut t = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            CodeGen::stmt(
                (*this).cg,
                ast_builder::call(*(*this).t, id(*(*this).t, *(*this).fn_name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [id(*(*this).t, x) as *mut Expression];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_2.live()
                }) as *mut Expression,
            )
        };
        {
            rt::temp!(t, VectorExpressionPtrAllocator);
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            push(
                *(*this).out,
                for_of(
                    *(*this).t,
                    VariableKind::Const,
                    x,
                    array(*(*this).t, {
                        *t.p() = VectorExpressionPtrAllocator::new_move(&raw mut elements);
                        t.live()
                    }) as *mut Expression,
                    block(*(*this).t, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_5 = [if *(*this).guard {
                                        guarded((*this).ctx, {
                                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                                t_4.p(),
                                                initializer_list::<*mut Statement> {
                                                    __begin: {
                                                        t_2 = [call];
                                                        &raw const t_2
                                                    }
                                                        as *const *mut Statement,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        })
                                    } else {
                                        call
                                    }];
                                    &raw const t_5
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
    }
}

// --- ProtoAssignSeq ---------------------------------------------------------

pub static PROTO_ASSIGN_SEQ_MIN_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_min_stores() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MIN_STORES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProtoAssignSeq.min_stores".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest stores to the prototype in a row".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_stores() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MAX_STORES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProtoAssignSeq.max_stores".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most stores to the prototype in a row".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTO_ASSIGN_SEQ_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_pool_size() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_POOL_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProtoAssignSeq.pool_size".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"property names in the shared pool".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_params() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProtoAssignSeq.max_params".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the containing function and of the function that gets the prototype stores"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_statements() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProtoAssignSeq.max_statements".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in each body of the template".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_super_class_chance() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProtoAssignSeq.super_class_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a class extends a visible class or a builtin constructor".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's ProtoAssignSeqOptFuzzer (V8CommonProfile.swift:1220-1266). In a
/// containing function, the program makes a plain function, an arrow, a
/// generator, an async function, a constructor or a class. It reads the
/// prototype, stores 2-10 primitives to `prototype.<name>` in a row and calls
/// `new` in a try block. Arrows, generators and async functions are not
/// constructors. The proto_seq mode of ShapeChange (generators.cc) is a
/// simpler version.
pub unsafe fn gen_proto_assign_seq(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let pool = Tunable::as_int(PROTO_ASSIGN_SEQ_POOL_SIZE.p());
    let max_statements = Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_STATEMENTS.p());
    let outer_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(o_ctx = GenContext::nested(ctx, true, false, false, false));
    rt::object!(
        VectorExpressionPtrAllocator,
        outer_params = CodeGen::parameters(
            cg,
            o_ctx,
            Random::range(r, 0, Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_PARAMS.p()) as isize) as i32,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<VectorStringViewAllocator>(),
            std::ptr::null_mut::<VectorJsType>()
        )
    );
    let mut o_cg = CodeGen::new(o_ctx);
    rt::scoped!(VectorStatementPtrAllocator, outer = VectorStatementPtrAllocator::new());
    // V8CommonProfile.swift:1225-1241.
    let fn_ = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let kind = Random::index(r, 6);
    if kind == 5 {
        let mut super_class: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::chance(r, Tunable::call(PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE.p())) {
            super_class = CodeGen::variable(&raw mut o_cg, JsType::Class) as *mut Expression;
            if super_class.is_null() {
                super_class = id(
                    t,
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"Object".as_ptr(),
                                c"Array".as_ptr(),
                                c"Error".as_ptr(),
                                c"Map".as_ptr(),
                                c"Promise".as_ptr(),
                                c"Uint8Array".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size: 6,
                        },
                    )),
                ) as *mut Expression;
            }
        }
        rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
        let fields = Random::small_count(r, max_statements, 0.5);
        for _ in 0..fields {
            rt::object!(f_ctx = GenContext::nested(o_ctx, true, true, false, false));
            (*f_ctx).syntax.strict = true;
            (*f_ctx).syntax.in_class_field = true;
            (*f_ctx).syntax.has_arguments = false;
            (*f_ctx).syntax.in_method = true;
            let mut f_cg = CodeGen::new(f_ctx);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_field(t, pool_name(r, pool), CodeGen::value(&raw mut f_cg, JsType::Unknown, 1), false)
                    as *mut Node,
            );
        }
        if Random::coin(r) {
            rt::object!(m_ctx = GenContext::nested(o_ctx, true, false, false, false));
            (*m_ctx).syntax.strict = true;
            (*m_ctx).syntax.in_method = true;
            (*m_ctx).syntax.has_super_class = !super_class.is_null();
            let mut m_cg = CodeGen::new(m_ctx);
            rt::object!(
                VectorStatementPtrAllocator,
                m_body = CodeGen::body(&raw mut m_cg, m_ctx, body_size(r, max_statements))
            );
            VectorStatementPtrAllocator::push_back_move_move(
                m_body,
                return_(t, CodeGen::value(&raw mut m_cg, JsType::Unknown, 1)) as *mut Statement,
            );
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_method(
                    t,
                    pool_name(r, pool),
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(m_body)).0,
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    false,
                ) as *mut Node,
            );
        }
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut outer,
            class_decl(t, fn_, super_class, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut members)).0)
                as *mut Statement,
        );
        GenContext::declare(o_ctx, fn_, JsType::Class, true);
    } else {
        let is_arrow = kind == 1;
        let is_generator = kind == 2;
        let is_async = kind == 3;
        rt::object!(g_ctx = GenContext::nested(o_ctx, true, is_arrow, is_async, is_generator));
        rt::object!(
            VectorExpressionPtrAllocator,
            params = CodeGen::parameters(
                &raw mut o_cg,
                g_ctx,
                Random::range(r, 0, Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_PARAMS.p()) as isize) as i32,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData
                },
                std::ptr::null_mut::<VectorStringViewAllocator>(),
                std::ptr::null_mut::<VectorJsType>()
            )
        );
        let mut g_cg = CodeGen::new(g_ctx);
        rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
        if kind == 4 {
            // A constructor stores to `this` (V8CommonProfile.swift:1235).
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                CodeGen::stmt(
                    &raw mut g_cg,
                    assign(
                        t,
                        member(t, this_(t) as *mut Expression, pool_name(r, pool)) as *mut Expression,
                        CodeGen::value(&raw mut g_cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        {
            rt::temp!(t_2, VectorStatementPtrAllocator);
            CodeGen::body(t_2.p(), &raw mut g_cg, g_ctx, body_size(r, max_statements));
            push_all(&raw mut body, t_2.live());
        }
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            return_(t, CodeGen::value(&raw mut g_cg, JsType::Unknown, 1)) as *mut Statement,
        );
        if is_arrow {
            let arrow = ast_builder::arrow(
                t,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                false,
            );
            VectorExpressionPtrAllocator::assign_move(&raw mut (*arrow).base_function_data.params, params);
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut outer,
                const_(t, fn_, arrow as *mut Expression) as *mut Statement,
            );
            GenContext::declare(o_ctx, fn_, JsType::Function, true);
        } else {
            let decl = function_decl(
                t,
                fn_,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                is_async,
                is_generator,
            );
            VectorExpressionPtrAllocator::assign_move(&raw mut (*decl).base_function_data.params, params);
            VectorStatementPtrAllocator::push_back_move_move(&raw mut outer, decl as *mut Statement);
            GenContext::declare(o_ctx, fn_, if kind == 4 { JsType::Class } else { JsType::Function }, false);
        }
    }
    // V8CommonProfile.swift:1242-1253. Arrows and async functions have no
    // prototype, so the stores then go to a new object.
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut outer,
        CodeGen::declare(
            &raw mut o_cg,
            member(
                t,
                id(t, fn_) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"prototype".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"proto".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ),
    );
    if kind == 1 || kind == 3 {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut outer,
            CodeGen::stmt(
                &raw mut o_cg,
                assign(
                    t,
                    member(
                        t,
                        id(t, fn_) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"prototype".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    object(t, &mut rt::scoped(VectorNodePtrAllocator::new()).0) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        CodeGen::body(t_2.p(), &raw mut o_cg, o_ctx, Random::small_count(r, max_statements, 0.5));
        push_all(&raw mut outer, t_2.live());
    }
    let min_stores = Tunable::as_int(PROTO_ASSIGN_SEQ_MIN_STORES.p());
    let stores = Random::range(
        r,
        min_stores as isize,
        min_stores.max(Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_STORES.p())) as isize,
    ) as i32;
    for _ in 0..stores {
        let type_ = Random::pick_initializer_list::<JsType>(
            r,
            initializer_list::<JsType> {
                __begin: &[JsType::Number, JsType::String, JsType::Boolean, JsType::BigInt, JsType::Nullish]
                    as *const [JsType; 5] as *const JsType,
                __size: 5,
            },
        );
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut outer,
            CodeGen::stmt(
                &raw mut o_cg,
                assign(
                    t,
                    member(
                        t,
                        member(
                            t,
                            id(t, fn_) as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"prototype".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        pool_name(r, pool),
                    ) as *mut Expression,
                    CodeGen::value(&raw mut o_cg, type_, 1),
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    // V8CommonProfile.swift:1254-1261.
    {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        CodeGen::body(t_2.p(), &raw mut o_cg, o_ctx, Random::small_count(r, max_statements, 0.5));
        push_all(&raw mut outer, t_2.live());
    }
    {
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        CodeGen::declare_guarded(
            t_3.p(),
            &raw mut o_cg,
            make(t, id(t, fn_) as *mut Expression, {
                CodeGen::arguments_i32(t_2.p(), &raw mut o_cg, 0, 2);
                t_2.live()
            }) as *mut Expression,
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push_all(&raw mut outer, t_3.live());
    }
    {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        CodeGen::body(t_2.p(), &raw mut o_cg, o_ctx, Random::small_count(r, max_statements, 0.5));
        push_all(&raw mut outer, t_2.live());
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut outer,
        return_(t, CodeGen::value(&raw mut o_cg, JsType::Unknown, 1)) as *mut Statement,
    );
    let decl = function_decl(
        t,
        outer_name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut outer)).0,
        false,
        false,
    );
    let outer_arity = VectorExpressionPtrAllocator::size(outer_params);
    VectorExpressionPtrAllocator::assign_move(&raw mut (*decl).base_function_data.params, outer_params);
    push(out, decl as *mut Statement);
    GenContext::declare(ctx, outer_name, JsType::Function, false);
    // V8CommonProfile.swift:1263-1264.
    {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        CodeGen::declare_guarded(
            t_2.p(),
            cg,
            CodeGen::call_with_arguments(cg, id(t, outer_name) as *mut Expression, outer_arity as i32)
                as *mut Expression,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push_all(out, t_2.live());
    }
    true
}

// --- MapTransitionFocus -----------------------------------------------------

pub static MAP_TRANSITION_FOCUS_MIN_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_min_steps() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MIN_STEPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.min_steps".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest focused steps in the block".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_steps() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_STEPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.max_steps".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most focused steps in the block".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_pool_size() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_POOL_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.pool_size".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"property names in the shared pool".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_extra_props() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.max_extra_props".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"properties of a new object after the first one".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_stores() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_STORES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.max_stores".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most stores in one store step".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_MAKER_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_maker_calls() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAKER_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.maker_calls".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"objects made by each object maker, constructor or class".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_LOOP_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_loop_count() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_LOOP_COUNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.loop_count".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e04,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"iterations of the loop that calls a function with objects".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_statements() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapTransitionFocus.max_statements".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in a function of the block".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

/// The weights of Fuzzilli's focused generators (V8CommonProfile.swift:575-588),
/// in the order of the cases in MapTransitionFocus. The last step merges the
/// function definition and the function call generators.
pub static MAP_TRANSITION_STEP_WEIGHTS: rt::Const<[f64; 9]> =
    rt::Const::new([2.0, 1.0, 1.0, 1.0, 1.0, 1e01, 1e01, 5.0, 4.0]);

/// Fuzzilli's MapTransitionFuzzer (V8CommonProfile.swift:415-604). A block of
/// focused steps works on a few objects and a small shared name pool. The steps
/// make literals, makers, constructors and classes, and load, store or
/// configure properties. Then %HeapObjectVerify checks each object of the block.
pub unsafe fn gen_map_transition_focus(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let pool = Tunable::as_int(MAP_TRANSITION_FOCUS_POOL_SIZE.p());
    let max_statements = Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_STATEMENTS.p());
    rt::scoped!(VectorStringViewAllocator, objects = VectorStringViewAllocator::new());
    // Property names "a" and up to max_extra_props names more, without
    // duplicates (V8CommonProfile.swift:430-446).
    let mut names = GenMapTransitionFocusClosure { r, pool: &raw const pool };
    // A literal of `names` with values that `vcg` makes.
    let mut literal = GenMapTransitionFocusClosure_2 { names: &raw mut names, t: &raw mut t };
    let mut some_object = GenMapTransitionFocusClosure_3 { objects: &raw mut objects, t: &raw mut t, r };
    // `count` objects from `new C()` or `maker()`.
    let make_objects =
        GenMapTransitionFocusClosure_5 { t: &raw mut t, cg, out: &raw mut out, objects: &raw mut objects, ctx };
    let min_steps = Tunable::as_int(MAP_TRANSITION_FOCUS_MIN_STEPS.p());
    let steps = Random::range(
        r,
        min_steps as isize,
        min_steps.max(Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_STEPS.p())) as isize,
    ) as i32;
    rt::object!(
        VectorF64Allocator,
        weights = VectorF64Allocator::construct_with_first_first::<*const f64, *const f64>(
            begin_const::<f64, 9>(MAP_TRANSITION_STEP_WEIGHTS.p()),
            end_const::<f64, 9>(MAP_TRANSITION_STEP_WEIGHTS.p())
        )
    );
    for _ in 0..steps {
        let mut kind = Random::weighted(r, weights);
        // Loads, stores and defineProperty need an object of the block.
        if VectorStringViewAllocator::empty(&raw const objects) && kind >= 5 && kind <= 7 {
            kind = 1;
        }
        match kind {
            0 => {
                // A primitive value (V8CommonProfile.swift:449-463).
                let type_ = Random::pick_initializer_list::<JsType>(
                    r,
                    initializer_list::<JsType> {
                        __begin: &[JsType::Number, JsType::Number, JsType::String] as *const [JsType; 3]
                            as *const JsType,
                        __size: 3,
                    },
                );
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        if matches!(type_, JsType::String) { CodeGen::string(cg) } else { CodeGen::number(cg) },
                        type_,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"v".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
            1 => {
                // An object literal (:464-471).
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        GenMapTransitionFocusClosure_2::call(&raw const literal, cg) as *mut Expression,
                        JsType::Object,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"o".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                VectorStringViewAllocator::push_back_move_move(&raw mut objects, last_declared(ctx));
            }
            2 => {
                // An object maker called several times (:472-483).
                let fn_ = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mk".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
                rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
                rt::object!(
                    VectorExpressionPtrAllocator,
                    params = CodeGen::parameters(
                        cg,
                        f_ctx,
                        Random::index(r, 3) as i32,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"a".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        },
                        std::ptr::null_mut::<VectorStringViewAllocator>(),
                        std::ptr::null_mut::<VectorJsType>()
                    )
                );
                let arity = VectorExpressionPtrAllocator::size(params) as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                let decl: *mut FunctionDeclaration = {
                    rt::temp!(t_2, VectorStringViewAllocator);
                    let mut t_3 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_4, VectorStatementPtrAllocator);
                    function_decl(
                        t,
                        fn_,
                        {
                            *t_2.p() = VectorStringViewAllocator::new();
                            t_2.live()
                        },
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_4.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_3 = [return_(
                                            t,
                                            GenMapTransitionFocusClosure_2::call(&raw const literal, &raw mut f_cg)
                                                as *mut Expression,
                                        ) as *mut Statement];
                                        &raw const t_3
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_4.live()
                        },
                        false,
                        false,
                    )
                };
                VectorExpressionPtrAllocator::assign_move(&raw mut (*decl).base_function_data.params, params);
                push(out, decl as *mut Statement);
                GenContext::declare(ctx, fn_, JsType::Function, false);
                GenMapTransitionFocusClosure_5::call(&raw const make_objects, fn_, false, arity);
            }
            3 => {
                // A constructor function that stores to `this` (:484-496).
                let fn_ = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"C".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
                rt::object!(
                    VectorExpressionPtrAllocator,
                    params = CodeGen::parameters(
                        cg,
                        f_ctx,
                        Random::index(r, 3) as i32,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"a".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        },
                        std::ptr::null_mut::<VectorStringViewAllocator>(),
                        std::ptr::null_mut::<VectorJsType>()
                    )
                );
                let arity = VectorExpressionPtrAllocator::size(params) as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
                {
                    let mut range = rt::room!(VectorStringViewAllocator);
                    GenMapTransitionFocusClosure::call(&raw mut range, &raw const names);
                    let _range = rt::guard(&raw mut range);
                    for name in rt::values(
                        VectorStringViewAllocator::begin(&raw mut range).__i,
                        VectorStringViewAllocator::end(&raw mut range).__i,
                    ) {
                        VectorStatementPtrAllocator::push_back_move_move(
                            &raw mut body,
                            CodeGen::stmt(
                                &raw mut f_cg,
                                assign(
                                    t,
                                    member(t, this_(t) as *mut Expression, name) as *mut Expression,
                                    CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
                                    AssignOp::Assign,
                                ) as *mut Expression,
                            ),
                        );
                    }
                }
                let decl = function_decl(
                    t,
                    fn_,
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                    false,
                    false,
                );
                VectorExpressionPtrAllocator::assign_move(&raw mut (*decl).base_function_data.params, params);
                push(out, decl as *mut Statement);
                GenContext::declare(ctx, fn_, JsType::Class, false);
                GenMapTransitionFocusClosure_5::call(&raw const make_objects, fn_, true, arity);
            }
            4 => {
                // A class with instance fields, sometimes a subclass (:497-511).
                let fn_ = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"C".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let super_class = if Random::coin(r) {
                    CodeGen::variable(cg, JsType::Class)
                } else {
                    std::ptr::null_mut::<Identifier>()
                } as *mut Expression;
                rt::object!(f_ctx = GenContext::nested(ctx, true, true, false, false));
                (*f_ctx).syntax.strict = true;
                (*f_ctx).syntax.in_class_field = true;
                (*f_ctx).syntax.has_arguments = false;
                (*f_ctx).syntax.in_method = true;
                let mut f_cg = CodeGen::new(f_ctx);
                rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
                {
                    let mut range = rt::room!(VectorStringViewAllocator);
                    GenMapTransitionFocusClosure::call(&raw mut range, &raw const names);
                    let _range = rt::guard(&raw mut range);
                    for name in rt::values(
                        VectorStringViewAllocator::begin(&raw mut range).__i,
                        VectorStringViewAllocator::end(&raw mut range).__i,
                    ) {
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut members,
                            class_field(t, name, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1), false) as *mut Node,
                        );
                    }
                }
                push(
                    out,
                    class_decl(
                        t,
                        fn_,
                        super_class,
                        &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut members)).0,
                    ) as *mut Statement,
                );
                GenContext::declare(ctx, fn_, JsType::Class, true);
                // A visible class can need arguments, so these objects are guarded.
                let count = Tunable::as_int(MAP_TRANSITION_FOCUS_MAKER_CALLS.p());
                for _ in 0..count {
                    {
                        rt::temp!(t_2, VectorExpressionPtrAllocator);
                        rt::temp!(t_4, VectorStatementPtrAllocator);
                        push_all(out, {
                            CodeGen::declare_guarded(
                                t_4.p(),
                                cg,
                                make(t, id(t, fn_) as *mut Expression, {
                                    *t_2.p() = VectorExpressionPtrAllocator::new();
                                    t_2.live()
                                }) as *mut Expression,
                                JsType::Object,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"o".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                            );
                            t_4.live()
                        });
                    }
                    VectorStringViewAllocator::push_back_move_move(&raw mut objects, last_declared(ctx));
                }
            }
            5 => {
                // Stores of shared names (:517-524).
                let stores: i32 = 1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_STORES.p()).wrapping_sub(1),
                    0.5,
                ));
                for _ in 0..stores {
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            assign(
                                t,
                                member(
                                    t,
                                    GenMapTransitionFocusClosure_3::call(&raw const some_object),
                                    pool_name(r, pool),
                                ) as *mut Expression,
                                CodeGen::value(cg, JsType::Unknown, 1),
                                AssignOp::Assign,
                            ) as *mut Expression,
                        ),
                    );
                }
            }
            6 => {
                // A load of a shared name (:512-516).
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        member(t, GenMapTransitionFocusClosure_3::call(&raw const some_object), pool_name(r, pool))
                            as *mut Expression,
                        JsType::Unknown,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"v".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
            7 => {
                // Object.defineProperty with random flags (:525-531).
                rt::object!(
                    props = VectorNodePtrAllocator::construct_from_initializer_list(initializer_list::<*mut Node> {
                        __begin: &[prop(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"value".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData
                            },
                            CodeGen::value(cg, JsType::Unknown, 1)
                        ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                        __size: 1
                    })
                );
                {
                    let mut t_2 = rt::room!([*const i8; 3]);
                    *(&raw mut t_2 as *mut *const i8) = c"writable".as_ptr();
                    *(&raw mut t_2 as *mut *const i8).add(1) = c"enumerable".as_ptr();
                    *(&raw mut t_2 as *mut *const i8).add(2) = c"configurable".as_ptr();
                    let mut range =
                        initializer_list::<*const i8> { __begin: &raw mut t_2 as *const *const i8, __size: 3 };
                    for at_3 in rt::each(range.begin(), range.end()) {
                        let flag = basic_string_view::<i8, CharTraitsI8>::from_s(*at_3);
                        if Random::coin(r) {
                            VectorNodePtrAllocator::push_back_move_move(
                                props,
                                prop(t, flag, bool_(t, Random::coin(r)) as *mut Expression) as *mut Node,
                            );
                        }
                    }
                }
                // A non-configurable property can make a later redefinition throw.
                {
                    rt::temp!(t_2, VectorNodePtrAllocator);
                    let mut t_3 = rt::room!([*mut Expression; 3]);
                    rt::temp!(t_4, VectorExpressionPtrAllocator);
                    let mut t_5 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_6, VectorStatementPtrAllocator);
                    push(
                        out,
                        guarded(ctx, {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_6.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_5 = [CodeGen::stmt(
                                            cg,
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
                                                    __data: c"defineProperty".as_ptr(),
                                                    __size: 14,
                                                    _of: std::marker::PhantomData,
                                                },
                                                {
                                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                        t_4.p(),
                                                        initializer_list::<*mut Expression> {
                                                            __begin: {
                                                                t_3 = [
                                                                    GenMapTransitionFocusClosure_3::call(
                                                                        &raw const some_object,
                                                                    ),
                                                                    str_(t, pool_name(r, pool)) as *mut Expression,
                                                                    object(t, {
                                                                        *t_2.p() =
                                                                            VectorNodePtrAllocator::new_move(props);
                                                                        t_2.live()
                                                                    })
                                                                        as *mut Expression,
                                                                ];
                                                                &raw const t_3
                                                            }
                                                                as *const *mut Expression,
                                                            __size: 3,
                                                        },
                                                    );
                                                    t_4.live()
                                                },
                                            ) as *mut Expression,
                                        )];
                                        &raw const t_5
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_6.live()
                        }),
                    );
                }
            }
            _ => {
                // A function with object parameters, called in a loop (:532-571).
                let fn_ = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"f".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let p0 = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let p1 = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
                GenContext::declare(f_ctx, p1, JsType::Object, false);
                GenContext::declare(f_ctx, p0, JsType::Object, false);
                let mut f_cg = CodeGen::new(f_ctx);
                rt::object!(
                    VectorStatementPtrAllocator,
                    body = CodeGen::body(&raw mut f_cg, f_ctx, body_size(r, max_statements))
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    body,
                    return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
                );
                {
                    let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
                    rt::temp!(t_3, VectorStringViewAllocator);
                    rt::temp!(t_4, VectorStatementPtrAllocator);
                    push(
                        out,
                        function_decl(
                            t,
                            fn_,
                            {
                                VectorStringViewAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    InitializerListStringView {
                                        __begin: {
                                            t_2 = [p0, p1];
                                            &raw const t_2
                                        }
                                            as *const basic_string_view<i8, CharTraitsI8>,
                                        __size: 2,
                                    },
                                );
                                t_3.live()
                            },
                            {
                                *t_4.p() = VectorStatementPtrAllocator::new_move(body);
                                t_4.live()
                            },
                            false,
                            false,
                        ) as *mut Statement,
                    );
                }
                GenContext::declare(ctx, fn_, JsType::Function, false);
                let object_arg =
                    GenMapTransitionFocusClosure_4 { some_object: &raw mut some_object, literal: &raw mut literal, cg };
                let i = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"i".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let call: *mut Statement = {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    CodeGen::stmt(
                        cg,
                        ast_builder::call(t, id(t, fn_) as *mut Expression, {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [
                                            GenMapTransitionFocusClosure_4::call(&raw const object_arg),
                                            GenMapTransitionFocusClosure_4::call(&raw const object_arg),
                                        ];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        }) as *mut Expression,
                    )
                };
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_3, VectorStatementPtrAllocator);
                    let mut t_4 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_5, VectorStatementPtrAllocator);
                    push(
                        out,
                        counted_loop(
                            t,
                            i,
                            num(t, Tunable::as_int(MAP_TRANSITION_FOCUS_LOOP_COUNT.p()) as f64) as *mut Expression,
                            block(t, {
                                VectorStatementPtrAllocator::construct_from_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin: {
                                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                                t_3.p(),
                                                initializer_list::<*mut Statement> {
                                                    __begin: {
                                                        t_2 = [call];
                                                        &raw const t_2
                                                    }
                                                        as *const *mut Statement,
                                                    __size: 1,
                                                },
                                            );
                                            t_4 = [guarded(ctx, t_3.live())];
                                            &raw const t_4
                                        } as *const *mut Statement,
                                        __size: 1,
                                    },
                                );
                                t_5.live()
                            }) as *mut Statement,
                        ) as *mut Statement,
                    );
                }
            }
        }
    }
    // V8CommonProfile.swift:600-603.
    for o in rt::values(
        VectorStringViewAllocator::begin(&raw mut objects).__i,
        VectorStringViewAllocator::end(&raw mut objects).__i,
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HeapObjectVerify".as_ptr(),
                            __size: 16,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [id(t, o) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocusClosure {
    pub r: *mut Random,
    pub pool: *const i32,
}

impl GenMapTransitionFocusClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorStringViewAllocator, this: *const Self) {
        VectorStringViewAllocator::construct_from_initializer_list(
            ret,
            InitializerListStringView {
                __begin: &[basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                }] as *const [basic_string_view<i8, CharTraitsI8>; 1]
                    as *const basic_string_view<i8, CharTraitsI8>,
                __size: 1,
            },
        );
        let _result = rt::guard(ret);
        let extra = Random::small_count((*this).r, Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS.p()), 0.7);
        for _ in 0..extra {
            let name = pool_name((*this).r, *(*this).pool);
            if eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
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
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocusClosure_2 {
    pub names: *mut GenMapTransitionFocusClosure,
    pub t: *mut *mut Tree,
}

impl GenMapTransitionFocusClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, vcg: *mut CodeGen) -> *mut ObjectExpression {
        rt::scoped!(VectorNodePtrAllocator, props = VectorNodePtrAllocator::new());
        {
            let mut range = rt::room!(VectorStringViewAllocator);
            GenMapTransitionFocusClosure::call(&raw mut range, (*this).names);
            let _range = rt::guard(&raw mut range);
            for name in rt::values(
                VectorStringViewAllocator::begin(&raw mut range).__i,
                VectorStringViewAllocator::end(&raw mut range).__i,
            ) {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut props,
                    prop(*(*this).t, name, CodeGen::value(vcg, JsType::Unknown, 1)) as *mut Node,
                );
            }
        }
        object(*(*this).t, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut props)).0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocusClosure_3 {
    pub objects: *mut VectorStringViewAllocator,
    pub t: *mut *mut Tree,
    pub r: *mut Random,
}

impl GenMapTransitionFocusClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if VectorStringViewAllocator::empty((*this).objects) {
            return std::ptr::null_mut::<Expression>();
        }
        id(*(*this).t, *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>((*this).r, (*this).objects))
            as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocusClosure_5 {
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub objects: *mut VectorStringViewAllocator,
    pub ctx: *mut GenContext,
}

impl GenMapTransitionFocusClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: basic_string_view<i8, CharTraitsI8>, construct: bool, arity: i32) {
        let count = Tunable::as_int(MAP_TRANSITION_FOCUS_MAKER_CALLS.p());
        for _ in 0..count {
            let call: *mut Expression = {
                rt::temp!(t, VectorExpressionPtrAllocator);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                if construct {
                    make(*(*this).t, id(*(*this).t, fn_) as *mut Expression, {
                        CodeGen::arguments_i32(t.p(), (*this).cg, 0, arity);
                        t.live()
                    }) as *mut Expression
                } else {
                    ast_builder::call(*(*this).t, id(*(*this).t, fn_) as *mut Expression, {
                        CodeGen::arguments_i32(t_2.p(), (*this).cg, 0, arity);
                        t_2.live()
                    }) as *mut Expression
                }
            };
            push(
                *(*this).out,
                CodeGen::declare(
                    (*this).cg,
                    call,
                    JsType::Object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"o".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            VectorStringViewAllocator::push_back_move_move((*this).objects, last_declared((*this).ctx));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocusClosure_4 {
    pub some_object: *mut GenMapTransitionFocusClosure_3,
    pub literal: *mut GenMapTransitionFocusClosure_2,
    pub cg: *mut CodeGen,
}

impl GenMapTransitionFocusClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let o = GenMapTransitionFocusClosure_3::call((*this).some_object);
        if !o.is_null() {
            o
        } else {
            GenMapTransitionFocusClosure_2::call((*this).literal, (*this).cg) as *mut Expression
        }
    }
}

// --- JsonRoundTrip ----------------------------------------------------------

pub static JSON_ROUND_TRIP_MAX_PAYLOADS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_payloads() {
    Tunable::construct(
        JSON_ROUND_TRIP_MAX_PAYLOADS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JsonRoundTrip.max_payloads".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most values given to JSON.stringify".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JSON_ROUND_TRIP_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_variable_chance() {
    Tunable::construct(
        JSON_ROUND_TRIP_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JsonRoundTrip.variable_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability to stringify a visible variable rather than a new value".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JSON_ROUND_TRIP_CHANGE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_change_chance() {
    Tunable::construct(
        JSON_ROUND_TRIP_CHANGE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JsonRoundTrip.change_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a JSON text gets a one-character change".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JSON_ROUND_TRIP_PARSES_PER_PAYLOAD: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_parses_per_payload() {
    Tunable::construct(
        JSON_ROUND_TRIP_PARSES_PER_PAYLOAD.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JsonRoundTrip.parses_per_payload".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"JSON.parse calls for each JSON text".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JSON_ROUND_TRIP_DATA_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_data_chance() {
    Tunable::construct(JSON_ROUND_TRIP_DATA_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JsonRoundTrip.data_chance".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a new value is plain data (objects, arrays, numbers, strings, booleans and null) that JSON can represent".as_ptr(), __size: 121, _of: std::marker::PhantomData });
}

pub static JSON_ROUND_TRIP_MAX_DATA_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_data_depth() {
    Tunable::construct(
        JSON_ROUND_TRIP_MAX_DATA_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JsonRoundTrip.max_data_depth".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"deepest nesting of objects and arrays in plain data".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JSON_ROUND_TRIP_MAX_DATA_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_data_elements() {
    Tunable::construct(
        JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JsonRoundTrip.max_data_elements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most properties or elements of an object or array in plain data (geometric)".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

/// Plain data for JSON.stringify: nested object and array literals with
/// numbers, strings, booleans and null. BigInts and functions are left out,
/// because JSON.stringify rejects or drops them.
pub unsafe fn json_data(cg: *mut CodeGen, depth: i32) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    let nest = depth < Tunable::as_int(JSON_ROUND_TRIP_MAX_DATA_DEPTH.p());
    match Random::index(r, if nest { 7i32 } else { 5i32 } as usize) {
        0 => CodeGen::number(cg),
        1 => CodeGen::string(cg),
        2 => CodeGen::boolean(cg),
        3 => null(t) as *mut Expression,
        4 => CodeGen::integer(cg),
        5 => {
            rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
            let n = Random::small_count(r, Tunable::as_int(JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p()), 0.7);
            for _ in 0..n {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut elements,
                    json_data(cg, depth.wrapping_add(1)),
                );
            }
            array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0) as *mut Expression
        }
        _ => {
            rt::scoped!(VectorNodePtrAllocator, props = VectorNodePtrAllocator::new());
            let n = Random::small_count(r, Tunable::as_int(JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p()), 0.7);
            for _ in 0..n {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut props,
                    prop(t, pool_name(r, n.wrapping_add(1)), json_data(cg, depth.wrapping_add(1))) as *mut Node,
                );
            }
            object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut props)).0) as *mut Expression
        }
    }
}

/// Fuzzilli's JSONFuzzer (ProgramTemplates.swift:496-566). JSON.stringify
/// makes 1-5 JSON texts. Some texts get a one-character change: the character
/// at a fixed fraction of the length is changed with xor. Then guarded
/// JSON.parse calls read random texts. The results are declared, so that the
/// next code can use them.
pub unsafe fn gen_json_round_trip(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let json = GenJsonRoundTripClosure { t: &raw mut t };
    rt::scoped!(VectorStringViewAllocator, texts = VectorStringViewAllocator::new());
    let payloads: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(JSON_ROUND_TRIP_MAX_PAYLOADS.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..payloads {
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::chance(r, Tunable::call(JSON_ROUND_TRIP_VARIABLE_CHANCE.p())) {
            value = CodeGen::variable(cg, JsType::Unknown) as *mut Expression;
        }
        if value.is_null() {
            value = if Random::chance(r, Tunable::call(JSON_ROUND_TRIP_DATA_CHANCE.p())) {
                json_data(cg, 0)
            } else {
                CodeGen::value(cg, JsType::Unknown, 1)
            };
        }
        // A BigInt or a cyclic object makes JSON.stringify throw.
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            CodeGen::declare_guarded(
                t_4.p(),
                cg,
                call_method(
                    t,
                    GenJsonRoundTripClosure::call(&raw const json) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"stringify".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_3 = [value];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression,
                JsType::String,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"json".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            push_all(out, t_4.live());
        }
        VectorStringViewAllocator::push_back_move_move(&raw mut texts, last_declared(ctx));
    }
    // ProgramTemplates.swift:511-554. Fuzzilli calls a helper function. This
    // port changes the text in place: the index is floor(fraction * length).
    for text in rt::each(
        VectorStringViewAllocator::begin(&raw mut texts).__i,
        VectorStringViewAllocator::end(&raw mut texts).__i,
    ) {
        if !Random::chance(r, Tunable::call(JSON_ROUND_TRIP_CHANGE_CHANCE.p())) {
            continue;
        }
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Math".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"floor".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_4.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [binary(
                                            t,
                                            BinaryOp::Mul,
                                            num(t, Random::double(r)) as *mut Expression,
                                            member(
                                                t,
                                                id(t, *text) as *mut Expression,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"length".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ) as *mut Expression,
                                        ) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_4.live()
                        },
                    ) as *mut Expression,
                    JsType::Number,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"i".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        let index = last_declared(ctx);
        let prefix: *mut Expression = {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(t, *text) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"substring".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [num(t, 0.0) as *mut Expression, id(t, index) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        };
        let changed: *mut Expression = {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"String".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"fromCharCode".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_4 = [binary(
                                    t,
                                    BinaryOp::BitXor,
                                    call_method(
                                        t,
                                        id(t, *text) as *mut Expression,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"charCodeAt".as_ptr(),
                                            __size: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_3.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_2 = [id(t, index) as *mut Expression];
                                                        &raw const t_2
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 1,
                                                },
                                            );
                                            t_3.live()
                                        },
                                    ) as *mut Expression,
                                    num(t, Random::range(r, 1, 127) as f64) as *mut Expression,
                                ) as *mut Expression];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        };
        let suffix: *mut Expression = {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(t, *text) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"substring".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [binary(
                                    t,
                                    BinaryOp::Add,
                                    id(t, index) as *mut Expression,
                                    num(t, 1.0) as *mut Expression,
                                ) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        };
        // An undefined text (stringify threw) makes these calls throw.
        {
            rt::temp!(t_2, VectorStatementPtrAllocator);
            CodeGen::declare_guarded(
                t_2.p(),
                cg,
                binary(t, BinaryOp::Add, binary(t, BinaryOp::Add, prefix, changed) as *mut Expression, suffix)
                    as *mut Expression,
                JsType::String,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"json".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            push_all(out, t_2.live());
        }
        *text = last_declared(ctx);
    }
    // ProgramTemplates.swift:556-562.
    let parses = (VectorStringViewAllocator::size(&raw const texts) as i32)
        .wrapping_mul(Tunable::as_int(JSON_ROUND_TRIP_PARSES_PER_PAYLOAD.p()));
    for _ in 0..parses {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            CodeGen::declare_guarded(
                t_4.p(),
                cg,
                call_method(
                    t,
                    GenJsonRoundTripClosure::call(&raw const json) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parse".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(
                                        t,
                                        *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut texts),
                                    ) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            push_all(out, t_4.live());
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJsonRoundTripClosure {
    pub t: *mut *mut Tree,
}

impl GenJsonRoundTripClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Identifier {
        id(
            *(*this).t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"JSON".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )
    }
}

/// Fuzzilli's program templates (V8CommonProfile.swift, ProgramTemplates.swift)
/// as generators with a low weight.
pub unsafe fn template_generators(ret: *mut VectorShapesGenerator) {
    VectorShapesGenerator::construct_from_initializer_list(ret, initializer_list::<ShapesGenerator> { __begin: &[ShapesGenerator { name: c"RegExpPaths".as_ptr(), description: c"regexp with an edge-case lastIndex and Symbol methods, called on the fast path and under %SetForceSlowPath(true)".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_regexp_paths) }, ShapesGenerator { name: c"SerializerRoundTrip".as_ptr(), description: c"d8.serializer.serialize(v), change one byte, d8.serializer.deserialize(buf)".as_ptr(), weight: 0.4, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_serializer_round_trip) }, ShapesGenerator { name: c"FastApiCall".as_ptr(), description: c"function calling a d8.test.FastCAPI method with typed arguments, prepared and optimized".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_fast_api_call) }, ShapesGenerator { name: c"HomomorphicFeedback".as_ptr(), description: c"objects {p: v}.c = v .q = v from a small name pool, f(o) loads o.c, warm-up, optimize, call on all objects".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_homomorphic_feedback) }, ShapesGenerator { name: c"ProtoAssignSeq".as_ptr(), description: c"fresh function or class with a row of g.prototype.a = v stores and a guarded new g() inside a called function".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_proto_assign_seq) }, ShapesGenerator { name: c"MapTransitionFocus".as_ptr(), description: c"objects, makers, constructors and classes over names a-f, loads, stores, defineProperty, then %HeapObjectVerify(o)".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_map_transition_focus) }, ShapesGenerator { name: c"JsonRoundTrip".as_ptr(), description: c"JSON.stringify(v), sometimes one character changed, guarded JSON.parse of the texts".as_ptr(), weight: 0.4, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_json_round_trip) }] as *const [ShapesGenerator; 7] as *const ShapesGenerator, __size: 7 });
}
