// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/template_generators.cc

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::core_::ast_builder::{
    Array, Arrow, ArrowExpr, Assign, Binary, Block, Bool, Call, CallMethod, ClassDecl, ClassField, ClassMethod, Const,
    CountedLoop, ForOf, Function, FunctionDecl, Id, Index, Let, Member, Native, New, Null, Num, Object, Prop, Return,
    Spread, Str, This, Try, Undefined,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, js_type};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    Expression, FunctionDeclaration, Identifier, MemberExpression, Node, ObjectExpression, Statement, assign_op,
    binary_op, method_kind, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, kNoRequirement, kRecursive};
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77, vector_JsType,
    vector_ShapesGenerator, vector_Variable, vector_f64, vector_string_view,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string_view::basic_string_view;

pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn Push(out: *mut __Cr_vector_Statement_ptr_35b77, s: *mut Statement) {
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, s);
}

pub unsafe fn PushAll(out: *mut __Cr_vector_Statement_ptr_35b77, statements: *const __Cr_vector_Statement_ptr_35b77) {
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_3e311(
        out,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(out)),
        __Cr_vector_Statement_ptr_35b77::begin_const(statements),
        __Cr_vector_Statement_ptr_35b77::end_const(statements),
    );
}

/// The name that the last cg.Declare() or cg.DeclareGuarded() registered.
pub unsafe fn LastDeclared(ctx: *const GenContext) -> basic_string_view<i8, char_traits_i8> {
    (*vector_Variable::front_const(&raw const (*ctx).visible)).name
}

/// `try { body } catch (e) {}` with a fresh name for the exception.
pub unsafe fn Guarded(ctx: *mut GenContext, body: *mut __Cr_vector_Statement_ptr_35b77) -> *mut Statement {
    Try(
        T(ctx),
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"e".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::new()).0,
        std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
    ) as *mut Statement
}

/// At least one statement, and at most `max` statements.
pub unsafe fn BodySize(r: *mut Random, max: i32) -> i32 {
    1i32.wrapping_add(Random::SmallCount(r, max.wrapping_sub(1).max(0), 0.5))
}

/// `Symbol.<name>`.
pub unsafe fn WellKnownSymbol(t: *mut Tree, name: basic_string_view<i8, char_traits_i8>) -> *mut Expression {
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
        name,
    ) as *mut Expression
}

/// A name from the first `size` names of a small shared pool, like Fuzzilli's
/// custom property names (JavaScriptEnvironment.swift:307). Objects that use
/// names of one small pool often share maps and transitions.
pub unsafe fn PoolName(r: *mut Random, size: i32) -> basic_string_view<i8, char_traits_i8> {
    let kPoolSize = (size_of::<[basic_string_view<i8, char_traits_i8>; 8]>()
        / size_of::<basic_string_view<i8, char_traits_i8>>()) as i32;
    *(PoolName_kPool.p() as *const basic_string_view<i8, char_traits_i8>)
        .add(Random::Index(r, rt::clamp(size, 1i32, kPoolSize) as usize))
}

pub static PoolName_kPool: rt::Const<[basic_string_view<i8, char_traits_i8>; 8]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"b".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"c".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"d".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"e".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"g".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"h".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
]);

// --- RegExpPaths ------------------------------------------------------------

pub static kRegExpPathsEdgeLastIndexChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpPathsEdgeLastIndexChance() {
    Tunable::ctor(kRegExpPathsEdgeLastIndexChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.RegExpPaths.edge_last_index_chance".as_ptr(), __size_: 45, _of: std::marker::PhantomData }, 0.9, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that lastIndex is an integer from the edge-case list rather than undefined, NaN or a string".as_ptr(), __size_: 103, _of: std::marker::PhantomData });
}

pub static kRegExpPathsTwoByteSubjectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpPathsTwoByteSubjectChance() {
    Tunable::ctor(
        kRegExpPathsTwoByteSubjectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.RegExpPaths.two_byte_subject_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the subject is the fixed two-byte string".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRegExpPathsSpreadMatchAllChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpPathsSpreadMatchAllChance() {
    Tunable::ctor(
        kRegExpPathsSpreadMatchAllChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.RegExpPaths.spread_match_all_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the iterator of Symbol.matchAll is spread into an array".as_ptr(),
            __size_: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRegExpPathsSplitNumericLimitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpPathsSplitNumericLimitChance() {
    Tunable::ctor(
        kRegExpPathsSplitNumericLimitChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.RegExpPaths.split_numeric_limit_chance".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the limit of Symbol.split is undefined or an integer rather than a string"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRegExpPathsMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRegExpPathsMaxStatements() {
    Tunable::ctor(
        kRegExpPathsMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.RegExpPaths.max_statements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements after the regexp call, and in a replacer function".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

/// The replacement argument of Symbol.replace (V8CommonProfile.swift:713-738):
/// a string, a pattern with `$` substitutions or a function.
pub unsafe fn RegExpReplacement(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    match Random::Index(r, 3) {
        0 => return CodeGen::String_(cg),
        1 => {
            return Str(
                t,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[c"X".as_ptr(), c"$1$2$3".as_ptr(), c"$$$&$`$' $1".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                )),
            ) as *mut Expression;
        }
        _ => {}
    }
    match Random::Index(r, 3) {
        0 => {
            return ArrowExpr(
                t,
                &mut rt::scoped(vector_string_view::new()).0,
                Str(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"X".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                false,
            ) as *mut Expression;
        }
        1 => {
            return ArrowExpr(t, &mut rt::scoped(vector_string_view::new()).0, Num(t, 42.0) as *mut Expression, false)
                as *mut Expression;
        }
        _ => {}
    }
    // A replacer with five parameters and a generated body.
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, false, false);
    let _nested = rt::guard(nested);
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    for _ in 0..5i32 {
        vector_string_view::__Cr_push_back_T_780bf(
            &raw mut params,
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::Declare(nested, *vector_string_view::back(&raw mut params), js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut inner, nested, BodySize(r, Tunable::AsInt(kRegExpPathsMaxStatements.p())));
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement,
    );
    Arrow(
        t,
        &mut rt::scoped(vector_string_view::__Cr_new_T_8c437(&raw mut params)).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        false,
    ) as *mut Expression
}

/// One call of a regexp method on `re` (V8CommonProfile.swift:687-773).
pub unsafe fn RegExpMethodCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut re: basic_string_view<i8, char_traits_i8>,
    mut subject: basic_string_view<i8, char_traits_i8>,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let symbol_call = RegExpMethodCall_Lambda { t: &raw mut t, subject: &raw mut subject, re: &raw mut re };
    match Random::Index(r, 7) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(t, re) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"exec".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [Id(t, subject) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        1 => RegExpMethodCall_Lambda::call(
            &raw const symbol_call,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"match".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ),
        2 => {
            let it = RegExpMethodCall_Lambda::call(
                &raw const symbol_call,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"matchAll".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            );
            if Random::Chance(r, Tunable::call(kRegExpPathsSpreadMatchAllChance.p())) {
                return {
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                    Array(t, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [Spread(t, it) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Expression
                };
            }
            it
        }
        3 => {
            let mut t_6 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            RegExpMethodCall_Lambda::call(
                &raw const symbol_call,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"replace".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_6 = [RegExpReplacement(ctx, cg)];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
            )
        }
        4 => RegExpMethodCall_Lambda::call(
            &raw const symbol_call,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"search".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ),
        5 => {
            let limit: *mut Expression = if !Random::Chance(r, Tunable::call(kRegExpPathsSplitNumericLimitChance.p())) {
                Str(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"not a number".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression
            } else if Random::Coin(r) {
                Undefined(t) as *mut Expression
            } else {
                CodeGen::Integer(cg)
            };
            {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                RegExpMethodCall_Lambda::call(
                    &raw const symbol_call,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"split".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_8 = [limit];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_7.live()
                    },
                )
            }
        }
        _ => {
            let mut t_10 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(t, re) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"test".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_9.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_10 = [Id(t, subject) as *mut Expression];
                                &raw const t_10
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_9.live()
                },
            ) as *mut Expression
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMethodCall_Lambda {
    pub t: *mut *mut Tree,
    pub subject: *mut basic_string_view<i8, char_traits_i8>,
    pub re: *mut basic_string_view<i8, char_traits_i8>,
}

impl RegExpMethodCall_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        symbol: basic_string_view<i8, char_traits_i8>,
        args: *mut __Cr_vector_Expression_ptr_1a37f,
    ) -> *mut Expression {
        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
            args,
            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(args)),
            &mut (Id(*(*this).t, *(*this).subject) as *mut Expression),
        );
        Call(
            *(*this).t,
            Index(*(*this).t, Id(*(*this).t, *(*this).re) as *mut Expression, WellKnownSymbol(*(*this).t, symbol))
                as *mut Expression,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
        ) as *mut Expression
    }
}

/// Fuzzilli's V8RegExpFuzzer (V8CommonProfile.swift:644-792). A function makes
/// a regexp, sets an edge-case lastIndex and calls one regexp method in a try
/// block. The program calls the function twice on the fast path. Then it calls
/// the function once more under %SetForceSlowPath(true).
pub unsafe fn GenRegExpPaths(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let fn_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(f_ctx, GenContext);
    GenContext::Nested(f_ctx, ctx, true, false, false, false);
    let _f_ctx = rt::guard(f_ctx);
    let mut f_cg = CodeGen::new(f_ctx);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    let re = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"re".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Const(t, re, CodeGen::RegExp(&raw mut f_cg)) as *mut Statement,
    );
    GenContext::Declare(f_ctx, re, js_type::kRegExp, true);
    // V8CommonProfile.swift:654-675.
    let last_index: *mut Expression = if Random::Chance(r, Tunable::call(kRegExpPathsEdgeLastIndexChance.p())) {
        Num(
            t,
            *(GenRegExpPaths_kLastIndex.p() as *const f64)
                .add(Random::Index(r, size_of::<[f64; 15]>() / size_of::<f64>())),
        ) as *mut Expression
    } else {
        match Random::Index(r, 3) {
            0 => Undefined(t) as *mut Expression,
            1 => Id(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"NaN".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            _ => Str(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Not a Number".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
        }
    };
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        CodeGen::Stmt(
            &raw mut f_cg,
            Assign(
                t,
                Member(
                    t,
                    Id(t, re) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"lastIndex".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                last_index,
                assign_op::kAssign,
            ) as *mut Expression,
        ),
    );
    // V8CommonProfile.swift:646 and :677-683.
    let subject = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"s".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let subject_value: *mut Expression = if Random::Chance(r, Tunable::call(kRegExpPathsTwoByteSubjectChance.p())) {
        Str(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f💩ba☃".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression
    } else {
        CodeGen::Value(&raw mut f_cg, js_type::kString, 1)
    };
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Const(t, subject, subject_value) as *mut Statement,
    );
    GenContext::Declare(f_ctx, subject, js_type::kString, true);
    let result = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"r".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Let(t, result, Null(t) as *mut Expression) as *mut Statement,
    );
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<*mut Statement> {
                __begin_: {
                    t_2 = [CodeGen::Stmt(
                        &raw mut f_cg,
                        Assign(
                            t,
                            Id(t, result) as *mut Expression,
                            RegExpMethodCall(f_ctx, &raw mut f_cg, re, subject),
                            assign_op::kAssign,
                        ) as *mut Expression,
                    )];
                    &raw const t_2
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(&raw mut body, Guarded(ctx, t_1.live()));
    }
    GenContext::Declare(f_ctx, result, js_type::kUnknown, false);
    // V8CommonProfile.swift:778-780.
    {
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(t_3.p(), &raw mut f_cg, f_ctx, BodySize(r, Tunable::AsInt(kRegExpPathsMaxStatements.p())));
        PushAll(&raw mut body, t_3.live());
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Return(t, Id(t, result) as *mut Expression) as *mut Statement,
    );
    Push(
        out,
        FunctionDecl(
            t,
            fn_name,
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
    // V8CommonProfile.swift:783-789. The calls are guarded, so that the slow
    // path is always switched off again.
    for _ in 0..2i32 {
        {
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
            CodeGen::DeclareGuarded(
                t_4.p(),
                cg,
                Call(t, Id(t, fn_name) as *mut Expression, {
                    *t_5.p() = __Cr_vector_Expression_ptr_1a37f::new();
                    t_5.live()
                }) as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            PushAll(out, t_4.live());
        }
    }
    {
        let mut t_7 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SetForceSlowPath".as_ptr(),
                        __size_: 16,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_7 = [Bool(t, true) as *mut Expression];
                                    &raw const t_7
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_6.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    {
        rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
        rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
        CodeGen::DeclareGuarded(
            t_8.p(),
            cg,
            Call(t, Id(t, fn_name) as *mut Expression, {
                *t_9.p() = __Cr_vector_Expression_ptr_1a37f::new();
                t_9.live()
            }) as *mut Expression,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        PushAll(out, t_8.live());
    }
    {
        let mut t_11 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_10, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SetForceSlowPath".as_ptr(),
                        __size_: 16,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_10.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_11 = [Bool(t, false) as *mut Expression];
                                    &raw const t_11
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_10.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static GenRegExpPaths_kLastIndex: rt::Const<[f64; 15]> = rt::Const::new([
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

pub static kSerializerRoundTripVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSerializerRoundTripVariableChance() {
    Tunable::ctor(
        kSerializerRoundTripVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SerializerRoundTrip.variable_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability to serialize a visible variable rather than a new value".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSerializerRoundTripFlipChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSerializerRoundTripFlipChance() {
    Tunable::ctor(
        kSerializerRoundTripFlipChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SerializerRoundTrip.flip_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a change flips one bit rather than replaces the byte".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSerializerRoundTripMaxIndex: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSerializerRoundTripMaxIndex() {
    Tunable::ctor(
        kSerializerRoundTripMaxIndex.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SerializerRoundTrip.max_index".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        99.0,
        0.0,
        4095.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest index of a changed byte".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSerializerRoundTripSmallIndexChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSerializerRoundTripSmallIndexChance() {
    Tunable::ctor(kSerializerRoundTripSmallIndexChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.SerializerRoundTrip.small_index_chance".as_ptr(), __size_: 49, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the index of a changed byte is at most small_index_max, because small values have short encodings".as_ptr(), __size_: 114, _of: std::marker::PhantomData });
}

pub static kSerializerRoundTripSmallIndexMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSerializerRoundTripSmallIndexMax() {
    Tunable::ctor(
        kSerializerRoundTripSmallIndexMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SerializerRoundTrip.small_index_max".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        15.0,
        0.0,
        4095.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest small index of a changed byte".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSerializerRoundTripMaxExtraChanges: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSerializerRoundTripMaxExtraChanges() {
    Tunable::ctor(
        kSerializerRoundTripMaxExtraChanges.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SerializerRoundTrip.max_extra_changes".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"changes of the buffer after the first one (geometric)".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

/// A new value for the serializer: a literal, or an object of a builtin type
/// that the serializer knows.
pub unsafe fn SerializableValue(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    match Random::Index(r, 4) {
        0 => CodeGen::ObjectLiteral(cg, 1),
        1 => CodeGen::ArrayLiteral(cg, 1),
        2 => {
            let type_ = Random::Pick_87::<JsType>(
                r,
                initializer_list::<u8> {
                    __begin_: &[
                        js_type::kMap,
                        js_type::kSet,
                        js_type::kTypedArray,
                        js_type::kArrayBuffer,
                        js_type::kDate,
                        js_type::kRegExp,
                        js_type::kError,
                    ] as *const [JsType; 7] as *const JsType,
                    __size_: 7,
                },
            );
            let e = CodeGen::Construct(cg, type_);
            if !e.is_null() {
                return e;
            }
            CodeGen::Literal(cg, type_)
        }
        _ => CodeGen::Value(cg, js_type::kUnknown, 1),
    }
}

/// Fuzzilli's ValueSerializerFuzzer (V8CommonProfile.swift:606-640).
/// d8.serializer.serialize() writes a value to an ArrayBuffer. The program
/// flips a bit or replaces a byte through a Uint8Array view, and then
/// deserializes the buffer. Both calls can throw, so they are guarded.
pub unsafe fn GenSerializerRoundTrip(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let serializer = GenSerializerRoundTrip_Lambda { t: &raw mut t };
    let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kSerializerRoundTripVariableChance.p())) {
        value = CodeGen::Variable(cg, js_type::kUnknown) as *mut Expression;
    }
    if value.is_null() {
        value = SerializableValue(ctx, cg);
    }
    {
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        CodeGen::DeclareGuarded(
            t_1.p(),
            cg,
            CallMethod(
                t,
                GenSerializerRoundTrip_Lambda::call(&raw const serializer) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"serialize".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_3 = [value];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
            ) as *mut Expression,
            js_type::kArrayBuffer,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"buf".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        PushAll(out, t_1.live());
    }
    let buffer = LastDeclared(ctx);
    // A missing buffer (serialize threw) gives an empty view.
    {
        let mut t_5 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Declare(
                cg,
                New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Uint8Array".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_5 = [Id(t, buffer) as *mut Expression];
                                    &raw const t_5
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
                js_type::kTypedArray,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"u8".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    let view = LastDeclared(ctx);
    // V8CommonProfile.swift:621-633.
    let changes: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kSerializerRoundTripMaxExtraChanges.p()), 0.5));
    for _ in 0..changes {
        let max_index: i32 = if Random::Chance(r, Tunable::call(kSerializerRoundTripSmallIndexChance.p())) {
            Tunable::AsInt(kSerializerRoundTripSmallIndexMax.p())
        } else {
            Tunable::AsInt(kSerializerRoundTripMaxIndex.p())
        };
        let element = Index(
            t,
            Id(t, view) as *mut Expression,
            Num(t, Random::Range(r, 0, max_index as isize) as f64) as *mut Expression,
        ) as *mut Expression;
        if Random::Chance(r, Tunable::call(kSerializerRoundTripFlipChance.p())) {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        element,
                        Num(t, 1i32.wrapping_shl(Random::Index(r, 8) as u32) as f64) as *mut Expression,
                        assign_op::kBitXorAssign,
                    ) as *mut Expression,
                ),
            );
        } else {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(t, element, Num(t, Random::Index(r, 256) as f64) as *mut Expression, assign_op::kAssign)
                        as *mut Expression,
                ),
            );
        }
    }
    {
        let mut t_8 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
        rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
        CodeGen::DeclareGuarded(
            t_6.p(),
            cg,
            CallMethod(
                t,
                GenSerializerRoundTrip_Lambda::call(&raw const serializer) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"deserialize".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_8 = [Id(t, buffer) as *mut Expression];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                },
            ) as *mut Expression,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        PushAll(out, t_6.live());
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenSerializerRoundTrip_Lambda {
    pub t: *mut *mut Tree,
}

impl GenSerializerRoundTrip_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut MemberExpression {
        Member(
            *(*this).t,
            Id(
                *(*this).t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"serializer".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        )
    }
}

// --- FastApiCall ------------------------------------------------------------

pub static kFastApiCallNoParamsChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallNoParamsChance() {
    Tunable::ctor(
        kFastApiCallNoParamsChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.no_params_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the calling function has no parameters".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFastApiCallMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallMaxParams() {
    Tunable::ctor(
        kFastApiCallMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.max_params".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the calling function".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFastApiCallParamArgumentChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallParamArgumentChance() {
    Tunable::ctor(
        kFastApiCallParamArgumentChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.param_argument_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an argument of the API call is a parameter of the calling function".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFastApiCallEdgeValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallEdgeValueChance() {
    Tunable::ctor(
        kFastApiCallEdgeValueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.edge_value_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a numeric argument is an edge value of the C integer and float types".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFastApiCallMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallMaxStatements() {
    Tunable::ctor(
        kFastApiCallMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.max_statements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the calling function before the API call".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFastApiCallGuardCallsChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallGuardCallsChance() {
    Tunable::ctor(
        kFastApiCallGuardCallsChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.guard_calls_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the calls of the calling function are guarded".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFastApiCallTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFastApiCallTurbofanChance() {
    Tunable::ctor(
        kFastApiCallTurbofanChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FastApiCall.turbofan_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall".as_ptr(),
            __size_: 80,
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

pub static kFastApiMethods: rt::Const<[FastApiMethod; 42]> = rt::Const::new([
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
pub unsafe fn FastApiNumber(cg: *mut CodeGen, kind: i8) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    if !Random::Chance(r, Tunable::call(kFastApiCallEdgeValueChance.p())) {
        if kind as u8 == b'f' || kind as u8 == b'd' {
            return CodeGen::Value(cg, js_type::kNumber, 1);
        }
        return CodeGen::Integer(cg);
    }
    Num(t, *(FastApiNumber_kEdges.p() as *const f64).add(Random::Index(r, size_of::<[f64; 20]>() / size_of::<f64>())))
        as *mut Expression
}

pub static FastApiNumber_kEdges: rt::Const<[f64; 20]> = rt::Const::new([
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
pub unsafe fn FastApiArgument(
    cg: *mut CodeGen,
    kind: i8,
    method: *const FastApiMethod,
    api: basic_string_view<i8, char_traits_i8>,
) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    let small_numbers = FastApiArgument_Lambda { r, cg };
    match kind as u8 {
        b'b' => CodeGen::Boolean(cg),
        b'n' => CodeGen::BigInt(cg),
        b's' => CodeGen::Value(cg, js_type::kString, 1),
        b'U' => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            New(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Uint8Array".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [Num(t, Random::Range(r, 0, 64) as f64) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        b'A' => {
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            FastApiArgument_Lambda::call(t_3.p(), &raw const small_numbers);
            Array(t, t_3.live()) as *mut Expression
        }
        b'T' => {
            let mut elements = __Cr_vector_Expression_ptr_1a37f::new();
            let _elements = rt::guard(&raw mut elements);
            let big = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*method).typed_array)
                .__Cr_find_i8_ptr_usize_const_47807(c"Big".as_ptr(), 0)
                == 0;
            let n = Random::SmallCount(r, Tunable::AsInt(kFastApiCallMaxParams.p()).wrapping_mul(2), 0.5);
            for _ in 0..n {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut elements,
                    if big { CodeGen::BigInt(cg) } else { FastApiNumber(cg, b'd' as i8) },
                );
            }
            {
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                New(
                    t,
                    Id(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*method).typed_array))
                        as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    *t_5.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements);
                                    t_6 = [Array(t, t_5.live()) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression
            }
        }
        b'p' => {
            if Random::Coin(r) {
                CallMethod(
                    t,
                    Id(t, api) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"get_pointer".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression
            } else {
                Null(t) as *mut Expression
            }
        }
        b'x' => CodeGen::Value(cg, js_type::kUnknown, 1),
        _ => FastApiNumber(cg, kind),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiArgument_Lambda {
    pub r: *mut Random,
    pub cg: *mut CodeGen,
}

impl FastApiArgument_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut __Cr_vector_Expression_ptr_1a37f, this: *const Self) {
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _elements = rt::guard(ret);
        let n = Random::SmallCount((*this).r, Tunable::AsInt(kFastApiCallMaxParams.p()).wrapping_mul(2), 0.5);
        for _ in 0..n {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, FastApiNumber((*this).cg, b'd' as i8));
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
pub unsafe fn GenFastApiCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    Push(
        out,
        CodeGen::Declare(
            cg,
            New(
                t,
                Member(
                    t,
                    Member(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"d8".as_ptr(),
                                __size_: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"test".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"FastCAPI".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression,
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"api".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ),
    );
    let api = LastDeclared(ctx);
    let mut fn_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(f_ctx, GenContext);
    GenContext::Nested(f_ctx, ctx, true, false, false, false);
    let _f_ctx = rt::guard(f_ctx);
    let param_count: i32 = if Random::Chance(r, Tunable::call(kFastApiCallNoParamsChance.p())) {
        0
    } else {
        Random::Range(r, 1, Tunable::AsInt(kFastApiCallMaxParams.p()) as isize) as i32
    };
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    for _ in 0..param_count {
        vector_string_view::__Cr_push_back_T_780bf(
            &raw mut params,
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::Declare(f_ctx, *vector_string_view::back(&raw mut params), js_type::kUnknown, false);
    }
    let mut f_cg = CodeGen::new(f_ctx);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut f_cg, f_ctx, BodySize(r, Tunable::AsInt(kFastApiCallMaxStatements.p())));
    let _body = rt::guard(body);
    // The API call. A setter of the fast attribute has no result.
    let kMethods: usize = size_of::<[FastApiMethod; 42]>() / size_of::<FastApiMethod>();
    let result = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"r".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Let(t, result, std::ptr::null_mut::<Expression>()) as *mut Statement,
    );
    let pick = Random::Index(r, size_of::<[FastApiMethod; 42]>() / size_of::<FastApiMethod>() + 1);
    let call: *mut Expression = if pick == kMethods {
        let attribute = Member(
            t,
            Id(t, api) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fast_attribute".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        if Random::Coin(r) {
            attribute
        } else {
            Assign(t, attribute, FastApiNumber(&raw mut f_cg, b'i' as i8), assign_op::kAssign) as *mut Expression
        }
    } else {
        let method = (kFastApiMethods.p() as *const FastApiMethod).add(pick);
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        let mut k = (*method).args;
        while *k != 0 {
            if !vector_string_view::empty(&raw const params)
                && Random::Chance(r, Tunable::call(kFastApiCallParamArgumentChance.p()))
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut args,
                    Id(t, *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut params))
                        as *mut Expression,
                );
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut args,
                    FastApiArgument(&raw mut f_cg, *k, method, api),
                );
            }
            k = k.add(1);
        }
        CallMethod(
            t,
            Id(t, api) as *mut Expression,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*method).name),
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
        ) as *mut Expression
    };
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<*mut Statement> {
                __begin_: {
                    t_2 = [CodeGen::Stmt(
                        &raw mut f_cg,
                        Assign(t, Id(t, result) as *mut Expression, call, assign_op::kAssign) as *mut Expression,
                    )];
                    &raw const t_2
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(body, Guarded(ctx, t_1.live()));
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, Id(t, result) as *mut Expression) as *mut Statement,
    );
    let fn_: *mut FunctionDeclaration = {
        rt::temp!(t_3, vector_string_view);
        rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
        FunctionDecl(
            t,
            fn_name,
            {
                vector_string_view::__Cr_ctor_T_b7b0f(t_3.p(), &raw const params);
                t_3.live()
            },
            {
                *t_4.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                t_4.live()
            },
            false,
            false,
        )
    };
    Push(out, fn_ as *mut Statement);
    GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
    // The same arguments for each call (V8CommonProfile.swift:1204-1215).
    let mut arg_names = vector_string_view::new();
    let _arg_names = rt::guard(&raw mut arg_names);
    let arg_count = Random::Range(r, 0, param_count.wrapping_add(1) as isize) as i32;
    for _ in 0..arg_count {
        Push(
            out,
            CodeGen::Declare(
                cg,
                FastApiNumber(
                    cg,
                    Random::Pick_87::<i8>(
                        r,
                        initializer_list::<i8> {
                            __begin_: &[b'i' as i8, b'd' as i8] as *const [i8; 2] as *const i8,
                            __size_: 2,
                        },
                    ),
                ),
                js_type::kNumber,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"x".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        vector_string_view::__Cr_push_back_T_780bf(&raw mut arg_names, LastDeclared(ctx));
    }
    let guard_calls = Random::Chance(r, Tunable::call(kFastApiCallGuardCallsChance.p()));
    let call_fn = GenFastApiCall_Lambda {
        arg_names: &raw mut arg_names,
        t: &raw mut t,
        cg,
        fn_name: &raw mut fn_name,
        out: &raw mut out,
        guard_calls: &raw const guard_calls,
        ctx,
    };
    GenFastApiCall_Lambda::call(&raw const call_fn);
    {
        let mut t_6 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"PrepareFunctionForOptimization".as_ptr(),
                        __size_: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_6 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenFastApiCall_Lambda::call(&raw const call_fn);
    GenFastApiCall_Lambda::call(&raw const call_fn);
    {
        let mut t_8 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    if Random::Chance(r, Tunable::call(kFastApiCallTurbofanChance.p())) {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"OptimizeFunctionOnNextCall".as_ptr(),
                            __size_: 26,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"OptimizeMaglevOnNextCall".as_ptr(),
                            __size_: 24,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_8 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_7.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenFastApiCall_Lambda::call(&raw const call_fn);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenFastApiCall_Lambda {
    pub arg_names: *mut vector_string_view,
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub fn_name: *mut basic_string_view<i8, char_traits_i8>,
    pub out: *mut *mut __Cr_vector_Statement_ptr_35b77,
    pub guard_calls: *const bool,
    pub ctx: *mut GenContext,
}

impl GenFastApiCall_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        for a in rt::values(
            vector_string_view::begin((*this).arg_names).__i_,
            vector_string_view::end((*this).arg_names).__i_,
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                Id(*(*this).t, a) as *mut Expression,
            );
        }
        let s = CodeGen::Stmt(
            (*this).cg,
            Call(
                *(*this).t,
                Id(*(*this).t, *(*this).fn_name) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression,
        );
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            Push(
                *(*this).out,
                if *(*this).guard_calls {
                    Guarded((*this).ctx, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_2 = [s];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    })
                } else {
                    s
                },
            );
        }
    }
}

// --- HomomorphicFeedback ----------------------------------------------------

pub static kHomomorphicFeedbackMinObjects: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackMinObjects() {
    Tunable::ctor(
        kHomomorphicFeedbackMinObjects.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.min_objects".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        5.0,
        2.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest objects".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHomomorphicFeedbackMaxObjects: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackMaxObjects() {
    Tunable::ctor(
        kHomomorphicFeedbackMaxObjects.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.max_objects".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        8.0,
        2.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most objects".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHomomorphicFeedbackWarmupObjects: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackWarmupObjects() {
    Tunable::ctor(
        kHomomorphicFeedbackWarmupObjects.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.warmup_objects".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"objects passed to the consumer before the optimization request".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHomomorphicFeedbackPoolSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackPoolSize() {
    Tunable::ctor(
        kHomomorphicFeedbackPoolSize.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.pool_size".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"property names in the shared pool".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHomomorphicFeedbackLoadChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackLoadChance() {
    Tunable::ctor(
        kHomomorphicFeedbackLoadChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.load_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the consumer loads the common property first".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHomomorphicFeedbackMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackMaxStatements() {
    Tunable::ctor(
        kHomomorphicFeedbackMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.max_statements".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the consumer".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHomomorphicFeedbackGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHomomorphicFeedbackGuardChance() {
    Tunable::ctor(
        kHomomorphicFeedbackGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HomomorphicFeedback.guard_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the calls in the loops are guarded".as_ptr(),
            __size_: 51,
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
pub unsafe fn GenHomomorphicFeedback(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let pool = Tunable::AsInt(kHomomorphicFeedbackPoolSize.p());
    let min_objects = Tunable::AsInt(kHomomorphicFeedbackMinObjects.p());
    let total = Random::Range(
        r,
        min_objects as isize,
        min_objects.max(Tunable::AsInt(kHomomorphicFeedbackMaxObjects.p())) as isize,
    ) as i32;
    let common = PoolName(r, pool);
    let mut objects = vector_string_view::new();
    let _objects = rt::guard(&raw mut objects);
    for _ in 0..total {
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    Object(t, {
                        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Node> {
                                __begin_: {
                                    t_2 = [Prop(t, PoolName(r, pool), CodeGen::Value(cg, js_type::kUnknown, 1))
                                        as *mut Node];
                                    &raw const t_2
                                } as *const *mut Node,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    }) as *mut Expression,
                    js_type::kObject,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"o".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        vector_string_view::__Cr_push_back_T_780bf(&raw mut objects, LastDeclared(ctx));
    }
    for pass in 0..2i32 {
        for o in
            rt::values(vector_string_view::begin(&raw mut objects).__i_, vector_string_view::end(&raw mut objects).__i_)
        {
            let name: basic_string_view<i8, char_traits_i8> = if pass == 0 { common } else { PoolName(r, pool) };
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Member(t, Id(t, o) as *mut Expression, name) as *mut Expression,
                        CodeGen::Value(cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
    }
    // V8CommonProfile.swift:819-828.
    let mut fn_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let param = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"o".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(f_ctx, GenContext);
    GenContext::Nested(f_ctx, ctx, true, false, false, false);
    let _f_ctx = rt::guard(f_ctx);
    GenContext::Declare(f_ctx, param, js_type::kObject, false);
    let mut f_cg = CodeGen::new(f_ctx);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    if Random::Chance(r, Tunable::call(kHomomorphicFeedbackLoadChance.p())) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            CodeGen::Declare(
                &raw mut f_cg,
                Member(t, Id(t, param) as *mut Expression, common) as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    {
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            t_3.p(),
            &raw mut f_cg,
            f_ctx,
            BodySize(r, Tunable::AsInt(kHomomorphicFeedbackMaxStatements.p())),
        );
        PushAll(&raw mut body, t_3.live());
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Return(t, CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1)) as *mut Statement,
    );
    {
        let mut t_5 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_4, vector_string_view);
        rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
        Push(
            out,
            FunctionDecl(
                t,
                fn_name,
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_4.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_5 = [param];
                                &raw const t_5
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_6.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
                    t_6.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
    // V8CommonProfile.swift:830-848.
    let guard = Random::Chance(r, Tunable::call(kHomomorphicFeedbackGuardChance.p()));
    let loop_ = GenHomomorphicFeedback_Lambda {
        t: &raw mut t,
        objects: &raw mut objects,
        ctx,
        cg,
        fn_name: &raw mut fn_name,
        out: &raw mut out,
        guard: &raw const guard,
    };
    {
        let mut t_8 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"PrepareFunctionForOptimization".as_ptr(),
                        __size_: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_8 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_7.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenHomomorphicFeedback_Lambda::call(
        &raw const loop_,
        total.min(Tunable::AsInt(kHomomorphicFeedbackWarmupObjects.p())),
    );
    {
        let mut t_10 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"OptimizeFunctionOnNextCall".as_ptr(),
                        __size_: 26,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_9.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_10 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_10
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_9.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenHomomorphicFeedback_Lambda::call(&raw const loop_, total);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenHomomorphicFeedback_Lambda {
    pub t: *mut *mut Tree,
    pub objects: *mut vector_string_view,
    pub ctx: *mut GenContext,
    pub cg: *mut CodeGen,
    pub fn_name: *mut basic_string_view<i8, char_traits_i8>,
    pub out: *mut *mut __Cr_vector_Statement_ptr_35b77,
    pub guard: *const bool,
}

impl GenHomomorphicFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, count: i32) {
        let mut elements = __Cr_vector_Expression_ptr_1a37f::new();
        let _elements = rt::guard(&raw mut elements);
        for i in 0..count {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut elements,
                Id(*(*this).t, *vector_string_view::op_index((*this).objects, i as usize)) as *mut Expression,
            );
        }
        let x = Builder::FreshName(
            (*(*this).ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let call: *mut Statement = {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CodeGen::Stmt(
                (*this).cg,
                Call(*(*this).t, Id(*(*this).t, *(*this).fn_name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [Id(*(*this).t, x) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Expression,
            )
        };
        {
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            let mut t_6 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
            let mut t_7 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            Push(
                *(*this).out,
                ForOf(
                    *(*this).t,
                    variable_kind::kConst,
                    x,
                    Array(*(*this).t, {
                        *t_5.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements);
                        t_5.live()
                    }) as *mut Expression,
                    Block(*(*this).t, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_7 = [if *(*this).guard {
                                        Guarded((*this).ctx, {
                                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                                t_4.p(),
                                                initializer_list::<*mut Statement> {
                                                    __begin_: {
                                                        t_6 = [call];
                                                        &raw const t_6
                                                    }
                                                        as *const *mut Statement,
                                                    __size_: 1,
                                                },
                                            );
                                            t_4.live()
                                        })
                                    } else {
                                        call
                                    }];
                                    &raw const t_7
                                } as *const *mut Statement,
                                __size_: 1,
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

pub static kProtoAssignSeqMinStores: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProtoAssignSeqMinStores() {
    Tunable::ctor(
        kProtoAssignSeqMinStores.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProtoAssignSeq.min_stores".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest stores to the prototype in a row".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProtoAssignSeqMaxStores: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProtoAssignSeqMaxStores() {
    Tunable::ctor(
        kProtoAssignSeqMaxStores.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProtoAssignSeq.max_stores".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most stores to the prototype in a row".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProtoAssignSeqPoolSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProtoAssignSeqPoolSize() {
    Tunable::ctor(
        kProtoAssignSeqPoolSize.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProtoAssignSeq.pool_size".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"property names in the shared pool".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProtoAssignSeqMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProtoAssignSeqMaxParams() {
    Tunable::ctor(
        kProtoAssignSeqMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProtoAssignSeq.max_params".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the containing function and of the function that gets the prototype stores"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProtoAssignSeqMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProtoAssignSeqMaxStatements() {
    Tunable::ctor(
        kProtoAssignSeqMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProtoAssignSeq.max_statements".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in each body of the template".as_ptr(),
            __size_: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProtoAssignSeqSuperClassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProtoAssignSeqSuperClassChance() {
    Tunable::ctor(
        kProtoAssignSeqSuperClassChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProtoAssignSeq.super_class_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a class extends a visible class or a builtin constructor".as_ptr(),
            __size_: 73,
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
pub unsafe fn GenProtoAssignSeq(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let pool = Tunable::AsInt(kProtoAssignSeqPoolSize.p());
    let max_statements = Tunable::AsInt(kProtoAssignSeqMaxStatements.p());
    let outer_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(o_ctx, GenContext);
    GenContext::Nested(o_ctx, ctx, true, false, false, false);
    let _o_ctx = rt::guard(o_ctx);
    rt::local!(outer_params, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        outer_params,
        cg,
        o_ctx,
        Random::Range(r, 0, Tunable::AsInt(kProtoAssignSeqMaxParams.p()) as isize) as i32,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        std::ptr::null_mut::<vector_string_view>(),
        std::ptr::null_mut::<vector_JsType>(),
    );
    let _outer_params = rt::guard(outer_params);
    let mut o_cg = CodeGen::new(o_ctx);
    let mut outer = __Cr_vector_Statement_ptr_35b77::new();
    let _outer = rt::guard(&raw mut outer);
    // V8CommonProfile.swift:1225-1241.
    let fn_ = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"g".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let kind = Random::Index(r, 6);
    if kind == 5 {
        let mut super_class: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::Chance(r, Tunable::call(kProtoAssignSeqSuperClassChance.p())) {
            super_class = CodeGen::Variable(&raw mut o_cg, js_type::kClass) as *mut Expression;
            if super_class.is_null() {
                super_class = Id(
                    t,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[
                                c"Object".as_ptr(),
                                c"Array".as_ptr(),
                                c"Error".as_ptr(),
                                c"Map".as_ptr(),
                                c"Promise".as_ptr(),
                                c"Uint8Array".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size_: 6,
                        },
                    )),
                ) as *mut Expression;
            }
        }
        let mut members = __Cr_vector_Node_ptr_bfb49::new();
        let _members = rt::guard(&raw mut members);
        let fields = Random::SmallCount(r, max_statements, 0.5);
        for _ in 0..fields {
            rt::local!(f_ctx, GenContext);
            GenContext::Nested(f_ctx, o_ctx, true, true, false, false);
            let _f_ctx = rt::guard(f_ctx);
            (*f_ctx).syntax.strict = true;
            (*f_ctx).syntax.in_class_field = true;
            (*f_ctx).syntax.has_arguments = false;
            (*f_ctx).syntax.in_method = true;
            let mut f_cg = CodeGen::new(f_ctx);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassField(t, PoolName(r, pool), CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1), false)
                    as *mut Node,
            );
        }
        if Random::Coin(r) {
            rt::local!(m_ctx, GenContext);
            GenContext::Nested(m_ctx, o_ctx, true, false, false, false);
            let _m_ctx = rt::guard(m_ctx);
            (*m_ctx).syntax.strict = true;
            (*m_ctx).syntax.in_method = true;
            (*m_ctx).syntax.has_super_class = !super_class.is_null();
            let mut m_cg = CodeGen::new(m_ctx);
            rt::local!(m_body, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(m_body, &raw mut m_cg, m_ctx, BodySize(r, max_statements));
            let _m_body = rt::guard(m_body);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                m_body,
                Return(t, CodeGen::Value(&raw mut m_cg, js_type::kUnknown, 1)) as *mut Statement,
            );
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassMethod(
                    t,
                    PoolName(r, pool),
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(m_body)).0,
                        false,
                        false,
                    ),
                    method_kind::kMethod,
                    false,
                ) as *mut Node,
            );
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut outer,
            ClassDecl(
                t,
                fn_,
                super_class,
                &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut members)).0,
            ) as *mut Statement,
        );
        GenContext::Declare(o_ctx, fn_, js_type::kClass, true);
    } else {
        let is_arrow = kind == 1;
        let is_generator = kind == 2;
        let is_async = kind == 3;
        rt::local!(g_ctx, GenContext);
        GenContext::Nested(g_ctx, o_ctx, true, is_arrow, is_async, is_generator);
        let _g_ctx = rt::guard(g_ctx);
        rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
        CodeGen::Parameters(
            params,
            &raw mut o_cg,
            g_ctx,
            Random::Range(r, 0, Tunable::AsInt(kProtoAssignSeqMaxParams.p()) as isize) as i32,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            std::ptr::null_mut::<vector_string_view>(),
            std::ptr::null_mut::<vector_JsType>(),
        );
        let _params = rt::guard(params);
        let mut g_cg = CodeGen::new(g_ctx);
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
        if kind == 4 {
            // A constructor stores to `this` (V8CommonProfile.swift:1235).
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(
                    &raw mut g_cg,
                    Assign(
                        t,
                        Member(t, This(t) as *mut Expression, PoolName(r, pool)) as *mut Expression,
                        CodeGen::Value(&raw mut g_cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
        {
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(t_1.p(), &raw mut g_cg, g_ctx, BodySize(r, max_statements));
            PushAll(&raw mut body, t_1.live());
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            Return(t, CodeGen::Value(&raw mut g_cg, js_type::kUnknown, 1)) as *mut Statement,
        );
        if is_arrow {
            let arrow = Arrow(
                t,
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                false,
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
                &raw mut (*arrow).base_FunctionData.params,
                params,
            );
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut outer,
                Const(t, fn_, arrow as *mut Expression) as *mut Statement,
            );
            GenContext::Declare(o_ctx, fn_, js_type::kFunction, true);
        } else {
            let decl = FunctionDecl(
                t,
                fn_,
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                is_async,
                is_generator,
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*decl).base_FunctionData.params, params);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(&raw mut outer, decl as *mut Statement);
            GenContext::Declare(o_ctx, fn_, if kind == 4 { js_type::kClass } else { js_type::kFunction }, false);
        }
    }
    // V8CommonProfile.swift:1242-1253. Arrows and async functions have no
    // prototype, so the stores then go to a new object.
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut outer,
        CodeGen::Declare(
            &raw mut o_cg,
            Member(
                t,
                Id(t, fn_) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"prototype".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"proto".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ),
    );
    if kind == 1 || kind == 3 {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut outer,
            CodeGen::Stmt(
                &raw mut o_cg,
                Assign(
                    t,
                    Member(
                        t,
                        Id(t, fn_) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"prototype".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    Object(t, &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::new()).0) as *mut Expression,
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    }
    {
        rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(t_2.p(), &raw mut o_cg, o_ctx, Random::SmallCount(r, max_statements, 0.5));
        PushAll(&raw mut outer, t_2.live());
    }
    let min_stores = Tunable::AsInt(kProtoAssignSeqMinStores.p());
    let stores =
        Random::Range(r, min_stores as isize, min_stores.max(Tunable::AsInt(kProtoAssignSeqMaxStores.p())) as isize)
            as i32;
    for _ in 0..stores {
        let type_ = Random::Pick_87::<JsType>(
            r,
            initializer_list::<u8> {
                __begin_: &[js_type::kNumber, js_type::kString, js_type::kBoolean, js_type::kBigInt, js_type::kNullish]
                    as *const [JsType; 5] as *const JsType,
                __size_: 5,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut outer,
            CodeGen::Stmt(
                &raw mut o_cg,
                Assign(
                    t,
                    Member(
                        t,
                        Member(
                            t,
                            Id(t, fn_) as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"prototype".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        PoolName(r, pool),
                    ) as *mut Expression,
                    CodeGen::Value(&raw mut o_cg, type_, 1),
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    }
    // V8CommonProfile.swift:1254-1261.
    {
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(t_3.p(), &raw mut o_cg, o_ctx, Random::SmallCount(r, max_statements, 0.5));
        PushAll(&raw mut outer, t_3.live());
    }
    {
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
        CodeGen::DeclareGuarded(
            t_4.p(),
            &raw mut o_cg,
            New(t, Id(t, fn_) as *mut Expression, {
                CodeGen::Arguments_i32(t_5.p(), &raw mut o_cg, 0, 2);
                t_5.live()
            }) as *mut Expression,
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        PushAll(&raw mut outer, t_4.live());
    }
    {
        rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(t_6.p(), &raw mut o_cg, o_ctx, Random::SmallCount(r, max_statements, 0.5));
        PushAll(&raw mut outer, t_6.live());
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut outer,
        Return(t, CodeGen::Value(&raw mut o_cg, js_type::kUnknown, 1)) as *mut Statement,
    );
    let decl = FunctionDecl(
        t,
        outer_name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut outer)).0,
        false,
        false,
    );
    let outer_arity = __Cr_vector_Expression_ptr_1a37f::size(outer_params);
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*decl).base_FunctionData.params, outer_params);
    Push(out, decl as *mut Statement);
    GenContext::Declare(ctx, outer_name, js_type::kFunction, false);
    // V8CommonProfile.swift:1263-1264.
    {
        rt::temp!(t_7, __Cr_vector_Statement_ptr_35b77);
        CodeGen::DeclareGuarded(
            t_7.p(),
            cg,
            CodeGen::CallWithArguments(cg, Id(t, outer_name) as *mut Expression, outer_arity as i32) as *mut Expression,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        PushAll(out, t_7.live());
    }
    true
}

// --- MapTransitionFocus -----------------------------------------------------

pub static kMapTransitionFocusMinSteps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusMinSteps() {
    Tunable::ctor(
        kMapTransitionFocusMinSteps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.min_steps".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest focused steps in the block".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusMaxSteps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusMaxSteps() {
    Tunable::ctor(
        kMapTransitionFocusMaxSteps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.max_steps".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most focused steps in the block".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusPoolSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusPoolSize() {
    Tunable::ctor(
        kMapTransitionFocusPoolSize.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.pool_size".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"property names in the shared pool".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusMaxExtraProps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusMaxExtraProps() {
    Tunable::ctor(
        kMapTransitionFocusMaxExtraProps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.max_extra_props".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"properties of a new object after the first one".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusMaxStores: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusMaxStores() {
    Tunable::ctor(
        kMapTransitionFocusMaxStores.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.max_stores".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most stores in one store step".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusMakerCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusMakerCalls() {
    Tunable::ctor(
        kMapTransitionFocusMakerCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.maker_calls".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"objects made by each object maker, constructor or class".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusLoopCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusLoopCount() {
    Tunable::ctor(
        kMapTransitionFocusLoopCount.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.loop_count".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e04,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"iterations of the loop that calls a function with objects".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMapTransitionFocusMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapTransitionFocusMaxStatements() {
    Tunable::ctor(
        kMapTransitionFocusMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapTransitionFocus.max_statements".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in a function of the block".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

/// The weights of Fuzzilli's focused generators (V8CommonProfile.swift:575-588),
/// in the order of the cases in MapTransitionFocus. The last step merges the
/// function definition and the function call generators.
pub static kMapTransitionStepWeights: rt::Const<[f64; 9]> =
    rt::Const::new([2.0, 1.0, 1.0, 1.0, 1.0, 1e01, 1e01, 5.0, 4.0]);

/// Fuzzilli's MapTransitionFuzzer (V8CommonProfile.swift:415-604). A block of
/// focused steps works on a few objects and a small shared name pool. The steps
/// make literals, makers, constructors and classes, and load, store or
/// configure properties. Then %HeapObjectVerify checks each object of the block.
pub unsafe fn GenMapTransitionFocus(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let pool = Tunable::AsInt(kMapTransitionFocusPoolSize.p());
    let max_statements = Tunable::AsInt(kMapTransitionFocusMaxStatements.p());
    let mut objects = vector_string_view::new();
    let _objects = rt::guard(&raw mut objects);
    // Property names "a" and up to max_extra_props names more, without
    // duplicates (V8CommonProfile.swift:430-446).
    let mut names = GenMapTransitionFocus_Lambda_897 { r, pool: &raw const pool };
    // A literal of `names` with values that `vcg` makes.
    let mut literal = GenMapTransitionFocus_Lambda_910 { names: &raw mut names, t: &raw mut t };
    let mut some_object = GenMapTransitionFocus_Lambda_917 { objects: &raw mut objects, t: &raw mut t, r };
    // `count` objects from `new C()` or `maker()`.
    let make_objects =
        GenMapTransitionFocus_Lambda_924 { t: &raw mut t, cg, out: &raw mut out, objects: &raw mut objects, ctx };
    let min_steps = Tunable::AsInt(kMapTransitionFocusMinSteps.p());
    let steps =
        Random::Range(r, min_steps as isize, min_steps.max(Tunable::AsInt(kMapTransitionFocusMaxSteps.p())) as isize)
            as i32;
    rt::local!(weights, vector_f64);
    vector_f64::__Cr_ctor_T_T_211_ffbdf(
        weights,
        __Cr_begin_T_23_2e67b::<f64, 9>(kMapTransitionStepWeights.p()),
        __Cr_end_T_28_45b61::<f64, 9>(kMapTransitionStepWeights.p()),
    );
    let _weights = rt::guard(weights);
    for _ in 0..steps {
        let mut kind = Random::Weighted(r, weights);
        // Loads, stores and defineProperty need an object of the block.
        if vector_string_view::empty(&raw const objects) && kind >= 5 && kind <= 7 {
            kind = 1;
        }
        match kind {
            0 => {
                // A primitive value (V8CommonProfile.swift:449-463).
                let type_ = Random::Pick_87::<JsType>(
                    r,
                    initializer_list::<u8> {
                        __begin_: &[js_type::kNumber, js_type::kNumber, js_type::kString] as *const [JsType; 3]
                            as *const JsType,
                        __size_: 3,
                    },
                );
                Push(
                    out,
                    CodeGen::Declare(
                        cg,
                        if type_ == js_type::kString { CodeGen::String_(cg) } else { CodeGen::Number(cg) },
                        type_,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"v".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
            1 => {
                // An object literal (:464-471).
                Push(
                    out,
                    CodeGen::Declare(
                        cg,
                        GenMapTransitionFocus_Lambda_910::call(&raw const literal, cg) as *mut Expression,
                        js_type::kObject,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"o".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                vector_string_view::__Cr_push_back_T_780bf(&raw mut objects, LastDeclared(ctx));
            }
            2 => {
                // An object maker called several times (:472-483).
                let fn_ = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mk".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                );
                rt::local!(f_ctx, GenContext);
                GenContext::Nested(f_ctx, ctx, true, false, false, false);
                let _f_ctx = rt::guard(f_ctx);
                rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
                CodeGen::Parameters(
                    params,
                    cg,
                    f_ctx,
                    Random::Index(r, 3) as i32,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"a".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    std::ptr::null_mut::<vector_string_view>(),
                    std::ptr::null_mut::<vector_JsType>(),
                );
                let _params = rt::guard(params);
                let arity = __Cr_vector_Expression_ptr_1a37f::size(params) as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                let decl: *mut FunctionDeclaration = {
                    rt::temp!(t_2, vector_string_view);
                    let mut t_3 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                    FunctionDecl(
                        t,
                        fn_,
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
                                            t,
                                            GenMapTransitionFocus_Lambda_910::call(&raw const literal, &raw mut f_cg)
                                                as *mut Expression,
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
                    &raw mut (*decl).base_FunctionData.params,
                    params,
                );
                Push(out, decl as *mut Statement);
                GenContext::Declare(ctx, fn_, js_type::kFunction, false);
                GenMapTransitionFocus_Lambda_924::call(&raw const make_objects, fn_, false, arity);
            }
            3 => {
                // A constructor function that stores to `this` (:484-496).
                let fn_ = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"C".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                rt::local!(f_ctx, GenContext);
                GenContext::Nested(f_ctx, ctx, true, false, false, false);
                let _f_ctx_2 = rt::guard(f_ctx);
                rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
                CodeGen::Parameters(
                    params,
                    cg,
                    f_ctx,
                    Random::Index(r, 3) as i32,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"a".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    std::ptr::null_mut::<vector_string_view>(),
                    std::ptr::null_mut::<vector_JsType>(),
                );
                let _params_2 = rt::guard(params);
                let arity = __Cr_vector_Expression_ptr_1a37f::size(params) as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                let mut body = __Cr_vector_Statement_ptr_35b77::new();
                let _body = rt::guard(&raw mut body);
                {
                    let mut range_1 = rt::room!(vector_string_view);
                    GenMapTransitionFocus_Lambda_897::call(&raw mut range_1, &raw const names);
                    let _range_1 = rt::guard(&raw mut range_1);
                    for name in rt::values(
                        vector_string_view::begin(&raw mut range_1).__i_,
                        vector_string_view::end(&raw mut range_1).__i_,
                    ) {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            &raw mut body,
                            CodeGen::Stmt(
                                &raw mut f_cg,
                                Assign(
                                    t,
                                    Member(t, This(t) as *mut Expression, name) as *mut Expression,
                                    CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1),
                                    assign_op::kAssign,
                                ) as *mut Expression,
                            ),
                        );
                    }
                }
                let decl = FunctionDecl(
                    t,
                    fn_,
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                    false,
                    false,
                );
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
                    &raw mut (*decl).base_FunctionData.params,
                    params,
                );
                Push(out, decl as *mut Statement);
                GenContext::Declare(ctx, fn_, js_type::kClass, false);
                GenMapTransitionFocus_Lambda_924::call(&raw const make_objects, fn_, true, arity);
            }
            4 => {
                // A class with instance fields, sometimes a subclass (:497-511).
                let fn_ = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"C".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let super_class = if Random::Coin(r) {
                    CodeGen::Variable(cg, js_type::kClass)
                } else {
                    std::ptr::null_mut::<Identifier>()
                } as *mut Expression;
                rt::local!(f_ctx, GenContext);
                GenContext::Nested(f_ctx, ctx, true, true, false, false);
                let _f_ctx_3 = rt::guard(f_ctx);
                (*f_ctx).syntax.strict = true;
                (*f_ctx).syntax.in_class_field = true;
                (*f_ctx).syntax.has_arguments = false;
                (*f_ctx).syntax.in_method = true;
                let mut f_cg = CodeGen::new(f_ctx);
                let mut members = __Cr_vector_Node_ptr_bfb49::new();
                let _members = rt::guard(&raw mut members);
                {
                    let mut range_2 = rt::room!(vector_string_view);
                    GenMapTransitionFocus_Lambda_897::call(&raw mut range_2, &raw const names);
                    let _range_2 = rt::guard(&raw mut range_2);
                    for name in rt::values(
                        vector_string_view::begin(&raw mut range_2).__i_,
                        vector_string_view::end(&raw mut range_2).__i_,
                    ) {
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut members,
                            ClassField(t, name, CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1), false)
                                as *mut Node,
                        );
                    }
                }
                Push(
                    out,
                    ClassDecl(
                        t,
                        fn_,
                        super_class,
                        &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut members)).0,
                    ) as *mut Statement,
                );
                GenContext::Declare(ctx, fn_, js_type::kClass, true);
                // A visible class can need arguments, so these objects are guarded.
                let count = Tunable::AsInt(kMapTransitionFocusMakerCalls.p());
                for _ in 0..count {
                    {
                        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                        rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
                        PushAll(out, {
                            CodeGen::DeclareGuarded(
                                t_4.p(),
                                cg,
                                New(t, Id(t, fn_) as *mut Expression, {
                                    *t_5.p() = __Cr_vector_Expression_ptr_1a37f::new();
                                    t_5.live()
                                }) as *mut Expression,
                                js_type::kObject,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"o".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
                            );
                            t_4.live()
                        });
                    }
                    vector_string_view::__Cr_push_back_T_780bf(&raw mut objects, LastDeclared(ctx));
                }
            }
            5 => {
                // Stores of shared names (:517-524).
                let stores: i32 = 1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kMapTransitionFocusMaxStores.p()).wrapping_sub(1),
                    0.5,
                ));
                for _ in 0..stores {
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            Assign(
                                t,
                                Member(
                                    t,
                                    GenMapTransitionFocus_Lambda_917::call(&raw const some_object),
                                    PoolName(r, pool),
                                ) as *mut Expression,
                                CodeGen::Value(cg, js_type::kUnknown, 1),
                                assign_op::kAssign,
                            ) as *mut Expression,
                        ),
                    );
                }
            }
            6 => {
                // A load of a shared name (:512-516).
                Push(
                    out,
                    CodeGen::Declare(
                        cg,
                        Member(t, GenMapTransitionFocus_Lambda_917::call(&raw const some_object), PoolName(r, pool))
                            as *mut Expression,
                        js_type::kUnknown,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"v".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
            7 => {
                // Object.defineProperty with random flags (:525-531).
                rt::local!(props, __Cr_vector_Node_ptr_bfb49);
                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                    props,
                    initializer_list::<*mut Node> {
                        __begin_: &[Prop(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"value".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            CodeGen::Value(cg, js_type::kUnknown, 1),
                        ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                        __size_: 1,
                    },
                );
                let _props = rt::guard(props);
                {
                    let mut t_6 = rt::room!([*const i8; 3]);
                    *(&raw mut t_6 as *mut *const i8) = c"writable".as_ptr();
                    *(&raw mut t_6 as *mut *const i8).add(1) = c"enumerable".as_ptr();
                    *(&raw mut t_6 as *mut *const i8).add(2) = c"configurable".as_ptr();
                    let range_3 =
                        initializer_list::<*const i8> { __begin_: &raw mut t_6 as *const *const i8, __size_: 3 };
                    for at_3 in rt::each(range_3.begin(), range_3.end()) {
                        let flag = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*at_3);
                        if Random::Coin(r) {
                            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                                props,
                                Prop(t, flag, Bool(t, Random::Coin(r)) as *mut Expression) as *mut Node,
                            );
                        }
                    }
                }
                // A non-configurable property can make a later redefinition throw.
                {
                    rt::temp!(t_9, __Cr_vector_Node_ptr_bfb49);
                    let mut t_10 = rt::room!([*mut Expression; 3]);
                    rt::temp!(t_8, __Cr_vector_Expression_ptr_1a37f);
                    let mut t_11 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_7, __Cr_vector_Statement_ptr_35b77);
                    Push(
                        out,
                        Guarded(ctx, {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_7.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_11 = [CodeGen::Stmt(
                                            cg,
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
                                                    __data_: c"defineProperty".as_ptr(),
                                                    __size_: 14,
                                                    _of: std::marker::PhantomData,
                                                },
                                                {
                                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                        t_8.p(),
                                                        initializer_list::<*mut Expression> {
                                                            __begin_: {
                                                                t_10 = [
                                                                    GenMapTransitionFocus_Lambda_917::call(
                                                                        &raw const some_object,
                                                                    ),
                                                                    Str(t, PoolName(r, pool)) as *mut Expression,
                                                                    Object(t, {
                                                                        *t_9.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(props);
                                                                        t_9.live()
                                                                    })
                                                                        as *mut Expression,
                                                                ];
                                                                &raw const t_10
                                                            }
                                                                as *const *mut Expression,
                                                            __size_: 3,
                                                        },
                                                    );
                                                    t_8.live()
                                                },
                                            ) as *mut Expression,
                                        )];
                                        &raw const t_11
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_7.live()
                        }),
                    );
                }
            }
            _ => {
                // A function with object parameters, called in a loop (:532-571).
                let fn_ = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"f".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let p0 = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"a".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let p1 = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"a".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                rt::local!(f_ctx, GenContext);
                GenContext::Nested(f_ctx, ctx, true, false, false, false);
                let _f_ctx_4 = rt::guard(f_ctx);
                GenContext::Declare(f_ctx, p1, js_type::kObject, false);
                GenContext::Declare(f_ctx, p0, js_type::kObject, false);
                let mut f_cg = CodeGen::new(f_ctx);
                rt::local!(body, __Cr_vector_Statement_ptr_35b77);
                CodeGen::Body(body, &raw mut f_cg, f_ctx, BodySize(r, max_statements));
                let _body_2 = rt::guard(body);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    body,
                    Return(t, CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1)) as *mut Statement,
                );
                {
                    let mut t_13 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
                    rt::temp!(t_12, vector_string_view);
                    rt::temp!(t_14, __Cr_vector_Statement_ptr_35b77);
                    Push(
                        out,
                        FunctionDecl(
                            t,
                            fn_,
                            {
                                vector_string_view::__Cr_ctor_T_494ed(
                                    t_12.p(),
                                    initializer_list_string_view {
                                        __begin_: {
                                            t_13 = [p0, p1];
                                            &raw const t_13
                                        }
                                            as *const basic_string_view<i8, char_traits_i8>,
                                        __size_: 2,
                                    },
                                );
                                t_12.live()
                            },
                            {
                                *t_14.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                                t_14.live()
                            },
                            false,
                            false,
                        ) as *mut Statement,
                    );
                }
                GenContext::Declare(ctx, fn_, js_type::kFunction, false);
                let object_arg = GenMapTransitionFocus_Lambda_1077 {
                    some_object: &raw mut some_object,
                    literal: &raw mut literal,
                    cg,
                };
                let i = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"i".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                let call: *mut Statement = {
                    let mut t_16 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_15, __Cr_vector_Expression_ptr_1a37f);
                    CodeGen::Stmt(
                        cg,
                        Call(t, Id(t, fn_) as *mut Expression, {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_15.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_16 = [
                                            GenMapTransitionFocus_Lambda_1077::call(&raw const object_arg),
                                            GenMapTransitionFocus_Lambda_1077::call(&raw const object_arg),
                                        ];
                                        &raw const t_16
                                    } as *const *mut Expression,
                                    __size_: 2,
                                },
                            );
                            t_15.live()
                        }) as *mut Expression,
                    )
                };
                {
                    let mut t_19 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_18, __Cr_vector_Statement_ptr_35b77);
                    let mut t_20 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_17, __Cr_vector_Statement_ptr_35b77);
                    Push(
                        out,
                        CountedLoop(
                            t,
                            i,
                            Num(t, Tunable::AsInt(kMapTransitionFocusLoopCount.p()) as f64) as *mut Expression,
                            Block(t, {
                                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                    t_17.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin_: {
                                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                                t_18.p(),
                                                initializer_list::<*mut Statement> {
                                                    __begin_: {
                                                        t_19 = [call];
                                                        &raw const t_19
                                                    }
                                                        as *const *mut Statement,
                                                    __size_: 1,
                                                },
                                            );
                                            t_20 = [Guarded(ctx, t_18.live())];
                                            &raw const t_20
                                        } as *const *mut Statement,
                                        __size_: 1,
                                    },
                                );
                                t_17.live()
                            }) as *mut Statement,
                        ) as *mut Statement,
                    );
                }
            }
        }
    }
    // V8CommonProfile.swift:600-603.
    for o in
        rt::values(vector_string_view::begin(&raw mut objects).__i_, vector_string_view::end(&raw mut objects).__i_)
    {
        {
            let mut t_22 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_21, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Native(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"HeapObjectVerify".as_ptr(),
                            __size_: 16,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_21.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_22 = [Id(t, o) as *mut Expression];
                                        &raw const t_22
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_21.live()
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
pub struct GenMapTransitionFocus_Lambda_897 {
    pub r: *mut Random,
    pub pool: *const i32,
}

impl GenMapTransitionFocus_Lambda_897 {
    #[inline]
    pub unsafe fn call(ret: *mut vector_string_view, this: *const Self) {
        vector_string_view::__Cr_ctor_T_494ed(
            ret,
            initializer_list_string_view {
                __begin_: &[basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                }] as *const [basic_string_view<i8, char_traits_i8>; 1]
                    as *const basic_string_view<i8, char_traits_i8>,
                __size_: 1,
            },
        );
        let _result = rt::guard(ret);
        let extra = Random::SmallCount((*this).r, Tunable::AsInt(kMapTransitionFocusMaxExtraProps.p()), 0.7);
        for _ in 0..extra {
            let name = PoolName((*this).r, *(*this).pool);
            if __Cr_op_eq_T_T_bc68b::<basic_string_view<i8, char_traits_i8>>(
                find_d83f(vector_string_view::begin(ret), vector_string_view::end(ret), &raw const name),
                vector_string_view::end(ret),
            ) {
                vector_string_view::__Cr_push_back_T_7444b(ret, name);
            }
        }
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocus_Lambda_910 {
    pub names: *mut GenMapTransitionFocus_Lambda_897,
    pub t: *mut *mut Tree,
}

impl GenMapTransitionFocus_Lambda_910 {
    #[inline]
    pub unsafe fn call(this: *const Self, vcg: *mut CodeGen) -> *mut ObjectExpression {
        let mut props = __Cr_vector_Node_ptr_bfb49::new();
        let _props = rt::guard(&raw mut props);
        {
            let mut range_1 = rt::room!(vector_string_view);
            GenMapTransitionFocus_Lambda_897::call(&raw mut range_1, (*this).names);
            let _range_1 = rt::guard(&raw mut range_1);
            for name in rt::values(
                vector_string_view::begin(&raw mut range_1).__i_,
                vector_string_view::end(&raw mut range_1).__i_,
            ) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut props,
                    Prop(*(*this).t, name, CodeGen::Value(vcg, js_type::kUnknown, 1)) as *mut Node,
                );
            }
        }
        Object(*(*this).t, &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut props)).0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocus_Lambda_917 {
    pub objects: *mut vector_string_view,
    pub t: *mut *mut Tree,
    pub r: *mut Random,
}

impl GenMapTransitionFocus_Lambda_917 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if vector_string_view::empty((*this).objects) {
            return std::ptr::null_mut::<Expression>();
        }
        Id(*(*this).t, *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>((*this).r, (*this).objects))
            as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocus_Lambda_924 {
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub out: *mut *mut __Cr_vector_Statement_ptr_35b77,
    pub objects: *mut vector_string_view,
    pub ctx: *mut GenContext,
}

impl GenMapTransitionFocus_Lambda_924 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: basic_string_view<i8, char_traits_i8>, construct: bool, arity: i32) {
        let count = Tunable::AsInt(kMapTransitionFocusMakerCalls.p());
        for _ in 0..count {
            let call: *mut Expression = {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                if construct {
                    New(*(*this).t, Id(*(*this).t, fn_) as *mut Expression, {
                        CodeGen::Arguments_i32(t_1.p(), (*this).cg, 0, arity);
                        t_1.live()
                    }) as *mut Expression
                } else {
                    Call(*(*this).t, Id(*(*this).t, fn_) as *mut Expression, {
                        CodeGen::Arguments_i32(t_2.p(), (*this).cg, 0, arity);
                        t_2.live()
                    }) as *mut Expression
                }
            };
            Push(
                *(*this).out,
                CodeGen::Declare(
                    (*this).cg,
                    call,
                    js_type::kObject,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"o".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            vector_string_view::__Cr_push_back_T_780bf((*this).objects, LastDeclared((*this).ctx));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenMapTransitionFocus_Lambda_1077 {
    pub some_object: *mut GenMapTransitionFocus_Lambda_917,
    pub literal: *mut GenMapTransitionFocus_Lambda_910,
    pub cg: *mut CodeGen,
}

impl GenMapTransitionFocus_Lambda_1077 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let o = GenMapTransitionFocus_Lambda_917::call((*this).some_object);
        if !o.is_null() {
            o
        } else {
            GenMapTransitionFocus_Lambda_910::call((*this).literal, (*this).cg) as *mut Expression
        }
    }
}

// --- JsonRoundTrip ----------------------------------------------------------

pub static kJsonRoundTripMaxPayloads: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripMaxPayloads() {
    Tunable::ctor(
        kJsonRoundTripMaxPayloads.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JsonRoundTrip.max_payloads".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most values given to JSON.stringify".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJsonRoundTripVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripVariableChance() {
    Tunable::ctor(
        kJsonRoundTripVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JsonRoundTrip.variable_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability to stringify a visible variable rather than a new value".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJsonRoundTripChangeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripChangeChance() {
    Tunable::ctor(
        kJsonRoundTripChangeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JsonRoundTrip.change_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a JSON text gets a one-character change".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJsonRoundTripParsesPerPayload: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripParsesPerPayload() {
    Tunable::ctor(
        kJsonRoundTripParsesPerPayload.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JsonRoundTrip.parses_per_payload".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"JSON.parse calls for each JSON text".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJsonRoundTripDataChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripDataChance() {
    Tunable::ctor(kJsonRoundTripDataChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JsonRoundTrip.data_chance".as_ptr(), __size_: 36, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a new value is plain data (objects, arrays, numbers, strings, booleans and null) that JSON can represent".as_ptr(), __size_: 121, _of: std::marker::PhantomData });
}

pub static kJsonRoundTripMaxDataDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripMaxDataDepth() {
    Tunable::ctor(
        kJsonRoundTripMaxDataDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JsonRoundTrip.max_data_depth".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"deepest nesting of objects and arrays in plain data".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJsonRoundTripMaxDataElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJsonRoundTripMaxDataElements() {
    Tunable::ctor(
        kJsonRoundTripMaxDataElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JsonRoundTrip.max_data_elements".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most properties or elements of an object or array in plain data (geometric)".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

/// Plain data for JSON.stringify: nested object and array literals with
/// numbers, strings, booleans and null. BigInts and functions are left out,
/// because JSON.stringify rejects or drops them.
pub unsafe fn JsonData(cg: *mut CodeGen, depth: i32) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    let nest = depth < Tunable::AsInt(kJsonRoundTripMaxDataDepth.p());
    match Random::Index(r, if nest { 7i32 } else { 5i32 } as usize) {
        0 => CodeGen::Number(cg),
        1 => CodeGen::String_(cg),
        2 => CodeGen::Boolean(cg),
        3 => Null(t) as *mut Expression,
        4 => CodeGen::Integer(cg),
        5 => {
            let mut elements = __Cr_vector_Expression_ptr_1a37f::new();
            let _elements = rt::guard(&raw mut elements);
            let n = Random::SmallCount(r, Tunable::AsInt(kJsonRoundTripMaxDataElements.p()), 0.7);
            for _ in 0..n {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut elements,
                    JsonData(cg, depth.wrapping_add(1)),
                );
            }
            Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements)).0)
                as *mut Expression
        }
        _ => {
            let mut props = __Cr_vector_Node_ptr_bfb49::new();
            let _props = rt::guard(&raw mut props);
            let n = Random::SmallCount(r, Tunable::AsInt(kJsonRoundTripMaxDataElements.p()), 0.7);
            for _ in 0..n {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut props,
                    Prop(t, PoolName(r, n.wrapping_add(1)), JsonData(cg, depth.wrapping_add(1))) as *mut Node,
                );
            }
            Object(t, &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut props)).0)
                as *mut Expression
        }
    }
}

/// Fuzzilli's JSONFuzzer (ProgramTemplates.swift:496-566). JSON.stringify
/// makes 1-5 JSON texts. Some texts get a one-character change: the character
/// at a fixed fraction of the length is changed with xor. Then guarded
/// JSON.parse calls read random texts. The results are declared, so that the
/// next code can use them.
pub unsafe fn GenJsonRoundTrip(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let json = GenJsonRoundTrip_Lambda { t: &raw mut t };
    let mut texts = vector_string_view::new();
    let _texts = rt::guard(&raw mut texts);
    let payloads: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kJsonRoundTripMaxPayloads.p()).wrapping_sub(1), 0.5));
    for _ in 0..payloads {
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::Chance(r, Tunable::call(kJsonRoundTripVariableChance.p())) {
            value = CodeGen::Variable(cg, js_type::kUnknown) as *mut Expression;
        }
        if value.is_null() {
            value = if Random::Chance(r, Tunable::call(kJsonRoundTripDataChance.p())) {
                JsonData(cg, 0)
            } else {
                CodeGen::Value(cg, js_type::kUnknown, 1)
            };
        }
        // A BigInt or a cyclic object makes JSON.stringify throw.
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            CodeGen::DeclareGuarded(
                t_1.p(),
                cg,
                CallMethod(
                    t,
                    GenJsonRoundTrip_Lambda::call(&raw const json) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"stringify".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_3 = [value];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression,
                js_type::kString,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"json".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            PushAll(out, t_1.live());
        }
        vector_string_view::__Cr_push_back_T_780bf(&raw mut texts, LastDeclared(ctx));
    }
    // ProgramTemplates.swift:511-554. Fuzzilli calls a helper function. This
    // port changes the text in place: the index is floor(fraction * length).
    for text in rt::each(vector_string_view::begin(&raw mut texts).__i_, vector_string_view::end(&raw mut texts).__i_) {
        if !Random::Chance(r, Tunable::call(kJsonRoundTripChangeChance.p())) {
            continue;
        }
        {
            let mut t_5 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    CallMethod(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Math".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"floor".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_4.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_5 = [Binary(
                                            t,
                                            binary_op::kMul,
                                            Num(t, Random::Double(r)) as *mut Expression,
                                            Member(
                                                t,
                                                Id(t, *text) as *mut Expression,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"length".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ) as *mut Expression,
                                        ) as *mut Expression];
                                        &raw const t_5
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_4.live()
                        },
                    ) as *mut Expression,
                    js_type::kNumber,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"i".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        let index = LastDeclared(ctx);
        let prefix: *mut Expression = {
            let mut t_7 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(t, *text) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"substring".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_6.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_7 = [Num(t, 0.0) as *mut Expression, Id(t, index) as *mut Expression];
                                &raw const t_7
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_6.live()
                },
            ) as *mut Expression
        };
        let changed: *mut Expression = {
            let mut t_10 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
            let mut t_11 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_8, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"String".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"fromCharCode".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_8.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_11 = [Binary(
                                    t,
                                    binary_op::kBitXor,
                                    CallMethod(
                                        t,
                                        Id(t, *text) as *mut Expression,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"charCodeAt".as_ptr(),
                                            __size_: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_9.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_10 = [Id(t, index) as *mut Expression];
                                                        &raw const t_10
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_9.live()
                                        },
                                    ) as *mut Expression,
                                    Num(t, Random::Range(r, 1, 127) as f64) as *mut Expression,
                                ) as *mut Expression];
                                &raw const t_11
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_8.live()
                },
            ) as *mut Expression
        };
        let suffix: *mut Expression = {
            let mut t_13 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_12, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(t, *text) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"substring".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_12.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_13 = [Binary(
                                    t,
                                    binary_op::kAdd,
                                    Id(t, index) as *mut Expression,
                                    Num(t, 1.0) as *mut Expression,
                                ) as *mut Expression];
                                &raw const t_13
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_12.live()
                },
            ) as *mut Expression
        };
        // An undefined text (stringify threw) makes these calls throw.
        {
            rt::temp!(t_14, __Cr_vector_Statement_ptr_35b77);
            CodeGen::DeclareGuarded(
                t_14.p(),
                cg,
                Binary(t, binary_op::kAdd, Binary(t, binary_op::kAdd, prefix, changed) as *mut Expression, suffix)
                    as *mut Expression,
                js_type::kString,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"json".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            PushAll(out, t_14.live());
        }
        *text = LastDeclared(ctx);
    }
    // ProgramTemplates.swift:556-562.
    let parses = (vector_string_view::size(&raw const texts) as i32)
        .wrapping_mul(Tunable::AsInt(kJsonRoundTripParsesPerPayload.p()));
    for _ in 0..parses {
        {
            let mut t_17 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_16, __Cr_vector_Expression_ptr_1a37f);
            rt::temp!(t_15, __Cr_vector_Statement_ptr_35b77);
            CodeGen::DeclareGuarded(
                t_15.p(),
                cg,
                CallMethod(
                    t,
                    GenJsonRoundTrip_Lambda::call(&raw const json) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"parse".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_16.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_17 = [Id(
                                        t,
                                        *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut texts),
                                    ) as *mut Expression];
                                    &raw const t_17
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_16.live()
                    },
                ) as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            PushAll(out, t_15.live());
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJsonRoundTrip_Lambda {
    pub t: *mut *mut Tree,
}

impl GenJsonRoundTrip_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Identifier {
        Id(
            *(*this).t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"JSON".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )
    }
}

/// Fuzzilli's program templates (V8CommonProfile.swift, ProgramTemplates.swift)
/// as generators with a low weight.
pub unsafe fn TemplateGenerators(ret: *mut vector_ShapesGenerator) {
    vector_ShapesGenerator::__Cr_ctor_T_494ed(ret, initializer_list::<ShapesGenerator> { __begin_: &[ShapesGenerator { name: c"RegExpPaths".as_ptr(), description: c"regexp with an edge-case lastIndex and Symbol methods, called on the fast path and under %SetForceSlowPath(true)".as_ptr(), weight: 0.4, requirements: kRecursive, fn_: Some(GenRegExpPaths) }, ShapesGenerator { name: c"SerializerRoundTrip".as_ptr(), description: c"d8.serializer.serialize(v), change one byte, d8.serializer.deserialize(buf)".as_ptr(), weight: 0.4, requirements: kNoRequirement, fn_: Some(GenSerializerRoundTrip) }, ShapesGenerator { name: c"FastApiCall".as_ptr(), description: c"function calling a d8.test.FastCAPI method with typed arguments, prepared and optimized".as_ptr(), weight: 0.4, requirements: kRecursive, fn_: Some(GenFastApiCall) }, ShapesGenerator { name: c"HomomorphicFeedback".as_ptr(), description: c"objects {p: v}.c = v .q = v from a small name pool, f(o) loads o.c, warm-up, optimize, call on all objects".as_ptr(), weight: 0.4, requirements: kRecursive, fn_: Some(GenHomomorphicFeedback) }, ShapesGenerator { name: c"ProtoAssignSeq".as_ptr(), description: c"fresh function or class with a row of g.prototype.a = v stores and a guarded new g() inside a called function".as_ptr(), weight: 0.4, requirements: kRecursive, fn_: Some(GenProtoAssignSeq) }, ShapesGenerator { name: c"MapTransitionFocus".as_ptr(), description: c"objects, makers, constructors and classes over names a-f, loads, stores, defineProperty, then %HeapObjectVerify(o)".as_ptr(), weight: 0.4, requirements: kRecursive, fn_: Some(GenMapTransitionFocus) }, ShapesGenerator { name: c"JsonRoundTrip".as_ptr(), description: c"JSON.stringify(v), sometimes one character changed, guarded JSON.parse of the texts".as_ptr(), weight: 0.4, requirements: kNoRequirement, fn_: Some(GenJsonRoundTrip) }] as *const [ShapesGenerator; 7] as *const ShapesGenerator, __size_: 7 });
}
