// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/template_generators.cc

use std::marker::PhantomData;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, binary, block, bool_, call, call_method, class_decl, class_field, class_method,
    const_, counted_loop, for_of, function, function_decl, id, index, let_, make, member, native, null, num, object,
    prop, return_, spread, str_, this_, try_, undefined,
};
use crate::experimental::redline::core_::builder::js_type;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, Expression, Identifier, MethodKind, Node, ObjectExpression, Statement, VariableKind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::lib::algorithm::find_ptr_wrap_iter_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin, end, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn t(ctx: Ptr<GenContext>) -> Ptr<Tree> { ctx.tree() }

pub unsafe fn push(out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, s: Ptr<Statement>) {
    out.push_back_copy(s);
}

pub unsafe fn push_all(
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    out.insert_copy_with_last(__wrap_iter::from_ptr(out.end_mut()), statements.begin(), statements.end());
}

/// The name that the last cg.Declare() or cg.declare_guarded() registered.
pub unsafe fn last_declared(ctx: Ptr<GenContext>) -> string_view { ctx.visible.front().name }

/// `try { body } catch (e) {}` with a fresh name for the exception.
pub unsafe fn guarded(
    ctx: Ptr<GenContext>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<Statement> {
    try_(
        t(ctx),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        ctx.builder.fresh_name(string_view::of(c"e")),
        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
        Ptr::null(),
    )
    .cast()
}

/// At least one statement, and at most `max` statements.
pub unsafe fn body_size(r: Ptr<Random>, max: i32) -> i32 {
    1i32.wrapping_add(r.small_count(max.wrapping_sub(1).max(0), 0.5))
}

/// `Symbol.<name>`.
pub unsafe fn well_known_symbol(t: Ptr<Tree>, name: string_view) -> Ptr<Expression> {
    member(t, id(t, string_view::of(c"Symbol")).cast(), name).cast()
}

/// A name from the first `size` names of a small shared pool, like Fuzzilli's
/// custom property names (JavaScriptEnvironment.swift:307). Objects that use
/// names of one small pool often share maps and transitions.
pub unsafe fn pool_name(r: Ptr<Random>, size: i32) -> string_view {
    let pool_size = rt::len(POOL_NAME_POOL.p()) as i32;
    *POOL_NAME_POOL.p().cast::<string_view>().add(r.index(rt::clamp(size, 1i32, pool_size) as usize))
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
    REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE.p().construct(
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
    REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE.p().construct(
        string_view::of(c"generators.RegExpPaths.two_byte_subject_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the subject is the fixed two-byte string"),
    );
}

pub static REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_spread_match_all_chance() {
    REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE.p().construct(
        string_view::of(c"generators.RegExpPaths.spread_match_all_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the iterator of Symbol.matchAll is spread into an array"),
    );
}

pub static REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_split_numeric_limit_chance() {
    REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE.p().construct(
        string_view::of(c"generators.RegExpPaths.split_numeric_limit_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that the limit of Symbol.split is undefined or an integer rather than a string"),
    );
}

pub static REGEXP_PATHS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_paths_max_statements() {
    REGEXP_PATHS_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.RegExpPaths.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements after the regexp call, and in a replacer function"),
    );
}

/// The replacement argument of Symbol.replace (V8CommonProfile.swift:713-738):
/// a string, a pattern with `$` substitutions or a function.
pub unsafe fn regexp_replacement(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    match r.index(3) {
        0 => return cg.string(),
        1 => {
            return str_(
                t,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"X".p(),
                    c"$1$2$3".p(),
                    c"$$$&$`$' $1".p(),
                ]))),
            )
            .cast();
        }
        _ => {}
    }
    match r.index(3) {
        0 => {
            return arrow_expr(
                t,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                str_(t, string_view::of(c"X")).cast(),
                false,
            )
            .cast();
        }
        1 => {
            return arrow_expr(
                t,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                num(t, 42.0).cast(),
                false,
            )
            .cast();
        }
        _ => {}
    }
    // A replacer with five parameters and a generated body.
    rt::object!(GenContext, nested = ctx.nested(true, true, false, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..5i32 {
        params.push_back_move(ctx.builder.fresh_name(string_view::of(c"a")));
        nested.declare(*params.back_mut(), js_type::UNKNOWN, false);
    }
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, body_size(r, REGEXP_PATHS_MAX_STATEMENTS.p().as_int()))
    );
    body.push_back_move(return_(t, inner.value(js_type::UNKNOWN, 1)).cast());
    arrow(
        t,
        Ptr::to(&mut rt::scoped(vector::new_move(params.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
    )
    .cast()
}

/// One call of a regexp method on `re` (V8CommonProfile.swift:687-773).
pub unsafe fn regexp_method_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    re: string_view,
    subject: string_view,
) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    let symbol_call =
        move |symbol: string_view, args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>| -> Ptr<Expression> {
            args.insert(__wrap_iter::from_ptr(args.begin_mut()), Ptr::to(&mut id(t, subject).cast()));
            call(
                t,
                index(t, id(t, re).cast(), well_known_symbol(t, symbol)).cast(),
                Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
            )
            .cast()
        };
    match r.index(7) {
        0 => call_method(
            t,
            id(t, re).cast(),
            string_view::of(c"exec"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, subject).cast()]))).0),
        )
        .cast(),
        1 => symbol_call(
            string_view::of(c"match"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        ),
        2 => {
            let it: Ptr<Expression> = symbol_call(
                string_view::of(c"matchAll"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            );
            if r.chance(REGEXP_PATHS_SPREAD_MATCH_ALL_CHANCE.p().call()) {
                return array(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(t, it).cast()]))).0,
                    ),
                )
                .cast();
            }
            it
        }
        3 => symbol_call(
            string_view::of(c"replace"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[regexp_replacement(ctx, cg)]))).0,
            ),
        ),
        4 => symbol_call(
            string_view::of(c"search"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        ),
        5 => {
            let limit: Ptr<Expression> = if !r.chance(REGEXP_PATHS_SPLIT_NUMERIC_LIMIT_CHANCE.p().call()) {
                str_(t, string_view::of(c"not a number")).cast()
            } else if r.coin() {
                undefined(t).cast()
            } else {
                cg.integer()
            };
            symbol_call(
                string_view::of(c"split"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[limit]))).0),
            )
        }
        _ => call_method(
            t,
            id(t, re).cast(),
            string_view::of(c"test"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, subject).cast()]))).0),
        )
        .cast(),
    }
}

/// Fuzzilli's V8RegExpFuzzer (V8CommonProfile.swift:644-792). A function makes
/// a regexp, sets an edge-case lastIndex and calls one regexp method in a try
/// block. The program calls the function twice on the fast path. Then it calls
/// the function once more under %SetForceSlowPath(true).
pub unsafe fn gen_regexp_paths(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let fn_name = ctx.builder.fresh_name(string_view::of(c"f"));
    rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    let re = ctx.builder.fresh_name(string_view::of(c"re"));
    body.push_back_move(const_(t, re, f_cg.regexp()).cast());
    f_ctx.declare(re, js_type::REGEXP, true);
    // V8CommonProfile.swift:654-675.
    let last_index: Ptr<Expression> = if r.chance(REGEXP_PATHS_EDGE_LAST_INDEX_CHANCE.p().call()) {
        num(t, *LAST_INDEX.p().cast::<f64>().add(r.index(rt::len(LAST_INDEX.p())))).cast()
    } else {
        match r.index(3) {
            0 => undefined(t).cast(),
            1 => id(t, string_view::of(c"NaN")).cast(),
            _ => str_(t, string_view::of(c"Not a Number")).cast(),
        }
    };
    body.push_back_move(
        f_cg.stmt(
            assign(t, member(t, id(t, re).cast(), string_view::of(c"lastIndex")).cast(), last_index, AssignOp::Assign)
                .cast(),
        ),
    );
    // V8CommonProfile.swift:646 and :677-683.
    let subject = ctx.builder.fresh_name(string_view::of(c"s"));
    let subject_value: Ptr<Expression> = if r.chance(REGEXP_PATHS_TWO_BYTE_SUBJECT_CHANCE.p().call()) {
        str_(t, string_view::of(c"f💩ba☃")).cast()
    } else {
        f_cg.value(js_type::STRING, 1)
    };
    body.push_back_move(const_(t, subject, subject_value).cast());
    f_ctx.declare(subject, js_type::STRING, true);
    let result = ctx.builder.fresh_name(string_view::of(c"r"));
    body.push_back_move(let_(t, result, null(t).cast()).cast());
    body.push_back_move(guarded(
        ctx,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[f_cg.stmt(
                assign(t, id(t, result).cast(), regexp_method_call(f_ctx, f_cg.p(), re, subject), AssignOp::Assign)
                    .cast(),
            )])))
            .0,
        ),
    ));
    f_ctx.declare(result, js_type::UNKNOWN, false);
    // V8CommonProfile.swift:778-780.
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = f_cg.body(f_ctx, body_size(r, REGEXP_PATHS_MAX_STATEMENTS.p().as_int()))
        );
        push_all(body.p(), t_2);
    }
    body.push_back_move(return_(t, id(t, result).cast()).cast());
    push(
        out,
        function_decl(
            t,
            fn_name,
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(fn_name, js_type::FUNCTION, false);
    // V8CommonProfile.swift:783-789. The calls are guarded, so that the slow
    // path is always switched off again.
    for _ in 0..2i32 {
        let a = id(t, fn_name).cast::<Expression>();
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_3 = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = cg.declare_guarded(call(t, a, t_3.p()).cast(), js_type::UNKNOWN, string_view::of(c"r"))
        );
        push_all(out, t_2);
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"SetForceSlowPath"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[bool_(t, true).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    {
        let a = id(t, fn_name).cast::<Expression>();
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_2 = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_3 = cg.declare_guarded(call(t, a, t_2.p()).cast(), js_type::UNKNOWN, string_view::of(c"r"))
        );
        push_all(out, t_3);
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"SetForceSlowPath"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[bool_(t, false).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_regexp_paths_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_regexp_paths(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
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
    SERIALIZER_ROUND_TRIP_VARIABLE_CHANCE.p().construct(
        string_view::of(c"generators.SerializerRoundTrip.variable_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability to serialize a visible variable rather than a new value"),
    );
}

pub static SERIALIZER_ROUND_TRIP_FLIP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_flip_chance() {
    SERIALIZER_ROUND_TRIP_FLIP_CHANCE.p().construct(
        string_view::of(c"generators.SerializerRoundTrip.flip_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a change flips one bit rather than replaces the byte"),
    );
}

pub static SERIALIZER_ROUND_TRIP_MAX_INDEX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_max_index() {
    SERIALIZER_ROUND_TRIP_MAX_INDEX.p().construct(
        string_view::of(c"generators.SerializerRoundTrip.max_index"),
        99.0,
        0.0,
        4095.0,
        string_view::of(c"largest index of a changed byte"),
    );
}

pub static SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_small_index_chance() {
    SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE.p().construct(string_view::of(c"generators.SerializerRoundTrip.small_index_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that the index of a changed byte is at most small_index_max, because small values have short encodings"));
}

pub static SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_small_index_max() {
    SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX.p().construct(
        string_view::of(c"generators.SerializerRoundTrip.small_index_max"),
        15.0,
        0.0,
        4095.0,
        string_view::of(c"largest small index of a changed byte"),
    );
}

pub static SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_serializer_round_trip_max_extra_changes() {
    SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES.p().construct(
        string_view::of(c"generators.SerializerRoundTrip.max_extra_changes"),
        1.0,
        0.0,
        16.0,
        string_view::of(c"changes of the buffer after the first one (geometric)"),
    );
}

/// A new value for the serializer: a literal, or an object of a builtin type
/// that the serializer knows.
pub unsafe fn serializable_value(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    match r.index(4) {
        0 => cg.object_literal(1),
        1 => cg.array_literal(1),
        2 => {
            let type_ = r.pick_initializer_list(initializer_list::of(&[
                js_type::MAP,
                js_type::SET,
                js_type::TYPED_ARRAY,
                js_type::ARRAY_BUFFER,
                js_type::DATE,
                js_type::REGEXP,
                js_type::ERROR,
            ]));
            let e = cg.construct(type_);
            if !e.is_null() {
                return e;
            }
            cg.literal(type_)
        }
        _ => cg.value(js_type::UNKNOWN, 1),
    }
}

/// Fuzzilli's ValueSerializerFuzzer (V8CommonProfile.swift:606-640).
/// d8.serializer.serialize() writes a value to an ArrayBuffer. The program
/// flips a bit or replaces a byte through a Uint8Array view, and then
/// deserializes the buffer. Both calls can throw, so they are guarded.
pub unsafe fn gen_serializer_round_trip(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let serializer = move || member(t, id(t, string_view::of(c"d8")).cast(), string_view::of(c"serializer"));
    let mut value: Ptr<Expression> = Ptr::null();
    if r.chance(SERIALIZER_ROUND_TRIP_VARIABLE_CHANCE.p().call()) {
        value = cg.variable(js_type::UNKNOWN).cast();
    }
    if value.is_null() {
        value = serializable_value(ctx, cg);
    }
    {
        let a = serializer().cast::<Expression>();
        let a_2 = string_view::of(c"serialize");
        let mut t_2: [Ptr<Expression>; 1] = [value];
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_3 = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_2.p().raw()))
        );
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_4 = cg.declare_guarded(
                call_method(t, a, a_2, t_3.p()).cast(),
                js_type::ARRAY_BUFFER,
                string_view::of(c"buf")
            )
        );
        push_all(out, t_4);
    }
    let buffer = last_declared(ctx);
    // A missing buffer (serialize threw) gives an empty view.
    push(
        out,
        cg.declare(
            make(
                t,
                id(t, string_view::of(c"Uint8Array")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, buffer).cast()]))).0,
                ),
            )
            .cast(),
            js_type::TYPED_ARRAY,
            string_view::of(c"u8"),
        ),
    );
    let view = last_declared(ctx);
    // V8CommonProfile.swift:621-633.
    let changes: i32 = 1i32.wrapping_add(r.small_count(SERIALIZER_ROUND_TRIP_MAX_EXTRA_CHANGES.p().as_int(), 0.5));
    for _ in 0..changes {
        let max_index: i32 = if r.chance(SERIALIZER_ROUND_TRIP_SMALL_INDEX_CHANCE.p().call()) {
            SERIALIZER_ROUND_TRIP_SMALL_INDEX_MAX.p().as_int()
        } else {
            SERIALIZER_ROUND_TRIP_MAX_INDEX.p().as_int()
        };
        let element =
            index(t, id(t, view).cast(), num(t, r.range(0, max_index as isize) as f64).cast()).cast::<Expression>();
        if r.chance(SERIALIZER_ROUND_TRIP_FLIP_CHANCE.p().call()) {
            push(
                out,
                cg.stmt(
                    assign(
                        t,
                        element,
                        num(t, 1i32.wrapping_shl(r.index(8) as u32) as f64).cast(),
                        AssignOp::BitXorAssign,
                    )
                    .cast(),
                ),
            );
        } else {
            push(out, cg.stmt(assign(t, element, num(t, r.index(256) as f64).cast(), AssignOp::Assign).cast()));
        }
    }
    {
        let a = serializer().cast::<Expression>();
        let a_2 = string_view::of(c"deserialize");
        let mut t_2: [Ptr<Expression>; 1] = [id(t, buffer).cast()];
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_3 = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_2.p().raw()))
        );
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_4 = cg.declare_guarded(call_method(t, a, a_2, t_3.p()).cast(), js_type::UNKNOWN, string_view::of(c"v"))
        );
        push_all(out, t_4);
    }
    true
}

pub unsafe fn gen_serializer_round_trip_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_serializer_round_trip(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- fast_api_call ------------------------------------------------------------

pub static FAST_API_CALL_NO_PARAMS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_no_params_chance() {
    FAST_API_CALL_NO_PARAMS_CHANCE.p().construct(
        string_view::of(c"generators.FastApiCall.no_params_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the calling function has no parameters"),
    );
}

pub static FAST_API_CALL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_max_params() {
    FAST_API_CALL_MAX_PARAMS.p().construct(
        string_view::of(c"generators.FastApiCall.max_params"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most parameters of the calling function"),
    );
}

pub static FAST_API_CALL_PARAM_ARGUMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_param_argument_chance() {
    FAST_API_CALL_PARAM_ARGUMENT_CHANCE.p().construct(
        string_view::of(c"generators.FastApiCall.param_argument_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an argument of the API call is a parameter of the calling function"),
    );
}

pub static FAST_API_CALL_EDGE_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_edge_value_chance() {
    FAST_API_CALL_EDGE_VALUE_CHANCE.p().construct(
        string_view::of(c"generators.FastApiCall.edge_value_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a numeric argument is an edge value of the C integer and float types"),
    );
}

pub static FAST_API_CALL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_max_statements() {
    FAST_API_CALL_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.FastApiCall.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the calling function before the API call"),
    );
}

pub static FAST_API_CALL_GUARD_CALLS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_guard_calls_chance() {
    FAST_API_CALL_GUARD_CALLS_CHANCE.p().construct(
        string_view::of(c"generators.FastApiCall.guard_calls_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the calls of the calling function are guarded"),
    );
}

pub static FAST_API_CALL_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_fast_api_call_turbofan_chance() {
    FAST_API_CALL_TURBOFAN_CHANCE.p().construct(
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
    pub name: Ptr<i8>,
    pub args: Ptr<i8>,
    pub typed_array: Ptr<i8>,
}

pub static FAST_API_METHODS: rt::Const<[FastApiMethod; 42]> = rt::Const::new([
    FastApiMethod {
        name: Ptr::new(c"add_32bit_int".as_ptr()),
        args: Ptr::new(c"iu".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod { name: Ptr::new(c"add_all".as_ptr()), args: Ptr::new(c"iulwfd".as_ptr()), typed_array: Ptr::null() },
    FastApiMethod {
        name: Ptr::new(c"add_all_no_options".as_ptr()),
        args: Ptr::new(c"iulwfd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_annotate_enforce_range".as_ptr()),
        args: Ptr::new(c"iulw".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_5args_enforce_range".as_ptr()),
        args: Ptr::new(c"iiiii".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"overloaded_add_all_32bit_int".as_ptr()),
        args: Ptr::new(c"iiiii".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"overloaded_add_all_32bit_int".as_ptr()),
        args: Ptr::new(c"iiiiii".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"overloaded_add_all_8args".as_ptr()),
        args: Ptr::new(c"iiiiiiii".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"overloaded_add_all_32bit_int_no_sig".as_ptr()),
        args: Ptr::new(c"iiiiii".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_sequence".as_ptr()),
        args: Ptr::new(c"A".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_overload".as_ptr()),
        args: Ptr::new(c"A".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_overload".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Int32Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_overload".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Float64Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_uint8_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Uint8Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_int32_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Int32Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_int64_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"BigInt64Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_uint64_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"BigUint64Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_uint32_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Uint32Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_float32_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Float32Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"add_all_float64_typed_array".as_ptr()),
        args: Ptr::new(c"T".as_ptr()),
        typed_array: Ptr::new(c"Float64Array".as_ptr()),
    },
    FastApiMethod {
        name: Ptr::new(c"enforce_range_compare_i32".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"enforce_range_compare_u32".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"enforce_range_compare_i64".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"enforce_range_compare_u64".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"clamp_compare_i32".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"clamp_compare_u32".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"clamp_compare_i64".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"clamp_compare_u64".as_ptr()),
        args: Ptr::new(c"bdd".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"check_restricted_float32".as_ptr()),
        args: Ptr::new(c"f".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"check_restricted_float64".as_ptr()),
        args: Ptr::new(c"d".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"is_fast_c_api_object".as_ptr()),
        args: Ptr::new(c"x".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"call_to_number".as_ptr()),
        args: Ptr::new(c"x".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"sum_int64_as_number".as_ptr()),
        args: Ptr::new(c"ll".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"sum_uint64_as_number".as_ptr()),
        args: Ptr::new(c"ww".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"sum_int64_as_bigint".as_ptr()),
        args: Ptr::new(c"nn".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"sum_uint64_as_bigint".as_ptr()),
        args: Ptr::new(c"nn".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod { name: Ptr::new(c"copy_string".as_ptr()), args: Ptr::new(c"sU".as_ptr()), typed_array: Ptr::null() },
    FastApiMethod {
        name: Ptr::new(c"get_pointer".as_ptr()),
        args: Ptr::new(rt::EMPTY.as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"get_null_pointer".as_ptr()),
        args: Ptr::new(rt::EMPTY.as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod { name: Ptr::new(c"pass_pointer".as_ptr()), args: Ptr::new(c"p".as_ptr()), typed_array: Ptr::null() },
    FastApiMethod {
        name: Ptr::new(c"compare_pointers".as_ptr()),
        args: Ptr::new(c"pp".as_ptr()),
        typed_array: Ptr::null(),
    },
    FastApiMethod {
        name: Ptr::new(c"throw_no_fallback".as_ptr()),
        args: Ptr::new(rt::EMPTY.as_ptr()),
        typed_array: Ptr::null(),
    },
]);

/// A number for an argument of C type `kind`: often an edge value of the C
/// types, else a generated number.
pub unsafe fn fast_api_number(cg: Ptr<CodeGen>, kind: i8) -> Ptr<Expression> {
    let r = cg.rng();
    let t = cg.tree();
    if !r.chance(FAST_API_CALL_EDGE_VALUE_CHANCE.p().call()) {
        if kind as u8 == b'f' || kind as u8 == b'd' {
            return cg.value(js_type::NUMBER, 1);
        }
        return cg.integer();
    }
    num(t, *FAST_API_NUMBER_EDGES.p().cast::<f64>().add(r.index(rt::len(FAST_API_NUMBER_EDGES.p())))).cast()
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
    cg: Ptr<CodeGen>,
    kind: i8,
    method: Ptr<FastApiMethod>,
    api: string_view,
) -> Ptr<Expression> {
    let r = cg.rng();
    let t = cg.tree();
    let small_numbers = move |ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>| {
        *ret.m() = vector::new();
        let _elements = rt::guard(ret);
        let n = r.small_count(FAST_API_CALL_MAX_PARAMS.p().as_int().wrapping_mul(2), 0.5);
        for _ in 0..n {
            ret.push_back_move(fast_api_number(cg, b'd' as i8));
        }
        core::mem::forget(_elements);
    };
    match kind as u8 {
        b'b' => cg.boolean(),
        b'n' => cg.bigint(),
        b's' => cg.value(js_type::STRING, 1),
        b'U' => make(
            t,
            id(t, string_view::of(c"Uint8Array")).cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    num(t, r.range(0, 64) as f64).cast()
                ])))
                .0,
            ),
        )
        .cast(),
        b'A' => {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            small_numbers(t_2.p());
            array(t, t_2.live()).cast()
        }
        b'T' => {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            let big = string_view::from_value(method.typed_array).find_str_2(c"Big".p(), 0) == 0;
            let n = r.small_count(FAST_API_CALL_MAX_PARAMS.p().as_int().wrapping_mul(2), 0.5);
            for _ in 0..n {
                elements.push_back_move(if big { cg.bigint() } else { fast_api_number(cg, b'd' as i8) });
            }
            make(
                t,
                id(t, string_view::from_value(method.typed_array)).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[array(
                        t,
                        Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast()
        }
        b'p' => {
            if r.coin() {
                call_method(
                    t,
                    id(t, api).cast(),
                    string_view::of(c"get_pointer"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast()
            } else {
                null(t).cast()
            }
        }
        b'x' => cg.value(js_type::UNKNOWN, 1),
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
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    push(
        out,
        cg.declare(
            make(
                t,
                member(
                    t,
                    member(t, id(t, string_view::of(c"d8")).cast(), string_view::of(c"test")).cast(),
                    string_view::of(c"FastCAPI"),
                )
                .cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            js_type::OBJECT,
            string_view::of(c"api"),
        ),
    );
    let api = last_declared(ctx);
    let fn_name = ctx.builder.fresh_name(string_view::of(c"f"));
    rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
    let param_count: i32 = if r.chance(FAST_API_CALL_NO_PARAMS_CHANCE.p().call()) {
        0
    } else {
        r.range(1, FAST_API_CALL_MAX_PARAMS.p().as_int() as isize) as i32
    };
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..param_count {
        params.push_back_move(ctx.builder.fresh_name(string_view::of(c"a")));
        f_ctx.declare(*params.back_mut(), js_type::UNKNOWN, false);
    }
    let mut f_cg = CodeGen::new(f_ctx);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = f_cg.body(f_ctx, body_size(r, FAST_API_CALL_MAX_STATEMENTS.p().as_int()))
    );
    // The API call. A setter of the fast attribute has no result.
    let methods: usize = rt::len(FAST_API_METHODS.p());
    let result = ctx.builder.fresh_name(string_view::of(c"r"));
    body.push_back_move(let_(t, result, Ptr::null()).cast());
    let pick = r.index(rt::len(FAST_API_METHODS.p()) + 1);
    let call: Ptr<Expression> = if pick == methods {
        let attribute = member(t, id(t, api).cast(), string_view::of(c"fast_attribute")).cast::<Expression>();
        if r.coin() {
            attribute
        } else {
            assign(t, attribute, fast_api_number(f_cg.p(), b'i' as i8), AssignOp::Assign).cast()
        }
    } else {
        let method = FAST_API_METHODS.p().cast::<FastApiMethod>().add(pick);
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        let mut k = method.args;
        while *k != 0 {
            if !params.empty() && r.chance(FAST_API_CALL_PARAM_ARGUMENT_CHANCE.p().call()) {
                args.push_back_move(id(t, *r.pick_mut(params.p())).cast());
            } else {
                args.push_back_move(fast_api_argument(f_cg.p(), *k, method, api));
            }
            k = k.add(1);
        }
        call_method(
            t,
            id(t, api).cast(),
            string_view::from_value(method.name),
            Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
        )
        .cast()
    };
    body.push_back_move(guarded(
        ctx,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                f_cg.stmt(assign(t, id(t, result).cast(), call, AssignOp::Assign).cast())
            ])))
            .0,
        ),
    ));
    body.push_back_move(return_(t, id(t, result).cast()).cast());
    let fn_ = function_decl(
        t,
        fn_name,
        Ptr::to(&mut rt::scoped(vector::new_copy(params.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        false,
    );
    push(out, fn_.cast());
    ctx.declare(fn_name, js_type::FUNCTION, false);
    // The same arguments for each call (V8CommonProfile.swift:1204-1215).
    rt::scoped!(vector<string_view, allocator<string_view>>, arg_names = vector::<string_view, allocator<string_view>>::new());
    let arg_count = r.range(0, param_count.wrapping_add(1) as isize) as i32;
    for _ in 0..arg_count {
        push(
            out,
            cg.declare(
                fast_api_number(cg, r.pick_initializer_list(initializer_list::of(&[b'i' as i8, b'd' as i8]))),
                js_type::NUMBER,
                string_view::of(c"x"),
            ),
        );
        arg_names.push_back_move(last_declared(ctx));
    }
    let guard_calls = r.chance(FAST_API_CALL_GUARD_CALLS_CHANCE.p().call());
    let arg_names = arg_names.p();
    let call_fn = move || {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        for a in rt::values(arg_names.begin_mut().__i, arg_names.end_mut().__i) {
            args.push_back_move(id(t, a).cast());
        }
        let s = cg.stmt(
            ast_builder::call(t, id(t, fn_name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast(),
        );
        let mut t_3 = rt::room!([Ptr<Statement>; 1]);
        rt::temp!(t_2, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        push(
            out,
            if guard_calls {
                t_3 = [s];
                *t_2.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(t_3.p().raw()));
                guarded(ctx, t_2.live())
            } else {
                s
            },
        );
    };
    call_fn();
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    call_fn();
    call_fn();
    push(
        out,
        cg.stmt(
            native(
                t,
                if r.chance(FAST_API_CALL_TURBOFAN_CHANCE.p().call()) {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    call_fn();
    true
}

pub unsafe fn gen_fast_api_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_fast_api_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- HomomorphicFeedback ----------------------------------------------------

pub static HOMOMORPHIC_FEEDBACK_MIN_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_min_objects() {
    HOMOMORPHIC_FEEDBACK_MIN_OBJECTS.p().construct(
        string_view::of(c"generators.HomomorphicFeedback.min_objects"),
        5.0,
        2.0,
        32.0,
        string_view::of(c"fewest objects"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_MAX_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_max_objects() {
    HOMOMORPHIC_FEEDBACK_MAX_OBJECTS.p().construct(
        string_view::of(c"generators.HomomorphicFeedback.max_objects"),
        8.0,
        2.0,
        32.0,
        string_view::of(c"most objects"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_warmup_objects() {
    HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS.p().construct(
        string_view::of(c"generators.HomomorphicFeedback.warmup_objects"),
        5.0,
        1.0,
        32.0,
        string_view::of(c"objects passed to the consumer before the optimization request"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_pool_size() {
    HOMOMORPHIC_FEEDBACK_POOL_SIZE.p().construct(
        string_view::of(c"generators.HomomorphicFeedback.pool_size"),
        6.0,
        1.0,
        8.0,
        string_view::of(c"property names in the shared pool"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_LOAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_load_chance() {
    HOMOMORPHIC_FEEDBACK_LOAD_CHANCE.p().construct(
        string_view::of(c"generators.HomomorphicFeedback.load_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the consumer loads the common property first"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_max_statements() {
    HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.HomomorphicFeedback.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the consumer"),
    );
}

pub static HOMOMORPHIC_FEEDBACK_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_homomorphic_feedback_guard_chance() {
    HOMOMORPHIC_FEEDBACK_GUARD_CHANCE.p().construct(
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
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let pool = HOMOMORPHIC_FEEDBACK_POOL_SIZE.p().as_int();
    let min_objects = HOMOMORPHIC_FEEDBACK_MIN_OBJECTS.p().as_int();
    let total =
        r.range(min_objects as isize, min_objects.max(HOMOMORPHIC_FEEDBACK_MAX_OBJECTS.p().as_int()) as isize) as i32;
    let common = pool_name(r, pool);
    rt::scoped!(vector<string_view, allocator<string_view>>, objects = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..total {
        push(
            out,
            cg.declare(
                object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            pool_name(r, pool),
                            cg.value(js_type::UNKNOWN, 1),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast(),
                js_type::OBJECT,
                string_view::of(c"o"),
            ),
        );
        objects.push_back_move(last_declared(ctx));
    }
    for pass in 0..2i32 {
        for o in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
            let name: string_view = if pass == 0 { common } else { pool_name(r, pool) };
            push(
                out,
                cg.stmt(
                    assign(t, member(t, id(t, o).cast(), name).cast(), cg.value(js_type::UNKNOWN, 1), AssignOp::Assign)
                        .cast(),
                ),
            );
        }
    }
    // V8CommonProfile.swift:819-828.
    let fn_name = ctx.builder.fresh_name(string_view::of(c"f"));
    let param = ctx.builder.fresh_name(string_view::of(c"o"));
    rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
    f_ctx.declare(param, js_type::OBJECT, false);
    let f_cg = CodeGen::new(f_ctx);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if r.chance(HOMOMORPHIC_FEEDBACK_LOAD_CHANCE.p().call()) {
        body.push_back_move(f_cg.declare(
            member(t, id(t, param).cast(), common).cast(),
            js_type::UNKNOWN,
            string_view::of(c"v"),
        ));
    }
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = f_cg.body(f_ctx, body_size(r, HOMOMORPHIC_FEEDBACK_MAX_STATEMENTS.p().as_int()))
        );
        push_all(body.p(), t_2);
    }
    body.push_back_move(return_(t, f_cg.value(js_type::UNKNOWN, 1)).cast());
    push(
        out,
        function_decl(
            t,
            fn_name,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(fn_name, js_type::FUNCTION, false);
    // V8CommonProfile.swift:830-848.
    let guard = r.chance(HOMOMORPHIC_FEEDBACK_GUARD_CHANCE.p().call());
    let objects = objects.p();
    let loop_ = move |count: i32| {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        for i in 0..count {
            elements.push_back_move(id(t, *objects.index_mut(i as usize)).cast());
        }
        let x = ctx.builder.fresh_name(string_view::of(c"x"));
        let call = cg.stmt(
            ast_builder::call(
                t,
                id(t, fn_name).cast(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, x).cast()]))).0),
            )
            .cast(),
        );
        rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        let mut t_3 = rt::room!([Ptr<Statement>; 1]);
        *t_2.p().m() = vector::new_move(elements.p());
        let a = array(t, t_2.live()).cast::<Expression>();
        rt::temp!(t_4, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_5 = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(&[if guard {
                t_3 = [call];
                *t_4.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(t_3.p().raw()));
                guarded(ctx, t_4.live())
            } else {
                call
            }]))
        );
        push(out, for_of(t, VariableKind::Const, x, a, block(t, t_5.p()).cast(), false).cast());
    };
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    loop_(total.min(HOMOMORPHIC_FEEDBACK_WARMUP_OBJECTS.p().as_int()));
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"OptimizeFunctionOnNextCall"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    loop_(total);
    true
}

pub unsafe fn gen_homomorphic_feedback_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_homomorphic_feedback(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- ProtoAssignSeq ---------------------------------------------------------

pub static PROTO_ASSIGN_SEQ_MIN_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_min_stores() {
    PROTO_ASSIGN_SEQ_MIN_STORES.p().construct(
        string_view::of(c"generators.ProtoAssignSeq.min_stores"),
        2.0,
        1.0,
        64.0,
        string_view::of(c"fewest stores to the prototype in a row"),
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_stores() {
    PROTO_ASSIGN_SEQ_MAX_STORES.p().construct(
        string_view::of(c"generators.ProtoAssignSeq.max_stores"),
        1e01,
        1.0,
        64.0,
        string_view::of(c"most stores to the prototype in a row"),
    );
}

pub static PROTO_ASSIGN_SEQ_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_pool_size() {
    PROTO_ASSIGN_SEQ_POOL_SIZE.p().construct(
        string_view::of(c"generators.ProtoAssignSeq.pool_size"),
        6.0,
        1.0,
        8.0,
        string_view::of(c"property names in the shared pool"),
    );
}

pub static PROTO_ASSIGN_SEQ_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_max_params() {
    PROTO_ASSIGN_SEQ_MAX_PARAMS.p().construct(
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
    PROTO_ASSIGN_SEQ_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ProtoAssignSeq.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in each body of the template"),
    );
}

pub static PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proto_assign_seq_super_class_chance() {
    PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE.p().construct(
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
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let pool = PROTO_ASSIGN_SEQ_POOL_SIZE.p().as_int();
    let max_statements = PROTO_ASSIGN_SEQ_MAX_STATEMENTS.p().as_int();
    let outer_name = ctx.builder.fresh_name(string_view::of(c"f"));
    rt::object!(GenContext, o_ctx = ctx.nested(true, false, false, false));
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        outer_params = cg.parameters(
            o_ctx,
            r.range(0, PROTO_ASSIGN_SEQ_MAX_PARAMS.p().as_int() as isize) as i32,
            string_view::of(c"a"),
            Ptr::null(),
            Ptr::null()
        )
    );
    let o_cg = CodeGen::new(o_ctx);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        outer = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    // V8CommonProfile.swift:1225-1241.
    let fn_ = ctx.builder.fresh_name(string_view::of(c"g"));
    let kind = r.index(6);
    if kind == 5 {
        let mut super_class: Ptr<Expression> = Ptr::null();
        if r.chance(PROTO_ASSIGN_SEQ_SUPER_CLASS_CHANCE.p().call()) {
            super_class = o_cg.variable(js_type::CLASS).cast();
            if super_class.is_null() {
                super_class = id(
                    t,
                    string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"Object".p(),
                        c"Array".p(),
                        c"Error".p(),
                        c"Map".p(),
                        c"Promise".p(),
                        c"Uint8Array".p(),
                    ]))),
                )
                .cast();
            }
        }
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let fields = r.small_count(max_statements, 0.5);
        for _ in 0..fields {
            rt::object!(GenContext, f_ctx = o_ctx.nested(true, true, false, false));
            f_ctx.m().syntax.strict = true;
            f_ctx.m().syntax.in_class_field = true;
            f_ctx.m().syntax.has_arguments = false;
            f_ctx.m().syntax.in_method = true;
            let f_cg = CodeGen::new(f_ctx);
            members.push_back_move(class_field(t, pool_name(r, pool), f_cg.value(js_type::UNKNOWN, 1), false).cast());
        }
        if r.coin() {
            rt::object!(GenContext, m_ctx = o_ctx.nested(true, false, false, false));
            m_ctx.m().syntax.strict = true;
            m_ctx.m().syntax.in_method = true;
            m_ctx.m().syntax.has_super_class = !super_class.is_null();
            let m_cg = CodeGen::new(m_ctx);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                m_body = m_cg.body(m_ctx, body_size(r, max_statements))
            );
            m_body.push_back_move(return_(t, m_cg.value(js_type::UNKNOWN, 1)).cast());
            members.push_back_move(
                class_method(
                    t,
                    pool_name(r, pool),
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(m_body)).0),
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    false,
                )
                .cast(),
            );
        }
        outer.push_back_move(
            class_decl(t, fn_, super_class, Ptr::to(&mut rt::scoped(vector::new_move(members.p())).0)).cast(),
        );
        o_ctx.declare(fn_, js_type::CLASS, true);
    } else {
        let is_arrow = kind == 1;
        let is_generator = kind == 2;
        let is_async = kind == 3;
        rt::object!(GenContext, g_ctx = o_ctx.nested(true, is_arrow, is_async, is_generator));
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            params = o_cg.parameters(
                g_ctx,
                r.range(0, PROTO_ASSIGN_SEQ_MAX_PARAMS.p().as_int() as isize) as i32,
                string_view::of(c"a"),
                Ptr::null(),
                Ptr::null()
            )
        );
        let g_cg = CodeGen::new(g_ctx);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        if kind == 4 {
            // A constructor stores to `this` (V8CommonProfile.swift:1235).
            body.push_back_move(
                g_cg.stmt(
                    assign(
                        t,
                        member(t, this_(t).cast(), pool_name(r, pool)).cast(),
                        g_cg.value(js_type::UNKNOWN, 1),
                        AssignOp::Assign,
                    )
                    .cast(),
                ),
            );
        }
        {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t_2 = g_cg.body(g_ctx, body_size(r, max_statements))
            );
            push_all(body.p(), t_2);
        }
        body.push_back_move(return_(t, g_cg.value(js_type::UNKNOWN, 1)).cast());
        if is_arrow {
            let arrow = ast_builder::arrow(
                t,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                false,
            );
            arrow.base_function_data.params.assign_move(params);
            outer.push_back_move(const_(t, fn_, arrow.cast()).cast());
            o_ctx.declare(fn_, js_type::FUNCTION, true);
        } else {
            let decl = function_decl(
                t,
                fn_,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                is_async,
                is_generator,
            );
            decl.base_function_data.params.assign_move(params);
            outer.push_back_move(decl.cast());
            o_ctx.declare(fn_, if kind == 4 { js_type::CLASS } else { js_type::FUNCTION }, false);
        }
    }
    // V8CommonProfile.swift:1242-1253. Arrows and async functions have no
    // prototype, so the stores then go to a new object.
    outer.push_back_move(o_cg.declare(
        member(t, id(t, fn_).cast(), string_view::of(c"prototype")).cast(),
        js_type::UNKNOWN,
        string_view::of(c"proto"),
    ));
    if kind == 1 || kind == 3 {
        outer.push_back_move(
            o_cg.stmt(
                assign(
                    t,
                    member(t, id(t, fn_).cast(), string_view::of(c"prototype")).cast(),
                    object(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0)).cast(),
                    AssignOp::Assign,
                )
                .cast(),
            ),
        );
    }
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = o_cg.body(o_ctx, r.small_count(max_statements, 0.5))
        );
        push_all(outer.p(), t_2);
    }
    let min_stores = PROTO_ASSIGN_SEQ_MIN_STORES.p().as_int();
    let stores = r.range(min_stores as isize, min_stores.max(PROTO_ASSIGN_SEQ_MAX_STORES.p().as_int()) as isize) as i32;
    for _ in 0..stores {
        let type_ = r.pick_initializer_list(initializer_list::of(&[
            js_type::NUMBER,
            js_type::STRING,
            js_type::BOOLEAN,
            js_type::BIGINT,
            js_type::NULLISH,
        ]));
        outer.push_back_move(
            o_cg.stmt(
                assign(
                    t,
                    member(t, member(t, id(t, fn_).cast(), string_view::of(c"prototype")).cast(), pool_name(r, pool))
                        .cast(),
                    o_cg.value(type_, 1),
                    AssignOp::Assign,
                )
                .cast(),
            ),
        );
    }
    // V8CommonProfile.swift:1254-1261.
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = o_cg.body(o_ctx, r.small_count(max_statements, 0.5))
        );
        push_all(outer.p(), t_2);
    }
    {
        let a = id(t, fn_).cast::<Expression>();
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = o_cg.arguments_i32(0, 2));
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_3 = o_cg.declare_guarded(make(t, a, t_2).cast(), js_type::OBJECT, string_view::of(c"o"))
        );
        push_all(outer.p(), t_3);
    }
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = o_cg.body(o_ctx, r.small_count(max_statements, 0.5))
        );
        push_all(outer.p(), t_2);
    }
    outer.push_back_move(return_(t, o_cg.value(js_type::UNKNOWN, 1)).cast());
    let decl = function_decl(
        t,
        outer_name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(outer.p())).0),
        false,
        false,
    );
    let outer_arity = outer_params.size();
    decl.base_function_data.params.assign_move(outer_params);
    push(out, decl.cast());
    ctx.declare(outer_name, js_type::FUNCTION, false);
    // V8CommonProfile.swift:1263-1264.
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = cg.declare_guarded(
                cg.call_with_arguments(id(t, outer_name).cast(), outer_arity as i32).cast(),
                js_type::UNKNOWN,
                string_view::of(c"r")
            )
        );
        push_all(out, t_2);
    }
    true
}

pub unsafe fn gen_proto_assign_seq_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_proto_assign_seq(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- MapTransitionFocus -----------------------------------------------------

pub static MAP_TRANSITION_FOCUS_MIN_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_min_steps() {
    MAP_TRANSITION_FOCUS_MIN_STEPS.p().construct(
        string_view::of(c"generators.MapTransitionFocus.min_steps"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"fewest focused steps in the block"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_steps() {
    MAP_TRANSITION_FOCUS_MAX_STEPS.p().construct(
        string_view::of(c"generators.MapTransitionFocus.max_steps"),
        1e01,
        1.0,
        64.0,
        string_view::of(c"most focused steps in the block"),
    );
}

pub static MAP_TRANSITION_FOCUS_POOL_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_pool_size() {
    MAP_TRANSITION_FOCUS_POOL_SIZE.p().construct(
        string_view::of(c"generators.MapTransitionFocus.pool_size"),
        6.0,
        1.0,
        8.0,
        string_view::of(c"property names in the shared pool"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_extra_props() {
    MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS.p().construct(
        string_view::of(c"generators.MapTransitionFocus.max_extra_props"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"properties of a new object after the first one"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_stores() {
    MAP_TRANSITION_FOCUS_MAX_STORES.p().construct(
        string_view::of(c"generators.MapTransitionFocus.max_stores"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most stores in one store step"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAKER_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_maker_calls() {
    MAP_TRANSITION_FOCUS_MAKER_CALLS.p().construct(
        string_view::of(c"generators.MapTransitionFocus.maker_calls"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"objects made by each object maker, constructor or class"),
    );
}

pub static MAP_TRANSITION_FOCUS_LOOP_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_loop_count() {
    MAP_TRANSITION_FOCUS_LOOP_COUNT.p().construct(
        string_view::of(c"generators.MapTransitionFocus.loop_count"),
        1e02,
        1.0,
        1e04,
        string_view::of(c"iterations of the loop that calls a function with objects"),
    );
}

pub static MAP_TRANSITION_FOCUS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_transition_focus_max_statements() {
    MAP_TRANSITION_FOCUS_MAX_STATEMENTS.p().construct(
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
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let pool = MAP_TRANSITION_FOCUS_POOL_SIZE.p().as_int();
    let max_statements = MAP_TRANSITION_FOCUS_MAX_STATEMENTS.p().as_int();
    rt::scoped!(vector<string_view, allocator<string_view>>, objects = vector::<string_view, allocator<string_view>>::new());
    // Property names "a" and up to max_extra_props names more, without
    // duplicates (V8CommonProfile.swift:430-446).
    let names = move |ret: Ptr<vector<string_view, allocator<string_view>>>| {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[string_view::of(c"a")]));
        let _result = rt::guard(ret);
        let extra = r.small_count(MAP_TRANSITION_FOCUS_MAX_EXTRA_PROPS.p().as_int(), 0.7);
        for _ in 0..extra {
            let name = pool_name(r, pool);
            if eq_wrap_iter(find_ptr_wrap_iter_3(ret.begin_mut(), ret.end_mut(), name.p()), ret.end_mut()) {
                ret.push_back_copy(name);
            }
        }
        core::mem::forget(_result);
    };
    // A literal of `names` with values that `vcg` makes.
    let literal = move |vcg: Ptr<CodeGen>| -> Ptr<ObjectExpression> {
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        {
            let mut range = rt::room!(vector<string_view, allocator<string_view>>);
            names(range.p());
            let _range = rt::guard(range.p());
            for name in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                props.push_back_move(prop(t, name, vcg.value(js_type::UNKNOWN, 1)).cast());
            }
        }
        object(t, Ptr::to(&mut rt::scoped(vector::new_move(props.p())).0))
    };
    let some_object = {
        let objects = objects.p();
        move || -> Ptr<Expression> {
            if objects.empty() {
                return Ptr::null();
            }
            id(t, *r.pick_mut(objects)).cast()
        }
    };
    // `count` objects from `new C()` or `maker()`.
    let make_objects = {
        let objects = objects.p();
        move |fn_: string_view, construct: bool, arity: i32| {
            let count = MAP_TRANSITION_FOCUS_MAKER_CALLS.p().as_int();
            for _ in 0..count {
                let call: Ptr<Expression> = if construct {
                    let a = id(t, fn_).cast::<Expression>();
                    rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = cg.arguments_i32(0, arity));
                    make(t, a, t_2).cast()
                } else {
                    let a = id(t, fn_).cast::<Expression>();
                    rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = cg.arguments_i32(0, arity));
                    ast_builder::call(t, a, t_2).cast()
                };
                push(out, cg.declare(call, js_type::OBJECT, string_view::of(c"o")));
                objects.push_back_move(last_declared(ctx));
            }
        }
    };
    let min_steps = MAP_TRANSITION_FOCUS_MIN_STEPS.p().as_int();
    let steps = r.range(min_steps as isize, min_steps.max(MAP_TRANSITION_FOCUS_MAX_STEPS.p().as_int()) as isize) as i32;
    rt::scoped!(vector<f64, allocator<f64>>, weights = vector::with_first_first(begin::<f64, 9>(MAP_TRANSITION_STEP_WEIGHTS.p()), end::<f64, 9>(MAP_TRANSITION_STEP_WEIGHTS.p())));
    for _ in 0..steps {
        let mut kind = r.weighted(weights.p());
        // Loads, stores and defineProperty need an object of the block.
        if objects.empty() && kind >= 5 && kind <= 7 {
            kind = 1;
        }
        match kind {
            0 => {
                // A primitive value (V8CommonProfile.swift:449-463).
                let type_ =
                    r.pick_initializer_list(initializer_list::of(&[js_type::NUMBER, js_type::NUMBER, js_type::STRING]));
                push(
                    out,
                    cg.declare(
                        if type_ == js_type::STRING { cg.string() } else { cg.number() },
                        type_,
                        string_view::of(c"v"),
                    ),
                );
            }
            1 => {
                // An object literal (:464-471).
                push(out, cg.declare(literal(cg).cast(), js_type::OBJECT, string_view::of(c"o")));
                objects.push_back_move(last_declared(ctx));
            }
            2 => {
                // An object maker called several times (:472-483).
                let fn_ = ctx.builder.fresh_name(string_view::of(c"mk"));
                rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    params = cg.parameters(f_ctx, r.index(3) as i32, string_view::of(c"a"), Ptr::null(), Ptr::null())
                );
                let arity = params.size() as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                let decl = function_decl(
                    t,
                    fn_,
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                            t,
                            literal(f_cg.p()).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                    false,
                    false,
                );
                decl.base_function_data.params.assign_move(params);
                push(out, decl.cast());
                ctx.declare(fn_, js_type::FUNCTION, false);
                make_objects(fn_, false, arity);
            }
            3 => {
                // A constructor function that stores to `this` (:484-496).
                let fn_ = ctx.builder.fresh_name(string_view::of(c"C"));
                rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    params = cg.parameters(f_ctx, r.index(3) as i32, string_view::of(c"a"), Ptr::null(), Ptr::null())
                );
                let arity = params.size() as i32;
                let mut f_cg = CodeGen::new(f_ctx);
                rt::scoped!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
                );
                {
                    let mut range = rt::room!(vector<string_view, allocator<string_view>>);
                    names(range.p());
                    let _range = rt::guard(range.p());
                    for name in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        body.push_back_move(
                            f_cg.stmt(
                                assign(
                                    t,
                                    member(t, this_(t).cast(), name).cast(),
                                    f_cg.value(js_type::UNKNOWN, 1),
                                    AssignOp::Assign,
                                )
                                .cast(),
                            ),
                        );
                    }
                }
                let decl = function_decl(
                    t,
                    fn_,
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                    false,
                    false,
                );
                decl.base_function_data.params.assign_move(params);
                push(out, decl.cast());
                ctx.declare(fn_, js_type::CLASS, false);
                make_objects(fn_, true, arity);
            }
            4 => {
                // A class with instance fields, sometimes a subclass (:497-511).
                let fn_ = ctx.builder.fresh_name(string_view::of(c"C"));
                let super_class = (if r.coin() { cg.variable(js_type::CLASS) } else { Ptr::<Identifier>::null() })
                    .cast::<Expression>();
                rt::object!(GenContext, f_ctx = ctx.nested(true, true, false, false));
                f_ctx.m().syntax.strict = true;
                f_ctx.m().syntax.in_class_field = true;
                f_ctx.m().syntax.has_arguments = false;
                f_ctx.m().syntax.in_method = true;
                let mut f_cg = CodeGen::new(f_ctx);
                rt::scoped!(
                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                    members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
                );
                {
                    let mut range = rt::room!(vector<string_view, allocator<string_view>>);
                    names(range.p());
                    let _range = rt::guard(range.p());
                    for name in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        members.push_back_move(class_field(t, name, f_cg.value(js_type::UNKNOWN, 1), false).cast());
                    }
                }
                push(
                    out,
                    class_decl(t, fn_, super_class, Ptr::to(&mut rt::scoped(vector::new_move(members.p())).0)).cast(),
                );
                ctx.declare(fn_, js_type::CLASS, true);
                // A visible class can need arguments, so these objects are guarded.
                let count = MAP_TRANSITION_FOCUS_MAKER_CALLS.p().as_int();
                for _ in 0..count {
                    {
                        let a = id(t, fn_).cast::<Expression>();
                        rt::scoped!(
                            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                            t_2 = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                        );
                        rt::object!(
                            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                            t_3 =
                                cg.declare_guarded(make(t, a, t_2.p()).cast(), js_type::OBJECT, string_view::of(c"o"))
                        );
                        push_all(out, t_3);
                    }
                    objects.push_back_move(last_declared(ctx));
                }
            }
            5 => {
                // Stores of shared names (:517-524).
                let stores: i32 =
                    1i32.wrapping_add(r.small_count(MAP_TRANSITION_FOCUS_MAX_STORES.p().as_int().wrapping_sub(1), 0.5));
                for _ in 0..stores {
                    push(
                        out,
                        cg.stmt(
                            assign(
                                t,
                                member(t, some_object(), pool_name(r, pool)).cast(),
                                cg.value(js_type::UNKNOWN, 1),
                                AssignOp::Assign,
                            )
                            .cast(),
                        ),
                    );
                }
            }
            6 => {
                // A load of a shared name (:512-516).
                push(
                    out,
                    cg.declare(
                        member(t, some_object(), pool_name(r, pool)).cast(),
                        js_type::UNKNOWN,
                        string_view::of(c"v"),
                    ),
                );
            }
            7 => {
                // Object.defineProperty with random flags (:525-531).
                rt::scoped!(
                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                    props = vector::from_initializer_list(initializer_list::of(&[prop(
                        t,
                        string_view::of(c"value"),
                        cg.value(js_type::UNKNOWN, 1)
                    )
                    .cast()]))
                );
                {
                    let mut t_2 = rt::room!([Ptr<i8>; 3]);
                    *t_2.p().cast::<Ptr<i8>>().m() = c"writable".p();
                    *t_2.p().cast::<Ptr<i8>>().add(1).m() = c"enumerable".p();
                    *t_2.p().cast::<Ptr<i8>>().add(2).m() = c"configurable".p();
                    let mut range = initializer_list::<Ptr<i8>>::of(t_2.p().raw());
                    for at_4 in rt::each(range.begin(), range.end()) {
                        let flag = string_view::from_value(*at_4);
                        if r.coin() {
                            props.push_back_move(prop(t, flag, bool_(t, r.coin()).cast()).cast());
                        }
                    }
                }
                // A non-configurable property can make a later redefinition throw.
                push(
                    out,
                    guarded(
                        ctx,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(
                                call_method(
                                    t,
                                    id(t, string_view::of(c"Object")).cast(),
                                    string_view::of(c"defineProperty"),
                                    Ptr::to(
                                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                            some_object(),
                                            str_(t, pool_name(r, pool)).cast(),
                                            object(t, Ptr::to(&mut rt::scoped(vector::new_move(props.p())).0)).cast(),
                                        ])))
                                        .0,
                                    ),
                                )
                                .cast(),
                            )])))
                            .0,
                        ),
                    ),
                );
            }
            _ => {
                // A function with object parameters, called in a loop (:532-571).
                let fn_ = ctx.builder.fresh_name(string_view::of(c"f"));
                let p0 = ctx.builder.fresh_name(string_view::of(c"a"));
                let p1 = ctx.builder.fresh_name(string_view::of(c"a"));
                rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
                f_ctx.declare(p1, js_type::OBJECT, false);
                f_ctx.declare(p0, js_type::OBJECT, false);
                let mut f_cg = CodeGen::new(f_ctx);
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    body = f_cg.body(f_ctx, body_size(r, max_statements))
                );
                body.push_back_move(return_(t, f_cg.value(js_type::UNKNOWN, 1)).cast());
                push(
                    out,
                    function_decl(
                        t,
                        fn_,
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p0, p1]))).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                        false,
                        false,
                    )
                    .cast(),
                );
                ctx.declare(fn_, js_type::FUNCTION, false);
                let object_arg = move || -> Ptr<Expression> {
                    let o: Ptr<Expression> = some_object();
                    if !o.is_null() { o } else { literal(cg).cast() }
                };
                let i = ctx.builder.fresh_name(string_view::of(c"i"));
                let call = cg.stmt(
                    ast_builder::call(
                        t,
                        id(t, fn_).cast(),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                                object_arg(),
                                object_arg(),
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                );
                push(
                    out,
                    counted_loop(
                        t,
                        i,
                        num(t, MAP_TRANSITION_FOCUS_LOOP_COUNT.p().as_int() as f64).cast(),
                        block(
                            t,
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[guarded(
                                    ctx,
                                    Ptr::to(
                                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call]))).0,
                                    ),
                                )])))
                                .0,
                            ),
                        )
                        .cast(),
                    )
                    .cast(),
                );
            }
        }
    }
    // V8CommonProfile.swift:600-603.
    for o in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::of(c"HeapObjectVerify"),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, o).cast()]))).0),
                )
                .cast(),
            ),
        );
    }
    true
}

pub unsafe fn gen_map_transition_focus_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_map_transition_focus(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- JsonRoundTrip ----------------------------------------------------------

pub static JSON_ROUND_TRIP_MAX_PAYLOADS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_payloads() {
    JSON_ROUND_TRIP_MAX_PAYLOADS.p().construct(
        string_view::of(c"generators.JsonRoundTrip.max_payloads"),
        5.0,
        1.0,
        16.0,
        string_view::of(c"most values given to JSON.stringify"),
    );
}

pub static JSON_ROUND_TRIP_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_variable_chance() {
    JSON_ROUND_TRIP_VARIABLE_CHANCE.p().construct(
        string_view::of(c"generators.JsonRoundTrip.variable_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability to stringify a visible variable rather than a new value"),
    );
}

pub static JSON_ROUND_TRIP_CHANGE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_change_chance() {
    JSON_ROUND_TRIP_CHANGE_CHANCE.p().construct(
        string_view::of(c"generators.JsonRoundTrip.change_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that a JSON text gets a one-character change"),
    );
}

pub static JSON_ROUND_TRIP_PARSES_PER_PAYLOAD: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_parses_per_payload() {
    JSON_ROUND_TRIP_PARSES_PER_PAYLOAD.p().construct(
        string_view::of(c"generators.JsonRoundTrip.parses_per_payload"),
        2.0,
        1.0,
        8.0,
        string_view::of(c"JSON.parse calls for each JSON text"),
    );
}

pub static JSON_ROUND_TRIP_DATA_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_data_chance() {
    JSON_ROUND_TRIP_DATA_CHANCE.p().construct(string_view::of(c"generators.JsonRoundTrip.data_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a new value is plain data (objects, arrays, numbers, strings, booleans and null) that JSON can represent"));
}

pub static JSON_ROUND_TRIP_MAX_DATA_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_data_depth() {
    JSON_ROUND_TRIP_MAX_DATA_DEPTH.p().construct(
        string_view::of(c"generators.JsonRoundTrip.max_data_depth"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"deepest nesting of objects and arrays in plain data"),
    );
}

pub static JSON_ROUND_TRIP_MAX_DATA_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_json_round_trip_max_data_elements() {
    JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p().construct(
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
pub unsafe fn json_data(cg: Ptr<CodeGen>, depth: i32) -> Ptr<Expression> {
    let r = cg.rng();
    let t = cg.tree();
    let nest = depth < JSON_ROUND_TRIP_MAX_DATA_DEPTH.p().as_int();
    match r.index(if nest { 7i32 } else { 5i32 } as usize) {
        0 => cg.number(),
        1 => cg.string(),
        2 => cg.boolean(),
        3 => null(t).cast(),
        4 => cg.integer(),
        5 => {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            let n = r.small_count(JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p().as_int(), 0.7);
            for _ in 0..n {
                elements.push_back_move(json_data(cg, depth.wrapping_add(1)));
            }
            array(t, Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0)).cast()
        }
        _ => {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            let n = r.small_count(JSON_ROUND_TRIP_MAX_DATA_ELEMENTS.p().as_int(), 0.7);
            for _ in 0..n {
                props.push_back_move(
                    prop(t, pool_name(r, n.wrapping_add(1)), json_data(cg, depth.wrapping_add(1))).cast(),
                );
            }
            object(t, Ptr::to(&mut rt::scoped(vector::new_move(props.p())).0)).cast()
        }
    }
}

/// Fuzzilli's JSONFuzzer (ProgramTemplates.swift:496-566). JSON.stringify
/// makes 1-5 JSON texts. Some texts get a one-character change: the character
/// at a fixed fraction of the length is changed with xor. Then guarded
/// JSON.parse calls read random texts. The results are declared, so that the
/// next code can use them.
pub unsafe fn gen_json_round_trip(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let json = move || id(t, string_view::of(c"JSON"));
    rt::scoped!(vector<string_view, allocator<string_view>>, texts = vector::<string_view, allocator<string_view>>::new());
    let payloads: i32 =
        1i32.wrapping_add(r.small_count(JSON_ROUND_TRIP_MAX_PAYLOADS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..payloads {
        let mut value: Ptr<Expression> = Ptr::null();
        if r.chance(JSON_ROUND_TRIP_VARIABLE_CHANCE.p().call()) {
            value = cg.variable(js_type::UNKNOWN).cast();
        }
        if value.is_null() {
            value = if r.chance(JSON_ROUND_TRIP_DATA_CHANCE.p().call()) {
                json_data(cg, 0)
            } else {
                cg.value(js_type::UNKNOWN, 1)
            };
        }
        // A BigInt or a cyclic object makes JSON.stringify throw.
        {
            let a = json().cast::<Expression>();
            let a_2 = string_view::of(c"stringify");
            let mut t_2: [Ptr<Expression>; 1] = [value];
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                t_3 = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_2.p().raw()))
            );
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t_4 = cg.declare_guarded(
                    call_method(t, a, a_2, t_3.p()).cast(),
                    js_type::STRING,
                    string_view::of(c"json")
                )
            );
            push_all(out, t_4);
        }
        texts.push_back_move(last_declared(ctx));
    }
    // ProgramTemplates.swift:511-554. Fuzzilli calls a helper function. This
    // port changes the text in place: the index is floor(fraction * length).
    for text in rt::each(texts.begin_mut().__i, texts.end_mut().__i) {
        if !r.chance(JSON_ROUND_TRIP_CHANGE_CHANCE.p().call()) {
            continue;
        }
        push(
            out,
            cg.declare(
                call_method(
                    t,
                    id(t, string_view::of(c"Math")).cast(),
                    string_view::of(c"floor"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[binary(
                            t,
                            BinaryOp::Mul,
                            num(t, r.double()).cast(),
                            member(t, id(t, *text).cast(), string_view::of(c"length")).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast(),
                js_type::NUMBER,
                string_view::of(c"i"),
            ),
        );
        let index = last_declared(ctx);
        let prefix = call_method(
            t,
            id(t, *text).cast(),
            string_view::of(c"substring"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    num(t, 0.0).cast(),
                    id(t, index).cast(),
                ])))
                .0,
            ),
        )
        .cast::<Expression>();
        let changed = call_method(
            t,
            id(t, string_view::of(c"String")).cast(),
            string_view::of(c"fromCharCode"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[binary(
                    t,
                    BinaryOp::BitXor,
                    call_method(
                        t,
                        id(t, *text).cast(),
                        string_view::of(c"charCodeAt"),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(
                                &[id(t, index).cast()],
                            )))
                            .0,
                        ),
                    )
                    .cast(),
                    num(t, r.range(1, 127) as f64).cast(),
                )
                .cast()])))
                .0,
            ),
        )
        .cast::<Expression>();
        let suffix = call_method(
            t,
            id(t, *text).cast(),
            string_view::of(c"substring"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[binary(
                    t,
                    BinaryOp::Add,
                    id(t, index).cast(),
                    num(t, 1.0).cast(),
                )
                .cast()])))
                .0,
            ),
        )
        .cast::<Expression>();
        // An undefined text (stringify threw) makes these calls throw.
        {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t_4 = cg.declare_guarded(
                    binary(t, BinaryOp::Add, binary(t, BinaryOp::Add, prefix, changed).cast(), suffix).cast(),
                    js_type::STRING,
                    string_view::of(c"json")
                )
            );
            push_all(out, t_4);
        }
        *text.m() = last_declared(ctx);
    }
    // ProgramTemplates.swift:556-562.
    let parses = (texts.size() as i32).wrapping_mul(JSON_ROUND_TRIP_PARSES_PER_PAYLOAD.p().as_int());
    for _ in 0..parses {
        let a = json().cast::<Expression>();
        let a_2 = string_view::of(c"parse");
        let mut t_2: [Ptr<Expression>; 1] = [id(t, *r.pick_mut(texts.p())).cast()];
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_3 = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_2.p().raw()))
        );
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_4 = cg.declare_guarded(call_method(t, a, a_2, t_3.p()).cast(), js_type::UNKNOWN, string_view::of(c"v"))
        );
        push_all(out, t_4);
    }
    true
}

pub unsafe fn gen_json_round_trip_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_json_round_trip(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// Fuzzilli's program templates (V8CommonProfile.swift, ProgramTemplates.swift)
/// as generators with a low weight.
pub unsafe fn template_generators(ret: Ptr<vector<ShapesGenerator, allocator<ShapesGenerator>>>) {
    *ret.m() = vector::from_initializer_list(initializer_list::of(&[ShapesGenerator { name: c"RegExpPaths".p(), description: c"regexp with an edge-case lastIndex and Symbol methods, called on the fast path and under %SetForceSlowPath(true)".p(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_regexp_paths_plain) }, ShapesGenerator { name: c"SerializerRoundTrip".p(), description: c"d8.serializer.serialize(v), change one byte, d8.serializer.deserialize(buf)".p(), weight: 0.4, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_serializer_round_trip_plain) }, ShapesGenerator { name: c"FastApiCall".p(), description: c"function calling a d8.test.FastCAPI method with typed arguments, prepared and optimized".p(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_fast_api_call_plain) }, ShapesGenerator { name: c"HomomorphicFeedback".p(), description: c"objects {p: v}.c = v .q = v from a small name pool, f(o) loads o.c, warm-up, optimize, call on all objects".p(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_homomorphic_feedback_plain) }, ShapesGenerator { name: c"ProtoAssignSeq".p(), description: c"fresh function or class with a row of g.prototype.a = v stores and a guarded new g() inside a called function".p(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_proto_assign_seq_plain) }, ShapesGenerator { name: c"MapTransitionFocus".p(), description: c"objects, makers, constructors and classes over names a-f, loads, stores, defineProperty, then %HeapObjectVerify(o)".p(), weight: 0.4, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_map_transition_focus_plain) }, ShapesGenerator { name: c"JsonRoundTrip".p(), description: c"JSON.stringify(v), sometimes one character changed, guarded JSON.parse of the texts".p(), weight: 0.4, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_json_round_trip_plain) }]));
}
