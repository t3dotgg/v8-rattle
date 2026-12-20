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
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, Expression, Identifier, MethodKind, Node, ObjectExpression, Statement, VariableKind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::lib::algorithm::find_wrap_iter_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin_const, end_const, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn push(out: *mut vector<*mut Statement, allocator<*mut Statement>>, s: *mut Statement) {
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, s);
}

pub unsafe fn push_all(
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    statements: *const vector<*mut Statement, allocator<*mut Statement>>,
) {
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last_wrap_iter_ptr(
        out,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            out,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin(statements),
        vector::<*mut Statement, allocator<*mut Statement>>::end(statements),
    );
}

/// The name that the last cg.Declare() or cg.declare_guarded() registered.
pub unsafe fn last_declared(ctx: *const GenContext) -> string_view {
    (*vector::<Variable, allocator<Variable>>::front(&raw const (*ctx).visible)).name
}

/// `try { body } catch (e) {}` with a fresh name for the exception.
pub unsafe fn guarded(
    ctx: *mut GenContext,
    body: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut Statement {
    try_(
        t(ctx),
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
    ) as *mut Statement
}

/// At least one statement, and at most `max` statements.
pub unsafe fn body_size(r: *mut Random, max: i32) -> i32 {
    1i32.wrapping_add(Random::small_count(r, max.wrapping_sub(1).max(0), 0.5))
}

/// `Symbol.<name>`.
pub unsafe fn well_known_symbol(t: *mut Tree, name: string_view) -> *mut Expression {
    member(t, id(t, string_view::of(c"Symbol")) as *mut Expression, name) as *mut Expression
}

/// A name from the first `size` names of a small shared pool, like Fuzzilli's
/// custom property names (JavaScriptEnvironment.swift:307). Objects that use
/// names of one small pool often share maps and transitions.
pub unsafe fn pool_name(r: *mut Random, size: i32) -> string_view {
    let pool_size = rt::len(POOL_NAME_POOL.p()) as i32;
    *(POOL_NAME_POOL.p() as *const string_view).add(Random::index(r, rt::clamp(size, 1i32, pool_size) as usize))
}

pub static POOL_NAME_POOL: rt::Const<[string_view; 8]> = rt::Const::new([
    string_view::of(c"a"),
    string_view::of(c"b"),
    string_view::of(c"c"),
    string_view::of(c"d"),
    string_view::of(c"e"),
    string_view::of(c"f"),
    string_view::of(c"g"),
    string_view::of(c"h"),
]);

// --- RegExpPaths ------------------------------------------------------------

pub static REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_edge_last_index_chance() {
    Tunable::construct(
        REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE.p(),
        string_view::of(c"generators.RegExpPaths.edge_last_index_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(
            c"probability that lastIndex is an integer from the edge-case list rather than undefined, NaN or a string",
        ),
    );
}

pub static REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_two_byte_subject_chance() {
    Tunable::construct(
        REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE.p(),
        string_view::of(c"generators.RegExpPaths.two_byte_subject_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the subject is the fixed two-byte string"),
    );
}

pub static REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_spread_match_all_chance() {
    Tunable::construct(
        REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE.p(),
        string_view::of(c"generators.RegExpPaths.spread_match_all_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the iterator of Symbol.matchAll is spread into an array"),
    );
}

pub static REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_split_numeric_limit_chance() {
    Tunable::construct(
        REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE.p(),
        string_view::of(c"generators.RegExpPaths.split_numeric_limit_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that the limit of Symbol.split is undefined or an integer rather than a string"),
    );
}

pub static REGEXP_PATHS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_max_statements() {
    Tunable::construct(
        REGEXP_PATHS_MAX_STATEMENTS.p(),
        string_view::of(c"generators.RegExpPaths.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements after the regexp call, and in a replacer function"),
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
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[c"X".as_ptr(), c"$1$2$3".as_ptr(), c"$$$&$`$' $1".as_ptr()]),
                )),
            ) as *mut Expression;
        }
        _ => {}
    }
    match Random::index(r, 3) {
        0 => {
            return arrow_expr(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                str_(t, string_view::of(c"X")) as *mut Expression,
                false,
            ) as *mut Expression;
        }
        1 => {
            return arrow_expr(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                num(t, 42.0) as *mut Expression,
                false,
            ) as *mut Expression;
        }
        _ => {}
    }
    // A replacer with five parameters and a generated body.
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..5i32 {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut params,
            Builder::fresh_name((*ctx).builder, string_view::of(c"a")),
        );
        GenContext::declare(
            nested,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
            JsType::Unknown,
            false,
        );
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut inner, nested, body_size(r, Tunable::as_int(REGEXP_PATHS_MAX_STATEMENTS.p())))
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
    );
    arrow(
        t,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_move(&raw mut params)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
    ) as *mut Expression
}

/// One call of a regexp method on `re` (V8CommonProfile.swift:687-773).
pub unsafe fn regexp_method_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    re: string_view,
    subject: string_view,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let symbol_call =
        move |symbol: string_view, args: *mut vector<*mut Expression, allocator<*mut Expression>>| -> *mut Expression {
            vector::<*mut Expression, allocator<*mut Expression>>::insert(
                args,
                __wrap_iter::<*const *mut Expression>::from_ptr(
                    vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args),
                ),
                &mut (id(t, subject) as *mut Expression),
            );
            call(
                t,
                index(t, id(t, re) as *mut Expression, well_known_symbol(t, symbol)) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0,
            ) as *mut Expression
        };
    match Random::index(r, 7) {
        0 => call_method(
            t,
            id(t, re) as *mut Expression,
            string_view::of(c"exec"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[id(t, subject) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression,
        1 => symbol_call(
            string_view::of(c"match"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
        ),
        2 => {
            let it: *mut Expression = symbol_call(
                string_view::of(c"matchAll"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            );
            if Random::chance(r, Tunable::call(REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE.p())) {
                return array(
                    t,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[spread(t, it) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            it
        }
        3 => symbol_call(
            string_view::of(c"replace"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[regexp_replacement(ctx, cg)]),
            ))
            .0,
        ),
        4 => symbol_call(
            string_view::of(c"search"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
        ),
        5 => {
            let limit: *mut Expression =
                if !Random::chance(r, Tunable::call(REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE.p())) {
                    str_(t, string_view::of(c"not a number")) as *mut Expression
                } else if Random::coin(r) {
                    undefined(t) as *mut Expression
                } else {
                    CodeGen::integer(cg)
                };
            symbol_call(
                string_view::of(c"split"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[limit]),
                ))
                .0,
            )
        }
        _ => call_method(
            t,
            id(t, re) as *mut Expression,
            string_view::of(c"test"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[id(t, subject) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression,
    }
}

/// Fuzzilli's V8RegExpFuzzer (V8CommonProfile.swift:644-792). A function makes
/// a regexp, sets an edge-case lastIndex and calls one regexp method in a try
/// block. The program calls the function twice on the fast path. Then it calls
/// the function once more under %SetForceSlowPath(true).
pub unsafe fn gen_regexp_paths(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    let re = Builder::fresh_name((*ctx).builder, string_view::of(c"re"));
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        const_(t, re, CodeGen::regexp(&raw mut f_cg)) as *mut Statement,
    );
    GenContext::declare(f_ctx, re, JsType::RegExp, true);
    // V8CommonProfile.swift:654-675.
    let last_index: *mut Expression = if Random::chance(r, Tunable::call(REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE.p())) {
        num(t, *(LAST_INDEX.p() as *const f64).add(Random::index(r, rt::len(LAST_INDEX.p())))) as *mut Expression
    } else {
        match Random::index(r, 3) {
            0 => undefined(t) as *mut Expression,
            1 => id(t, string_view::of(c"NaN")) as *mut Expression,
            _ => str_(t, string_view::of(c"Not a Number")) as *mut Expression,
        }
    };
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        CodeGen::stmt(
            &raw mut f_cg,
            assign(
                t,
                member(t, id(t, re) as *mut Expression, string_view::of(c"lastIndex")) as *mut Expression,
                last_index,
                AssignOp::Assign,
            ) as *mut Expression,
        ),
    );
    // V8CommonProfile.swift:646 and :677-683.
    let subject = Builder::fresh_name((*ctx).builder, string_view::of(c"s"));
    let subject_value: *mut Expression = if Random::chance(r, Tunable::call(REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE.p())) {
        str_(t, string_view::of(c"f💩ba☃")) as *mut Expression
    } else {
        CodeGen::value(&raw mut f_cg, JsType::String, 1)
    };
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        const_(t, subject, subject_value) as *mut Statement,
    );
    GenContext::declare(f_ctx, subject, JsType::String, true);
    let result = Builder::fresh_name((*ctx).builder, string_view::of(c"r"));
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        let_(t, result, null(t) as *mut Expression) as *mut Statement,
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        guarded(
            ctx,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[CodeGen::stmt(
                    &raw mut f_cg,
                    assign(
                        t,
                        id(t, result) as *mut Expression,
                        regexp_method_call(f_ctx, &raw mut f_cg, re, subject),
                        AssignOp::Assign,
                    ) as *mut Expression,
                )]),
            ))
            .0,
        ),
    );
    GenContext::declare(f_ctx, result, JsType::Unknown, false);
    // V8CommonProfile.swift:778-780.
    {
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::body(t_2.p(), &raw mut f_cg, f_ctx, body_size(r, Tunable::as_int(REGEXP_PATHS_MAX_STATEMENTS.p())));
        push_all(&raw mut body, t_2.live());
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        return_(t, id(t, result) as *mut Expression) as *mut Statement,
    );
    push(
        out,
        function_decl(
            t,
            fn_name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // V8CommonProfile.swift:783-789. The calls are guarded, so that the slow
    // path is always switched off again.
    for _ in 0..2i32 {
        {
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::declare_guarded(
                t_2.p(),
                cg,
                call(t, id(t, fn_name) as *mut Expression, {
                    *t_3.p() = vector::<*mut Expression, allocator<*mut Expression>>::new();
                    t_3.live()
                }) as *mut Expression,
                JsType::Unknown,
                string_view::of(c"r"),
            );
            push_all(out, t_2.live());
        }
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"SetForceSlowPath"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[bool_(t, true) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    {
        rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
        rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::declare_guarded(
            t_3.p(),
            cg,
            call(t, id(t, fn_name) as *mut Expression, {
                *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::new();
                t_2.live()
            }) as *mut Expression,
            JsType::Unknown,
            string_view::of(c"r"),
        );
        push_all(out, t_3.live());
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"SetForceSlowPath"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[bool_(t, false) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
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
        string_view::of(c"generators.SerializerRoundTrip.variable_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability to serialize a visible variable rather than a new value"),
    );
}

pub static SERIALIZER_ROUND_TRIP_FLIP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_flip_chance() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_FLIP_CHANCE.p(),
        string_view::of(c"generators.SerializerRoundTrip.flip_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a change flips one bit rather than replaces the byte"),
    );
}

pub static SERIALIZER_ROUND_TRIP_MAX_INDEX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_max_index() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_MAX_INDEX.p(),
        string_view::of(c"generators.SerializerRoundTrip.max_index"),
        99.0,
        0.0,
        4095.0,
        string_view::of(c"largest index of a changed byte"),
    );
}

pub static SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_small_index_chance() {
    Tunable::construct(SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE.p(), string_view::of(c"generators.SerializerRoundTrip.small_index_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that the index of a changed byte is at most small_index_max, because small values have short encodings"));
}

pub static SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_small_index_max() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX.p(),
        string_view::of(c"generators.SerializerRoundTrip.small_index_max"),
        15.0,
        0.0,
        4095.0,
        string_view::of(c"largest small index of a changed byte"),
    );
}

pub static SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_max_extra_changes() {
    Tunable::construct(
        SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES.p(),
        string_view::of(c"generators.SerializerRoundTrip.max_extra_changes"),
        1.0,
        0.0,
        16.0,
        string_view::of(c"changes of the buffer after the first one (geometric)"),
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
                initializer_list::of(&[
                    JsType::Map,
                    JsType::Set,
                    JsType::TypedArray,
                    JsType::ArrayBuffer,
                    JsType::Date,
                    JsType::RegExp,
                    JsType::Error,
                ]),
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let serializer =
        move || member(t, id(t, string_view::of(c"d8")) as *mut Expression, string_view::of(c"serializer"));
    let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(SERIALIZER_ROUND_TRIP_VARIABLE_CHANCE.p())) {
        value = CodeGen::variable(cg, JsType::Unknown) as *mut Expression;
    }
    if value.is_null() {
        value = serializable_value(ctx, cg);
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
        rt::temp!(t_4, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::declare_guarded(
            t_4.p(),
            cg,
            call_method(t, serializer() as *mut Expression, string_view::of(c"serialize"), {
                t_2 = [value];
                *t_3.p() =
                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::<
                        *mut Expression,
                    >::of(
                        &raw const t_2
                    ));
                t_3.live()
            }) as *mut Expression,
            JsType::ArrayBuffer,
            string_view::of(c"buf"),
        );
        push_all(out, t_4.live());
    }
    let buffer = last_declared(ctx);
    // A missing buffer (serialize threw) gives an empty view.
    push(
        out,
        CodeGen::declare(
            cg,
            make(
                t,
                id(t, string_view::of(c"Uint8Array")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, buffer) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
            JsType::TypedArray,
            string_view::of(c"u8"),
        ),
    );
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
        rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
        rt::temp!(t_4, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::declare_guarded(
            t_4.p(),
            cg,
            call_method(t, serializer() as *mut Expression, string_view::of(c"deserialize"), {
                t_2 = [id(t, buffer) as *mut Expression];
                *t_3.p() =
                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::<
                        *mut Expression,
                    >::of(
                        &raw const t_2
                    ));
                t_3.live()
            }) as *mut Expression,
            JsType::Unknown,
            string_view::of(c"v"),
        );
        push_all(out, t_4.live());
    }
    true
}

// --- fast_api_call ------------------------------------------------------------

pub static FAST_API_CALL_NO_PARAMS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_no_params_chance() {
    Tunable::construct(
        FAST_API_CALL_NO_PARAMS_CHANCE.p(),
        string_view::of(c"generators.FastApiCall.no_params_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the calling function has no parameters"),
    );
}

pub static FAST_API_CALL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_max_params() {
    Tunable::construct(
        FAST_API_CALL_MAX_PARAMS.p(),
        string_view::of(c"generators.FastApiCall.max_params"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most parameters of the calling function"),
    );
}

pub static FAST_API_CALL_PARAM_ARGUMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_param_argument_chance() {
    Tunable::construct(
        FAST_API_CALL_PARAM_ARGUMENT_CHANCE.p(),
        string_view::of(c"generators.FastApiCall.param_argument_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an argument of the API call is a parameter of the calling function"),
    );
}

pub static FAST_API_CALL_EDGE_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_edge_value_chance() {
    Tunable::construct(
        FAST_API_CALL_EDGE_VALUE_CHANCE.p(),
        string_view::of(c"generators.FastApiCall.edge_value_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a numeric argument is an edge value of the C integer and float types"),
    );
}

pub static FAST_API_CALL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_max_statements() {
    Tunable::construct(
        FAST_API_CALL_MAX_STATEMENTS.p(),
        string_view::of(c"generators.FastApiCall.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the calling function before the API call"),
    );
}

pub static FAST_API_CALL_GUARD_CALLS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_guard_calls_chance() {
    Tunable::construct(
        FAST_API_CALL_GUARD_CALLS_CHANCE.p(),
        string_view::of(c"generators.FastApiCall.guard_calls_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the calls of the calling function are guarded"),
    );
}

pub static FAST_API_CALL_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_turbofan_chance() {
    Tunable::construct(
        FAST_API_CALL_TURBOFAN_CHANCE.p(),
        string_view::of(c"generators.FastApiCall.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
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
    num(t, *(FAST_API_NUMBER_EDGES.p() as *const f64).add(Random::index(r, rt::len(FAST_API_NUMBER_EDGES.p()))))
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
    api: string_view,
) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    let small_numbers = move |ret: *mut vector<*mut Expression, allocator<*mut Expression>>| {
        *ret = vector::<*mut Expression, allocator<*mut Expression>>::new();
        let _elements = rt::guard(ret);
        let n = Random::small_count(r, Tunable::as_int(FAST_API_CALL_MAX_PARAMS.p()).wrapping_mul(2), 0.5);
        for _ in 0..n {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(ret, fast_api_number(cg, b'd' as i8));
        }
        core::mem::forget(_elements);
    };
    match kind as u8 {
        b'b' => CodeGen::boolean(cg),
        b'n' => CodeGen::bigint(cg),
        b's' => CodeGen::value(cg, JsType::String, 1),
        b'U' => make(
            t,
            id(t, string_view::of(c"Uint8Array")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[num(t, Random::range(r, 0, 64) as f64) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression,
        b'A' => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            small_numbers(t_2.p());
            array(t, t_2.live()) as *mut Expression
        }
        b'T' => {
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            let big = string_view::from_s((*method).typed_array).find_str_2(c"Big".as_ptr(), 0) == 0;
            let n = Random::small_count(r, Tunable::as_int(FAST_API_CALL_MAX_PARAMS.p()).wrapping_mul(2), 0.5);
            for _ in 0..n {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut elements,
                    if big { CodeGen::bigint(cg) } else { fast_api_number(cg, b'd' as i8) },
                );
            }
            make(
                t,
                id(t, string_view::from_s((*method).typed_array)) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[array(
                        t,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(
                            &raw mut elements,
                        ))
                        .0,
                    ) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression
        }
        b'p' => {
            if Random::coin(r) {
                call_method(
                    t,
                    id(t, api) as *mut Expression,
                    string_view::of(c"get_pointer"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression
            } else {
                null(t) as *mut Expression
            }
        }
        b'x' => CodeGen::value(cg, JsType::Unknown, 1),
        _ => fast_api_number(cg, kind),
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    push(
        out,
        CodeGen::declare(
            cg,
            make(
                t,
                member(
                    t,
                    member(t, id(t, string_view::of(c"d8")) as *mut Expression, string_view::of(c"test"))
                        as *mut Expression,
                    string_view::of(c"FastCAPI"),
                ) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
            JsType::Object,
            string_view::of(c"api"),
        ),
    );
    let api = last_declared(ctx);
    let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let param_count: i32 = if Random::chance(r, Tunable::call(FAST_API_CALL_NO_PARAMS_CHANCE.p())) {
        0
    } else {
        Random::range(r, 1, Tunable::as_int(FAST_API_CALL_MAX_PARAMS.p()) as isize) as i32
    };
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..param_count {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut params,
            Builder::fresh_name((*ctx).builder, string_view::of(c"a")),
        );
        GenContext::declare(
            f_ctx,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
            JsType::Unknown,
            false,
        );
    }
    let mut f_cg = CodeGen::new(f_ctx);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut f_cg, f_ctx, body_size(r, Tunable::as_int(FAST_API_CALL_MAX_STATEMENTS.p())))
    );
    // The API call. A setter of the fast attribute has no result.
    let methods: usize = rt::len(FAST_API_METHODS.p());
    let result = Builder::fresh_name((*ctx).builder, string_view::of(c"r"));
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        let_(t, result, std::ptr::null_mut::<Expression>()) as *mut Statement,
    );
    let pick = Random::index(r, rt::len(FAST_API_METHODS.p()) + 1);
    let call: *mut Expression = if pick == methods {
        let attribute = member(t, id(t, api) as *mut Expression, string_view::of(c"fast_attribute")) as *mut Expression;
        if Random::coin(r) {
            attribute
        } else {
            assign(t, attribute, fast_api_number(&raw mut f_cg, b'i' as i8), AssignOp::Assign) as *mut Expression
        }
    } else {
        let method = (FAST_API_METHODS.p() as *const FastApiMethod).add(pick);
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        let mut k = (*method).args;
        while *k != 0 {
            if !vector::<string_view, allocator<string_view>>::empty(&raw const params)
                && Random::chance(r, Tunable::call(FAST_API_CALL_PARAM_ARGUMENT_CHANCE.p()))
            {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    id(t, *Random::pick_mut::<string_view>(r, &raw mut params)) as *mut Expression,
                );
            } else {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    fast_api_argument(&raw mut f_cg, *k, method, api),
                );
            }
            k = k.add(1);
        }
        call_method(
            t,
            id(t, api) as *mut Expression,
            string_view::from_s((*method).name),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression
    };
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        guarded(
            ctx,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[CodeGen::stmt(
                    &raw mut f_cg,
                    assign(t, id(t, result) as *mut Expression, call, AssignOp::Assign) as *mut Expression,
                )]),
            ))
            .0,
        ),
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, id(t, result) as *mut Expression) as *mut Statement,
    );
    let fn_ = function_decl(
        t,
        fn_name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const params)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        false,
    );
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // The same arguments for each call (V8CommonProfile.swift:1204-1215).
    rt::scoped!(vector<string_view, allocator<string_view>>, arg_names = vector::<string_view, allocator<string_view>>::new());
    let arg_count = Random::range(r, 0, param_count.wrapping_add(1) as isize) as i32;
    for _ in 0..arg_count {
        push(
            out,
            CodeGen::declare(
                cg,
                fast_api_number(
                    cg,
                    Random::pick_initializer_list::<i8>(r, initializer_list::of(&[b'i' as i8, b'd' as i8])),
                ),
                JsType::Number,
                string_view::of(c"x"),
            ),
        );
        vector::<string_view, allocator<string_view>>::push_back_move(&raw mut arg_names, last_declared(ctx));
    }
    let guard_calls = Random::chance(r, Tunable::call(FAST_API_CALL_GUARD_CALLS_CHANCE.p()));
    let arg_names = &raw mut arg_names;
    let call_fn =
        move || {
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            for a in rt::values(
                vector::<string_view, allocator<string_view>>::begin_mut(arg_names).__i,
                vector::<string_view, allocator<string_view>>::end_mut(arg_names).__i,
            ) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    id(t, a) as *mut Expression,
                );
            }
            let s = CodeGen::stmt(
                cg,
                ast_builder::call(
                    t,
                    id(t, fn_name) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                ) as *mut Expression,
            );
            {
                let mut t_3 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                push(
                    out,
                    if guard_calls {
                        t_3 = [s];
                        *t_2.p() = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::<*mut Statement>::of(&raw const t_3),
                        );
                        guarded(ctx, t_2.live())
                    } else {
                        s
                    },
                );
            }
        };
    call_fn();
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    call_fn();
    call_fn();
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                if Random::chance(r, Tunable::call(FAST_API_CALL_TURBOFAN_CHANCE.p())) {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    call_fn();
    true
}

// --- HomomorphicFeedback ----------------------------------------------------

pub static HOMOMORPHIC_FEEDBACK_MIN_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_min_objects() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_MIN_OBJECTS.p(),
        string_view::of(c"generators.HomomorphicFeedback.min_objects"),
        5.0,
        2.0,
        32.0,
        string_view::of(c"fewest objects"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_MAX_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_max_objects() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_MAX_OBJECTS.p(),
        string_view::of(c"generators.HomomorphicFeedback.max_objects"),
        8.0,
        2.0,
        32.0,
        string_view::of(c"most objects"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_warmup_objects() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS.p(),
        string_view::of(c"generators.HomomorphicFeedback.warmup_objects"),
        5.0,
        1.0,
        32.0,
        string_view::of(c"objects passed to the consumer before the optimization request"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_pool_size() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_POOL_SIZE.p(),
        string_view::of(c"generators.HomomorphicFeedback.pool_size"),
        6.0,
        1.0,
        8.0,
        string_view::of(c"property names in the shared pool"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_LOAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_load_chance() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_LOAD_CHANCE.p(),
        string_view::of(c"generators.HomomorphicFeedback.load_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the consumer loads the common property first"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_max_statements() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS.p(),
        string_view::of(c"generators.HomomorphicFeedback.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the consumer"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_guard_chance() {
    Tunable::construct(
        HOMOMORPHIC_FEEDBACK_GUARD_CHANCE.p(),
        string_view::of(c"generators.HomomorphicFeedback.guard_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the calls in the loops are guarded"),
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let pool = Tunable::as_int(HOMOMORPHIC_FEEDBACK_POOL_SIZE.p());
    let min_objects = Tunable::as_int(HOMOMORPHIC_FEEDBACK_MIN_OBJECTS.p());
    let total = Random::range(
        r,
        min_objects as isize,
        min_objects.max(Tunable::as_int(HOMOMORPHIC_FEEDBACK_MAX_OBJECTS.p())) as isize,
    ) as i32;
    let common = pool_name(r, pool);
    rt::scoped!(vector<string_view, allocator<string_view>>, objects = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..total {
        push(
            out,
            CodeGen::declare(
                cg,
                object(
                    t,
                    &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                        initializer_list::of(&[
                            prop(t, pool_name(r, pool), CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node
                        ]),
                    ))
                    .0,
                ) as *mut Expression,
                JsType::Object,
                string_view::of(c"o"),
            ),
        );
        vector::<string_view, allocator<string_view>>::push_back_move(&raw mut objects, last_declared(ctx));
    }
    for pass in 0..2i32 {
        for o in rt::values(
            vector::<string_view, allocator<string_view>>::begin_mut(&raw mut objects).__i,
            vector::<string_view, allocator<string_view>>::end_mut(&raw mut objects).__i,
        ) {
            let name: string_view = if pass == 0 { common } else { pool_name(r, pool) };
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
    let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    let param = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    GenContext::declare(f_ctx, param, JsType::Object, false);
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    if Random::chance(r, Tunable::call(HOMOMORPHIC_FEEDBACK_LOAD_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            CodeGen::declare(
                &raw mut f_cg,
                member(t, id(t, param) as *mut Expression, common) as *mut Expression,
                JsType::Unknown,
                string_view::of(c"v"),
            ),
        );
    }
    {
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::body(
            t_2.p(),
            &raw mut f_cg,
            f_ctx,
            body_size(r, Tunable::as_int(HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS.p())),
        );
        push_all(&raw mut body, t_2.live());
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
    );
    push(
        out,
        function_decl(
            t,
            fn_name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[param]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // V8CommonProfile.swift:830-848.
    let guard = Random::chance(r, Tunable::call(HOMOMORPHIC_FEEDBACK_GUARD_CHANCE.p()));
    let objects = &raw mut objects;
    let loop_ = move |count: i32| {
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        for i in 0..count {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut elements,
                id(t, *vector::<string_view, allocator<string_view>>::index_mut(objects, i as usize))
                    as *mut Expression,
            );
        }
        let x = Builder::fresh_name((*ctx).builder, string_view::of(c"x"));
        let call = CodeGen::stmt(
            cg,
            ast_builder::call(
                t,
                id(t, fn_name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, x) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        );
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            let mut t_3 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, vector<*mut Statement, allocator<*mut Statement>>);
            rt::temp!(t_5, vector<*mut Statement, allocator<*mut Statement>>);
            *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut elements);
            push(
                out,
                for_of(
                    t,
                    VariableKind::Const,
                    x,
                    array(t, t_2.live()) as *mut Expression,
                    block(t, {
                        *t_5.p() = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::<*mut Statement>::of(&[if guard {
                                t_3 = [call];
                                *t_4.p() = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                                    initializer_list::<*mut Statement>::of(&raw const t_3),
                                );
                                guarded(ctx, t_4.live())
                            } else {
                                call
                            }]),
                        );
                        t_5.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
    };
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    loop_(total.min(Tunable::as_int(HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS.p())));
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"OptimizeFunctionOnNextCall"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    loop_(total);
    true
}

// --- ProtoAssignSeq ---------------------------------------------------------

pub static PROTO_ASSIGN_SEQ_MIN_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_min_stores() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MIN_STORES.p(),
        string_view::of(c"generators.ProtoAssignSeq.min_stores"),
        2.0,
        1.0,
        64.0,
        string_view::of(c"fewest stores to the prototype in a row"),
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_stores() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MAX_STORES.p(),
        string_view::of(c"generators.ProtoAssignSeq.max_stores"),
        1e01,
        1.0,
        64.0,
        string_view::of(c"most stores to the prototype in a row"),
    );
}

pub static PROTO_ASSIGN_SEQ_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_pool_size() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_POOL_SIZE.p(),
        string_view::of(c"generators.ProtoAssignSeq.pool_size"),
        6.0,
        1.0,
        8.0,
        string_view::of(c"property names in the shared pool"),
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_params() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MAX_PARAMS.p(),
        string_view::of(c"generators.ProtoAssignSeq.max_params"),
        2.0,
        0.0,
        8.0,
        string_view::of(
            c"most parameters of the containing function and of the function that gets the prototype stores",
        ),
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_statements() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ProtoAssignSeq.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in each body of the template"),
    );
}

pub static PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_super_class_chance() {
    Tunable::construct(
        PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE.p(),
        string_view::of(c"generators.ProtoAssignSeq.super_class_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a class extends a visible class or a builtin constructor"),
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let pool = Tunable::as_int(PROTO_ASSIGN_SEQ_POOL_SIZE.p());
    let max_statements = Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_STATEMENTS.p());
    let outer_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    rt::object!(o_ctx = GenContext::nested(ctx, true, false, false, false));
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        outer_params = CodeGen::parameters(
            cg,
            o_ctx,
            Random::range(r, 0, Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_PARAMS.p()) as isize) as i32,
            string_view::of(c"a"),
            std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
            std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
        )
    );
    let mut o_cg = CodeGen::new(o_ctx);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        outer = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    // V8CommonProfile.swift:1225-1241.
    let fn_ = Builder::fresh_name((*ctx).builder, string_view::of(c"g"));
    let kind = Random::index(r, 6);
    if kind == 5 {
        let mut super_class: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::chance(r, Tunable::call(PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE.p())) {
            super_class = CodeGen::variable(&raw mut o_cg, JsType::Class) as *mut Expression;
            if super_class.is_null() {
                super_class = id(
                    t,
                    string_view::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"Object".as_ptr(),
                            c"Array".as_ptr(),
                            c"Error".as_ptr(),
                            c"Map".as_ptr(),
                            c"Promise".as_ptr(),
                            c"Uint8Array".as_ptr(),
                        ]),
                    )),
                ) as *mut Expression;
            }
        }
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            members = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        let fields = Random::small_count(r, max_statements, 0.5);
        for _ in 0..fields {
            rt::object!(f_ctx = GenContext::nested(o_ctx, true, true, false, false));
            (*f_ctx).syntax.strict = true;
            (*f_ctx).syntax.in_class_field = true;
            (*f_ctx).syntax.has_arguments = false;
            (*f_ctx).syntax.in_method = true;
            let mut f_cg = CodeGen::new(f_ctx);
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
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
                vector<*mut Statement, allocator<*mut Statement>>,
                m_body = CodeGen::body(&raw mut m_cg, m_ctx, body_size(r, max_statements))
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                m_body,
                return_(t, CodeGen::value(&raw mut m_cg, JsType::Unknown, 1)) as *mut Statement,
            );
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut members,
                class_method(
                    t,
                    pool_name(r, pool),
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(m_body)).0,
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    false,
                ) as *mut Node,
            );
        }
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut outer,
            class_decl(
                t,
                fn_,
                super_class,
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut members)).0,
            ) as *mut Statement,
        );
        GenContext::declare(o_ctx, fn_, JsType::Class, true);
    } else {
        let is_arrow = kind == 1;
        let is_generator = kind == 2;
        let is_async = kind == 3;
        rt::object!(g_ctx = GenContext::nested(o_ctx, true, is_arrow, is_async, is_generator));
        rt::object!(
            vector<*mut Expression, allocator<*mut Expression>>,
            params = CodeGen::parameters(
                &raw mut o_cg,
                g_ctx,
                Random::range(r, 0, Tunable::as_int(PROTO_ASSIGN_SEQ_MAX_PARAMS.p()) as isize) as i32,
                string_view::of(c"a"),
                std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
                std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
            )
        );
        let mut g_cg = CodeGen::new(g_ctx);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        if kind == 4 {
            // A constructor stores to `this` (V8CommonProfile.swift:1235).
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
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
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::body(t_2.p(), &raw mut g_cg, g_ctx, body_size(r, max_statements));
            push_all(&raw mut body, t_2.live());
        }
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            return_(t, CodeGen::value(&raw mut g_cg, JsType::Unknown, 1)) as *mut Statement,
        );
        if is_arrow {
            let arrow = ast_builder::arrow(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
                false,
            );
            vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
                &raw mut (*arrow).base_function_data.params,
                params,
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut outer,
                const_(t, fn_, arrow as *mut Expression) as *mut Statement,
            );
            GenContext::declare(o_ctx, fn_, JsType::Function, true);
        } else {
            let decl = function_decl(
                t,
                fn_,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
                is_async,
                is_generator,
            );
            vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
                &raw mut (*decl).base_function_data.params,
                params,
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(&raw mut outer, decl as *mut Statement);
            GenContext::declare(o_ctx, fn_, if kind == 4 { JsType::Class } else { JsType::Function }, false);
        }
    }
    // V8CommonProfile.swift:1242-1253. Arrows and async functions have no
    // prototype, so the stores then go to a new object.
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut outer,
        CodeGen::declare(
            &raw mut o_cg,
            member(t, id(t, fn_) as *mut Expression, string_view::of(c"prototype")) as *mut Expression,
            JsType::Unknown,
            string_view::of(c"proto"),
        ),
    );
    if kind == 1 || kind == 3 {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut outer,
            CodeGen::stmt(
                &raw mut o_cg,
                assign(
                    t,
                    member(t, id(t, fn_) as *mut Expression, string_view::of(c"prototype")) as *mut Expression,
                    object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    {
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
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
            initializer_list::of(&[JsType::Number, JsType::String, JsType::Boolean, JsType::BigInt, JsType::Nullish]),
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut outer,
            CodeGen::stmt(
                &raw mut o_cg,
                assign(
                    t,
                    member(
                        t,
                        member(t, id(t, fn_) as *mut Expression, string_view::of(c"prototype")) as *mut Expression,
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
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::body(t_2.p(), &raw mut o_cg, o_ctx, Random::small_count(r, max_statements, 0.5));
        push_all(&raw mut outer, t_2.live());
    }
    {
        rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
        rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::declare_guarded(
            t_3.p(),
            &raw mut o_cg,
            make(t, id(t, fn_) as *mut Expression, {
                CodeGen::arguments_i32(t_2.p(), &raw mut o_cg, 0, 2);
                t_2.live()
            }) as *mut Expression,
            JsType::Object,
            string_view::of(c"o"),
        );
        push_all(&raw mut outer, t_3.live());
    }
    {
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::body(t_2.p(), &raw mut o_cg, o_ctx, Random::small_count(r, max_statements, 0.5));
        push_all(&raw mut outer, t_2.live());
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut outer,
        return_(t, CodeGen::value(&raw mut o_cg, JsType::Unknown, 1)) as *mut Statement,
    );
    let decl = function_decl(
        t,
        outer_name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut outer)).0,
        false,
        false,
    );
    let outer_arity = vector::<*mut Expression, allocator<*mut Expression>>::size(outer_params);
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*decl).base_function_data.params,
        outer_params,
    );
    push(out, decl as *mut Statement);
    GenContext::declare(ctx, outer_name, JsType::Function, false);
    // V8CommonProfile.swift:1263-1264.
    {
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
        CodeGen::declare_guarded(
            t_2.p(),
            cg,
            CodeGen::call_with_arguments(cg, id(t, outer_name) as *mut Expression, outer_arity as i32)
                as *mut Expression,
            JsType::Unknown,
            string_view::of(c"r"),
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
        string_view::of(c"generators.MapTransitionFocus.min_steps"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"fewest focused steps in the block"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_steps() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_STEPS.p(),
        string_view::of(c"generators.MapTransitionFocus.max_steps"),
        1e01,
        1.0,
        64.0,
        string_view::of(c"most focused steps in the block"),
    );
}

pub static MAP_TRANSITION_FOCUS_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_pool_size() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_POOL_SIZE.p(),
        string_view::of(c"generators.MapTransitionFocus.pool_size"),
        6.0,
        1.0,
        8.0,
        string_view::of(c"property names in the shared pool"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_extra_props() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS.p(),
        string_view::of(c"generators.MapTransitionFocus.max_extra_props"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"properties of a new object after the first one"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_stores() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_STORES.p(),
        string_view::of(c"generators.MapTransitionFocus.max_stores"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most stores in one store step"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAKER_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_maker_calls() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAKER_CALLS.p(),
        string_view::of(c"generators.MapTransitionFocus.maker_calls"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"objects made by each object maker, constructor or class"),
    );
}

pub static MAP_TRANSITION_FOCUS_LOOP_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_loop_count() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_LOOP_COUNT.p(),
        string_view::of(c"generators.MapTransitionFocus.loop_count"),
        1e02,
        1.0,
        1e04,
        string_view::of(c"iterations of the loop that calls a function with objects"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_statements() {
    Tunable::construct(
        MAP_TRANSITION_FOCUS_MAX_STATEMENTS.p(),
        string_view::of(c"generators.MapTransitionFocus.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in a function of the block"),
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let pool = Tunable::as_int(MAP_TRANSITION_FOCUS_POOL_SIZE.p());
    let max_statements = Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_STATEMENTS.p());
    rt::scoped!(vector<string_view, allocator<string_view>>, objects = vector::<string_view, allocator<string_view>>::new());
    // Property names "a" and up to max_extra_props names more, without
    // duplicates (V8CommonProfile.swift:430-446).
    let names = move |ret: *mut vector<string_view, allocator<string_view>>| {
        *ret = vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
            string_view::of(c"a"),
        ]));
        let _result = rt::guard(ret);
        let extra = Random::small_count(r, Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS.p()), 0.7);
        for _ in 0..extra {
            let name = pool_name(r, pool);
            if eq_wrap_iter::<string_view>(
                find_wrap_iter_3::<*mut string_view, string_view>(
                    vector::<string_view, allocator<string_view>>::begin_mut(ret),
                    vector::<string_view, allocator<string_view>>::end_mut(ret),
                    &raw const name,
                ),
                vector::<string_view, allocator<string_view>>::end_mut(ret),
            ) {
                vector::<string_view, allocator<string_view>>::push_back_copy(ret, name);
            }
        }
        core::mem::forget(_result);
    };
    // A literal of `names` with values that `vcg` makes.
    let literal = move |vcg: *mut CodeGen| -> *mut ObjectExpression {
        rt::scoped!(vector<*mut Node, allocator<*mut Node>>, props = vector::<*mut Node, allocator<*mut Node>>::new());
        {
            let mut range = rt::room!(vector<string_view, allocator<string_view>>);
            names(&raw mut range);
            let _range = rt::guard(&raw mut range);
            for name in rt::values(
                vector::<string_view, allocator<string_view>>::begin_mut(&raw mut range).__i,
                vector::<string_view, allocator<string_view>>::end_mut(&raw mut range).__i,
            ) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut props,
                    prop(t, name, CodeGen::value(vcg, JsType::Unknown, 1)) as *mut Node,
                );
            }
        }
        object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut props)).0)
    };
    let some_object = {
        let objects = &raw mut objects;
        move || -> *mut Expression {
            if vector::<string_view, allocator<string_view>>::empty(objects) {
                return std::ptr::null_mut::<Expression>();
            }
            id(t, *Random::pick_mut::<string_view>(r, objects)) as *mut Expression
        }
    };
    // `count` objects from `new C()` or `maker()`.
    let make_objects = {
        let objects = &raw mut objects;
        move |fn_: string_view, construct: bool, arity: i32| {
            let count = Tunable::as_int(MAP_TRANSITION_FOCUS_MAKER_CALLS.p());
            for _ in 0..count {
                let call: *mut Expression = {
                    rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    if construct {
                        make(t, id(t, fn_) as *mut Expression, {
                            CodeGen::arguments_i32(t_3.p(), cg, 0, arity);
                            t_3.live()
                        }) as *mut Expression
                    } else {
                        ast_builder::call(t, id(t, fn_) as *mut Expression, {
                            CodeGen::arguments_i32(t_2.p(), cg, 0, arity);
                            t_2.live()
                        }) as *mut Expression
                    }
                };
                push(out, CodeGen::declare(cg, call, JsType::Object, string_view::of(c"o")));
                vector::<string_view, allocator<string_view>>::push_back_move(objects, last_declared(ctx));
            }
        }
    };
    let min_steps = Tunable::as_int(MAP_TRANSITION_FOCUS_MIN_STEPS.p());
    let steps = Random::range(
        r,
        min_steps as isize,
        min_steps.max(Tunable::as_int(MAP_TRANSITION_FOCUS_MAX_STEPS.p())) as isize,
    ) as i32;
    rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::with_first_first::<*const f64, *const f64>(begin_const::<f64, 9>(MAP_TRANSITION_STEP_WEIGHTS.p()), end_const::<f64, 9>(MAP_TRANSITION_STEP_WEIGHTS.p())));
    for _ in 0..steps {
        let mut kind = Random::weighted(r, &raw const weights);
        // Loads, stores and defineProperty need an object of the block.
        if vector::<string_view, allocator<string_view>>::empty(&raw const objects) && kind >= 5 && kind <= 7 {
            kind = 1;
        }
        match kind {
            0 => {
                // A primitive value (V8CommonProfile.swift:449-463).
                let type_ = Random::pick_initializer_list::<JsType>(
                    r,
                    initializer_list::of(&[JsType::Number, JsType::Number, JsType::String]),
                );
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        if matches!(type_, JsType::String) { CodeGen::string(cg) } else { CodeGen::number(cg) },
                        type_,
                        string_view::of(c"v"),
                    ),
                );
            }
            1 => {
                // An object literal (:464-471).
                push(out, CodeGen::declare(cg, literal(cg) as *mut Expression, JsType::Object, string_view::of(c"o")));
                vector::<string_view, allocator<string_view>>::push_back_move(&raw mut objects, last_declared(ctx));
            }
            2 => {
                // An object maker called several times (:472-483).
                let fn_ = Builder::fresh_name((*ctx).builder, string_view::of(c"mk"));
                rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
                rt::object!(
                    vector<*mut Expression, allocator<*mut Expression>>,
                    params = CodeGen::parameters(
                        cg,
                        f_ctx,
                        Random::index(r, 3) as i32,
                        string_view::of(c"a"),
                        std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
                        std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
                    )
                );
                let arity = vector::<*mut Expression, allocator<*mut Expression>>::size(params) as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                let decl = function_decl(
                    t,
                    fn_,
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(
                            &[return_(t, literal(&raw mut f_cg) as *mut Expression) as *mut Statement],
                        ),
                    ))
                    .0,
                    false,
                    false,
                );
                vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
                    &raw mut (*decl).base_function_data.params,
                    params,
                );
                push(out, decl as *mut Statement);
                GenContext::declare(ctx, fn_, JsType::Function, false);
                make_objects(fn_, false, arity);
            }
            3 => {
                // A constructor function that stores to `this` (:484-496).
                let fn_ = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
                rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
                rt::object!(
                    vector<*mut Expression, allocator<*mut Expression>>,
                    params = CodeGen::parameters(
                        cg,
                        f_ctx,
                        Random::index(r, 3) as i32,
                        string_view::of(c"a"),
                        std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
                        std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
                    )
                );
                let arity = vector::<*mut Expression, allocator<*mut Expression>>::size(params) as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                rt::scoped!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    body = vector::<*mut Statement, allocator<*mut Statement>>::new()
                );
                {
                    let mut range = rt::room!(vector<string_view, allocator<string_view>>);
                    names(&raw mut range);
                    let _range = rt::guard(&raw mut range);
                    for name in rt::values(
                        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut range).__i,
                        vector::<string_view, allocator<string_view>>::end_mut(&raw mut range).__i,
                    ) {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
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
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
                    false,
                    false,
                );
                vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
                    &raw mut (*decl).base_function_data.params,
                    params,
                );
                push(out, decl as *mut Statement);
                GenContext::declare(ctx, fn_, JsType::Class, false);
                make_objects(fn_, true, arity);
            }
            4 => {
                // A class with instance fields, sometimes a subclass (:497-511).
                let fn_ = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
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
                rt::scoped!(
                    vector<*mut Node, allocator<*mut Node>>,
                    members = vector::<*mut Node, allocator<*mut Node>>::new()
                );
                {
                    let mut range = rt::room!(vector<string_view, allocator<string_view>>);
                    names(&raw mut range);
                    let _range = rt::guard(&raw mut range);
                    for name in rt::values(
                        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut range).__i,
                        vector::<string_view, allocator<string_view>>::end_mut(&raw mut range).__i,
                    ) {
                        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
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
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut members)).0,
                    ) as *mut Statement,
                );
                GenContext::declare(ctx, fn_, JsType::Class, true);
                // A visible class can need arguments, so these objects are guarded.
                let count = Tunable::as_int(MAP_TRANSITION_FOCUS_MAKER_CALLS.p());
                for _ in 0..count {
                    {
                        rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                        rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
                        CodeGen::declare_guarded(
                            t_3.p(),
                            cg,
                            make(t, id(t, fn_) as *mut Expression, {
                                *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::new();
                                t_2.live()
                            }) as *mut Expression,
                            JsType::Object,
                            string_view::of(c"o"),
                        );
                        push_all(out, t_3.live());
                    }
                    vector::<string_view, allocator<string_view>>::push_back_move(&raw mut objects, last_declared(ctx));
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
                                member(t, some_object(), pool_name(r, pool)) as *mut Expression,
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
                        member(t, some_object(), pool_name(r, pool)) as *mut Expression,
                        JsType::Unknown,
                        string_view::of(c"v"),
                    ),
                );
            }
            7 => {
                // Object.defineProperty with random flags (:525-531).
                rt::scoped!(
                    vector<*mut Node, allocator<*mut Node>>,
                    props = vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                        prop(t, string_view::of(c"value"), CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node
                    ]))
                );
                {
                    let mut t_2 = rt::room!([*const i8; 3]);
                    *(&raw mut t_2 as *mut *const i8) = c"writable".as_ptr();
                    *(&raw mut t_2 as *mut *const i8).add(1) = c"enumerable".as_ptr();
                    *(&raw mut t_2 as *mut *const i8).add(2) = c"configurable".as_ptr();
                    let mut range = initializer_list::<*const i8>::of(&raw mut t_2);
                    for at_4 in rt::each(range.begin(), range.end()) {
                        let flag = string_view::from_s(*at_4);
                        if Random::coin(r) {
                            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                                &raw mut props,
                                prop(t, flag, bool_(t, Random::coin(r)) as *mut Expression) as *mut Node,
                            );
                        }
                    }
                }
                // A non-configurable property can make a later redefinition throw.
                push(
                    out,
                    guarded(
                        ctx,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[CodeGen::stmt(
                                cg,
                                call_method(
                                    t,
                                    id(t, string_view::of(c"Object")) as *mut Expression,
                                    string_view::of(c"defineProperty"),
                                    &mut rt::scoped(
                                        vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                            initializer_list::of(&[
                                                some_object(),
                                                str_(t, pool_name(r, pool)) as *mut Expression,
                                                object(
                                                    t,
                                                    &mut rt::scoped(
                                                        vector::<*mut Node, allocator<*mut Node>>::new_move(
                                                            &raw mut props,
                                                        ),
                                                    )
                                                    .0,
                                                ) as *mut Expression,
                                            ]),
                                        ),
                                    )
                                    .0,
                                ) as *mut Expression,
                            )]),
                        ))
                        .0,
                    ),
                );
            }
            _ => {
                // A function with object parameters, called in a loop (:532-571).
                let fn_ = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
                let p0 = Builder::fresh_name((*ctx).builder, string_view::of(c"a"));
                let p1 = Builder::fresh_name((*ctx).builder, string_view::of(c"a"));
                rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
                GenContext::declare(f_ctx, p1, JsType::Object, false);
                GenContext::declare(f_ctx, p0, JsType::Object, false);
                let mut f_cg = CodeGen::new(f_ctx);
                rt::object!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    body = CodeGen::body(&raw mut f_cg, f_ctx, body_size(r, max_statements))
                );
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    body,
                    return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
                );
                push(
                    out,
                    function_decl(
                        t,
                        fn_,
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                            initializer_list::of(&[p0, p1]),
                        ))
                        .0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                        false,
                        false,
                    ) as *mut Statement,
                );
                GenContext::declare(ctx, fn_, JsType::Function, false);
                let object_arg = move || -> *mut Expression {
                    let o: *mut Expression = some_object();
                    if !o.is_null() { o } else { literal(cg) as *mut Expression }
                };
                let i = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
                let call = CodeGen::stmt(
                    cg,
                    ast_builder::call(
                        t,
                        id(t, fn_) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::<*mut Expression>::of(&[object_arg(), object_arg()]),
                        ))
                        .0,
                    ) as *mut Expression,
                );
                push(
                    out,
                    counted_loop(
                        t,
                        i,
                        num(t, Tunable::as_int(MAP_TRANSITION_FOCUS_LOOP_COUNT.p()) as f64) as *mut Expression,
                        block(
                            t,
                            &mut rt::scoped(
                                vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                                    initializer_list::of(&[guarded(
                                        ctx,
                                        &mut rt::scoped(
                                            vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                                                initializer_list::of(&[call]),
                                            ),
                                        )
                                        .0,
                                    )]),
                                ),
                            )
                            .0,
                        ) as *mut Statement,
                    ) as *mut Statement,
                );
            }
        }
    }
    // V8CommonProfile.swift:600-603.
    for o in rt::values(
        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut objects).__i,
        vector::<string_view, allocator<string_view>>::end_mut(&raw mut objects).__i,
    ) {
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    string_view::of(c"HeapObjectVerify"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, o) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
    }
    true
}

// --- JsonRoundTrip ----------------------------------------------------------

pub static JSON_ROUND_TRIP_MAX_PAYLOADS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_payloads() {
    Tunable::construct(
        JSON_ROUND_TRIP_MAX_PAYLOADS.p(),
        string_view::of(c"generators.JsonRoundTrip.max_payloads"),
        5.0,
        1.0,
        16.0,
        string_view::of(c"most values given to JSON.stringify"),
    );
}

pub static JSON_ROUND_TRIP_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_variable_chance() {
    Tunable::construct(
        JSON_ROUND_TRIP_VARIABLE_CHANCE.p(),
        string_view::of(c"generators.JsonRoundTrip.variable_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability to stringify a visible variable rather than a new value"),
    );
}

pub static JSON_ROUND_TRIP_CHANGE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_change_chance() {
    Tunable::construct(
        JSON_ROUND_TRIP_CHANGE_CHANCE.p(),
        string_view::of(c"generators.JsonRoundTrip.change_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that a JSON text gets a one-character change"),
    );
}

pub static JSON_ROUND_TRIP_PARSES_PER_PAYLOAD: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_parses_per_payload() {
    Tunable::construct(
        JSON_ROUND_TRIP_PARSES_PER_PAYLOAD.p(),
        string_view::of(c"generators.JsonRoundTrip.parses_per_payload"),
        2.0,
        1.0,
        8.0,
        string_view::of(c"JSON.parse calls for each JSON text"),
    );
}

pub static JSON_ROUND_TRIP_DATA_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_data_chance() {
    Tunable::construct(JSON_ROUND_TRIP_DATA_CHANCE.p(), string_view::of(c"generators.JsonRoundTrip.data_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a new value is plain data (objects, arrays, numbers, strings, booleans and null) that JSON can represent"));
}

pub static JSON_ROUND_TRIP_MAX_DATA_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_data_depth() {
    Tunable::construct(
        JSON_ROUND_TRIP_MAX_DATA_DEPTH.p(),
        string_view::of(c"generators.JsonRoundTrip.max_data_depth"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"deepest nesting of objects and arrays in plain data"),
    );
}

pub static JSON_ROUND_TRIP_MAX_DATA_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_data_elements() {
    Tunable::construct(
        JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p(),
        string_view::of(c"generators.JsonRoundTrip.max_data_elements"),
        4.0,
        0.0,
        16.0,
        string_view::of(c"most properties or elements of an object or array in plain data (geometric)"),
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
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            let n = Random::small_count(r, Tunable::as_int(JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p()), 0.7);
            for _ in 0..n {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut elements,
                    json_data(cg, depth.wrapping_add(1)),
                );
            }
            array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut elements)).0,
            ) as *mut Expression
        }
        _ => {
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                props = vector::<*mut Node, allocator<*mut Node>>::new()
            );
            let n = Random::small_count(r, Tunable::as_int(JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p()), 0.7);
            for _ in 0..n {
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut props,
                    prop(t, pool_name(r, n.wrapping_add(1)), json_data(cg, depth.wrapping_add(1))) as *mut Node,
                );
            }
            object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut props)).0)
                as *mut Expression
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let json = move || id(t, string_view::of(c"JSON"));
    rt::scoped!(vector<string_view, allocator<string_view>>, texts = vector::<string_view, allocator<string_view>>::new());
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
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            rt::temp!(t_4, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::declare_guarded(
                t_4.p(),
                cg,
                call_method(t, json() as *mut Expression, string_view::of(c"stringify"), {
                    t_2 = [value];
                    *t_3.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::<*mut Expression>::of(&raw const t_2),
                    );
                    t_3.live()
                }) as *mut Expression,
                JsType::String,
                string_view::of(c"json"),
            );
            push_all(out, t_4.live());
        }
        vector::<string_view, allocator<string_view>>::push_back_move(&raw mut texts, last_declared(ctx));
    }
    // ProgramTemplates.swift:511-554. Fuzzilli calls a helper function. This
    // port changes the text in place: the index is floor(fraction * length).
    for text in rt::each(
        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut texts).__i,
        vector::<string_view, allocator<string_view>>::end_mut(&raw mut texts).__i,
    ) {
        if !Random::chance(r, Tunable::call(JSON_ROUND_TRIP_CHANGE_CHANCE.p())) {
            continue;
        }
        push(
            out,
            CodeGen::declare(
                cg,
                call_method(
                    t,
                    id(t, string_view::of(c"Math")) as *mut Expression,
                    string_view::of(c"floor"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[binary(
                            t,
                            BinaryOp::Mul,
                            num(t, Random::double(r)) as *mut Expression,
                            member(t, id(t, *text) as *mut Expression, string_view::of(c"length")) as *mut Expression,
                        ) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
                JsType::Number,
                string_view::of(c"i"),
            ),
        );
        let index = last_declared(ctx);
        let prefix = call_method(
            t,
            id(t, *text) as *mut Expression,
            string_view::of(c"substring"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[num(t, 0.0) as *mut Expression, id(t, index) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression;
        let changed = call_method(
            t,
            id(t, string_view::of(c"String")) as *mut Expression,
            string_view::of(c"fromCharCode"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[binary(
                    t,
                    BinaryOp::BitXor,
                    call_method(
                        t,
                        id(t, *text) as *mut Expression,
                        string_view::of(c"charCodeAt"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[id(t, index) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                    num(t, Random::range(r, 1, 127) as f64) as *mut Expression,
                ) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression;
        let suffix = call_method(
            t,
            id(t, *text) as *mut Expression,
            string_view::of(c"substring"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[binary(
                    t,
                    BinaryOp::Add,
                    id(t, index) as *mut Expression,
                    num(t, 1.0) as *mut Expression,
                ) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression;
        // An undefined text (stringify threw) makes these calls throw.
        {
            rt::temp!(t_4, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::declare_guarded(
                t_4.p(),
                cg,
                binary(t, BinaryOp::Add, binary(t, BinaryOp::Add, prefix, changed) as *mut Expression, suffix)
                    as *mut Expression,
                JsType::String,
                string_view::of(c"json"),
            );
            push_all(out, t_4.live());
        }
        *text = last_declared(ctx);
    }
    // ProgramTemplates.swift:556-562.
    let parses = (vector::<string_view, allocator<string_view>>::size(&raw const texts) as i32)
        .wrapping_mul(Tunable::as_int(JSON_ROUND_TRIP_PARSES_PER_PAYLOAD.p()));
    for _ in 0..parses {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            rt::temp!(t_4, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::declare_guarded(
                t_4.p(),
                cg,
                call_method(t, json() as *mut Expression, string_view::of(c"parse"), {
                    t_2 = [id(t, *Random::pick_mut::<string_view>(r, &raw mut texts)) as *mut Expression];
                    *t_3.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::<*mut Expression>::of(&raw const t_2),
                    );
                    t_3.live()
                }) as *mut Expression,
                JsType::Unknown,
                string_view::of(c"v"),
            );
            push_all(out, t_4.live());
        }
    }
    true
}

/// Fuzzilli's program templates (V8CommonProfile.swift, ProgramTemplates.swift)
/// as generators with a low weight.
pub unsafe fn template_generators(ret: *mut vector<ShapesGenerator, allocator<ShapesGenerator>>) {
    *ret = vector::<ShapesGenerator, allocator<ShapesGenerator>>::from_initializer_list(initializer_list::of(&[ShapesGenerator { name: c"RegExpPaths".as_ptr(), description: c"regexp with an edge-case lastIndex and Symbol methods, called on the fast path and under %SetForceSlowPath(true)".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_regexp_paths) }, ShapesGenerator { name: c"SerializerRoundTrip".as_ptr(), description: c"d8.serializer.serialize(v), change one byte, d8.serializer.deserialize(buf)".as_ptr(), weight: 0.4, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_serializer_round_trip) }, ShapesGenerator { name: c"FastApiCall".as_ptr(), description: c"function calling a d8.test.FastCAPI method with typed arguments, prepared and optimized".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_fast_api_call) }, ShapesGenerator { name: c"HomomorphicFeedback".as_ptr(), description: c"objects {p: v}.c = v .q = v from a small name pool, f(o) loads o.c, warm-up, optimize, call on all objects".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_homomorphic_feedback) }, ShapesGenerator { name: c"ProtoAssignSeq".as_ptr(), description: c"fresh function or class with a row of g.prototype.a = v stores and a guarded new g() inside a called function".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_proto_assign_seq) }, ShapesGenerator { name: c"MapTransitionFocus".as_ptr(), description: c"objects, makers, constructors and classes over names a-f, loads, stores, defineProperty, then %HeapObjectVerify(o)".as_ptr(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_map_transition_focus) }, ShapesGenerator { name: c"JsonRoundTrip".as_ptr(), description: c"JSON.stringify(v), sometimes one character changed, guarded JSON.parse of the texts".as_ptr(), weight: 0.4, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_json_round_trip) }]));
}
