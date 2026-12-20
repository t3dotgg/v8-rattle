// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen_typed.cc

use std::ptr;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    arrow_expr, call, call_method, id, make, member, num, object, prop, str_,
};
use crate::experimental::redline::core_::builder::{JsType, Variable, js_type};
use crate::experimental::redline::core_::environment::{
    ArgKind, ArgSpec, BuiltinFunction, BuiltinGlobal, Environment, iterable,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{Expression, Identifier, Node};
use crate::experimental::redline::generators::codegen::{CodeGen, ExprDepthGuard};
use crate::experimental::redline::generators::generator::GenContext;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBuiltinGlobal, vector};
use crate::src::copies::lib::vector::VectorBool;

pub static ARGUMENT_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_reuse_chance() {
    Tunable::construct(ARGUMENT_REUSE_CHANCE.p(), string_view::of(c"codegen.argument.reuse_chance"), 0.9, 0.0, 1.0, string_view::of(c"probability that a typed object argument is a visible variable of its type, if there is one (Fuzzilli: 0.9)"));
}

pub static ARGUMENT_REUSE_PRIMITIVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_reuse_primitive_chance() {
    Tunable::construct(
        ARGUMENT_REUSE_PRIMITIVE_CHANCE.p(),
        string_view::of(c"codegen.argument.reuse_primitive_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(
            c"probability that an integer, index or length argument is a visible number variable, if there is one",
        ),
    );
}

pub static ARGUMENT_OPTIONAL_STOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_optional_stop_chance() {
    Tunable::construct(
        ARGUMENT_OPTIONAL_STOP_CHANCE.p(),
        string_view::of(c"codegen.argument.optional_stop_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a typed call stops at an optional parameter (Fuzzilli: 0.5)"),
    );
}

pub static ARGUMENT_MAX_REST_VALUES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_max_rest_values() {
    Tunable::construct(
        ARGUMENT_MAX_REST_VALUES.p(),
        string_view::of(c"codegen.argument.max_rest_values"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most values that a rest parameter takes"),
    );
}

pub static ARGUMENT_INDEX_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_index_max() {
    Tunable::construct(
        ARGUMENT_INDEX_MAX.p(),
        string_view::of(c"codegen.argument.index_max"),
        8.0,
        0.0,
        1024.0,
        string_view::of(c"largest value of a new index argument"),
    );
}

pub static ARGUMENT_LENGTH_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_length_max() {
    Tunable::construct(
        ARGUMENT_LENGTH_MAX.p(),
        string_view::of(c"codegen.argument.length_max"),
        16.0,
        0.0,
        4096.0,
        string_view::of(c"largest value of a new length or count argument"),
    );
}

pub static ARGUMENT_BOUNDARY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_boundary_chance() {
    Tunable::construct(
        ARGUMENT_BOUNDARY_CHANCE.p(),
        string_view::of(c"codegen.argument.boundary_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(
            c"probability that a new index or length argument is an interesting integer instead of a small one",
        ),
    );
}

pub static ARGUMENT_RANGE_EDGE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_range_edge_chance() {
    Tunable::construct(
        ARGUMENT_RANGE_EDGE_CHANCE.p(),
        string_view::of(c"codegen.argument.range_edge_chance"),
        0.01,
        0.0,
        1.0,
        string_view::of(c"probability that a new range argument is one past the end of its range"),
    );
}

pub static ARGUMENT_CALLBACK_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_callback_variable_chance() {
    Tunable::construct(
        ARGUMENT_CALLBACK_VARIABLE_CHANCE.p(),
        string_view::of(c"codegen.argument.callback_variable_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a callback argument is a visible function variable instead of a new arrow"),
    );
}

pub static ARGUMENT_ENUM_INVALID_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_enum_invalid_chance() {
    Tunable::construct(
        ARGUMENT_ENUM_INVALID_CHANCE.p(),
        string_view::of(c"codegen.argument.enum_invalid_chance"),
        0.02,
        0.0,
        1.0,
        string_view::of(c"probability that an enum argument is a random string that the builtin rejects"),
    );
}

pub static ARGUMENT_OPTION_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_option_key_chance() {
    Tunable::construct(
        ARGUMENT_OPTION_KEY_CHANCE.p(),
        string_view::of(c"codegen.argument.option_key_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an options bag has each key"),
    );
}

pub static ARGUMENT_ITERABLE_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_iterable_max_elements() {
    Tunable::construct(
        ARGUMENT_ITERABLE_MAX_ELEMENTS.p(),
        string_view::of(c"codegen.argument.iterable_max_elements"),
        4.0,
        0.0,
        64.0,
        string_view::of(c"most elements of a new iterable argument"),
    );
}

pub static ARGUMENT_TYPED_ARRAY_MIN_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_typed_array_min_length() {
    Tunable::construct(
        ARGUMENT_TYPED_ARRAY_MIN_LENGTH.p(),
        string_view::of(c"codegen.argument.typed_array_min_length"),
        4.0,
        0.0,
        1024.0,
        string_view::of(c"smallest length of a new typed array argument"),
    );
}

pub static ARGUMENT_TYPED_ARRAY_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_typed_array_max_length() {
    Tunable::construct(
        ARGUMENT_TYPED_ARRAY_MAX_LENGTH.p(),
        string_view::of(c"codegen.argument.typed_array_max_length"),
        16.0,
        1.0,
        4096.0,
        string_view::of(c"largest length of a new typed array argument"),
    );
}

pub static ARGUMENT_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_max_depth() {
    Tunable::construct(
        ARGUMENT_MAX_DEPTH.p(),
        string_view::of(c"codegen.argument.max_depth"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"nesting depth at which typed arguments stop making new instances"),
    );
}

pub static ARGUMENT_FACTORY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_factory_chance() {
    Tunable::construct(ARGUMENT_FACTORY_CHANCE.p(), string_view::of(c"codegen.argument.factory_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that a new instance comes from a static factory of the model (Temporal.PlainDate.from) instead of `new`"));
}

pub static TYPED_RECEIVER_RECENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_receiver_recent_chance() {
    Tunable::construct(
        TYPED_RECEIVER_RECENT_CHANCE.p(),
        string_view::of(c"codegen.typed_receiver.recent_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a typed receiver is one of the 4 most recent typed variables"),
    );
}

/// True for the types whose values are objects that the model knows well
/// enough to pick them as typed arguments with the high reuse probability.
pub unsafe fn is_object_kind(type_: JsType) -> bool {
    match type_ {
        js_type::UNKNOWN
        | js_type::NUMBER
        | js_type::STRING
        | js_type::BOOLEAN
        | js_type::BIGINT
        | js_type::SYMBOL
        | js_type::NULLISH => false,
        _ => true,
    }
}

impl CodeGen {
    /// `Name`, or `A.B` for a dotted global of the model (`Temporal.PlainDate`).
    pub unsafe fn global_path(this: *mut Self, path: string_view) -> *mut Expression {
        let mut dot = path.find_i8(b'.' as i8, 0);
        let mut e = id(Self::tree(this), path.substr_i8(0, dot)) as *mut Expression;
        while dot != usize::MAX {
            let next = path.find_i8(b'.' as i8, dot.wrapping_add(1));
            let part = path.substr_i8(
                dot.wrapping_add(1),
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
        rt::scoped!(
            vector<*const Variable, allocator<*const Variable>>,
            candidates = vector::<*const Variable, allocator<*const Variable>>::new()
        );
        for v in rt::each(
            vector::begin_mut(&raw mut (*(*this).ctx).visible).__i,
            vector::end_mut(&raw mut (*(*this).ctx).visible).__i,
        ) {
            match (*v).type_ {
                js_type::UNKNOWN
                | js_type::OBJECT
                | js_type::FUNCTION
                | js_type::CLASS
                | js_type::NULLISH
                | js_type::BOOLEAN => continue,
                _ => {}
            }
            let bt = Environment::for_type(Self::env(this), (*v).type_);
            if !bt.is_null() && !vector::empty(&raw const (*bt).methods) {
                vector::<*const Variable, allocator<*const Variable>>::push_back(&raw mut candidates, v);
            }
        }
        if vector::empty(&raw const candidates) {
            return ptr::null_mut();
        }
        let r = Self::rng(this);
        let index: usize = if Random::chance(r, Tunable::call(TYPED_RECEIVER_RECENT_CHANCE.p())) {
            Random::index(r, vector::size(&raw const candidates).min(4))
        } else {
            Random::index(r, vector::size(&raw const candidates))
        };
        id(Self::tree(this), (**vector::index_mut(&raw mut candidates, index)).name)
    }

    /// Values for a typed parameter list. The list can stop at an optional
    /// parameter, and a rest parameter takes 0 to 2 values.
    pub unsafe fn arguments_for_arg_spec(
        ret: *mut vector<*mut Expression, allocator<*mut Expression>>,
        this: *mut Self,
        params: span<ArgSpec, *const ArgSpec>,
        depth: i32,
    ) {
        let r = Self::rng(this);
        *ret = vector::new();
        let _args = rt::guard(ret);
        for spec_ in rt::each(params.begin().__i, params.end().__i) {
            if (*spec_).optional && Random::chance(r, Tunable::call(ARGUMENT_OPTIONAL_STOP_CHANCE.p())) {
                break;
            }
            if (*spec_).rest {
                let n = Random::range(r, 0, Tunable::as_int(ARGUMENT_MAX_REST_VALUES.p()) as isize) as i32;
                for _ in 0..n {
                    vector::push_back(ret, Self::argument_for(this, spec_, depth));
                }
                break;
            }
            vector::push_back(ret, Self::argument_for(this, spec_, depth));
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
        let t = Self::tree(this);
        if Self::too_deep(this) || depth > Tunable::as_int(ARGUMENT_MAX_DEPTH.p()) {
            if Self::too_deep(this) && matches!((*spec_).kind, ArgKind::Iterable) && (*spec_).type_ == js_type::PROMISE
            {
                return ast_builder::array(
                    t,
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call_method(
                        t,
                        ast_builder::id(t, string_view::of(c"Promise")) as *mut Expression,
                        string_view::of(c"resolve"),
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            num(t, 0.0) as *mut Expression
                        ])))
                        .0,
                    )
                        as *mut Expression])))
                    .0,
                ) as *mut Expression;
            }
            // Deep enough: a simple value of the coarse type ends the recursion.
            let type_: JsType = if matches!((*spec_).kind, ArgKind::Instance | ArgKind::Value) {
                (*spec_).type_
            } else {
                js_type::UNKNOWN
            };
            let id = Self::variable(this, type_);
            if !id.is_null() {
                return id as *mut Expression;
            }
            return num(t, 0.0) as *mut Expression;
        }
        let small = move |max: i32| -> *mut Expression {
            if Random::chance(r, Tunable::call(ARGUMENT_BOUNDARY_CHANCE.p())) {
                return Self::integer(this);
            }
            num(t, Random::range(r, 0, max as isize) as f64) as *mut Expression
        };
        match (*spec_).kind {
            ArgKind::Any => Self::value(this, js_type::UNKNOWN, depth),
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
                    let id = Self::variable(this, js_type::NUMBER);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                if matches!((*spec_).kind, ArgKind::Integer) {
                    return Self::integer(this);
                }
                small(if matches!((*spec_).kind, ArgKind::Index) {
                    Tunable::as_int(ARGUMENT_INDEX_MAX.p())
                } else {
                    Tunable::as_int(ARGUMENT_LENGTH_MAX.p())
                })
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
                    let id = Self::variable(this, js_type::ARRAY);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                rt::scoped!(
                    vector<*mut Expression, allocator<*mut Expression>>,
                    elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
                );
                let mut n = Random::range(r, 0, Tunable::as_int(ARGUMENT_ITERABLE_MAX_ELEMENTS.p()) as isize) as i32;
                if (*spec_).type_ == js_type::PROMISE && n == 0 {
                    n = 1; // Promise.any([]) rejects, and nothing handles it.
                }
                for _ in 0..n {
                    let mut e = Self::value(
                        this,
                        if (*spec_).type_ == js_type::PROMISE { js_type::UNKNOWN } else { (*spec_).type_ },
                        depth.wrapping_add(1),
                    );
                    if (*spec_).type_ == js_type::PROMISE && Random::coin(r) {
                        // Promises and plain values for the combinators.
                        e = call_method(
                            t,
                            ast_builder::id(t, string_view::of(c"Promise")) as *mut Expression,
                            string_view::of(c"resolve"),
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0,
                        ) as *mut Expression;
                    }
                    vector::push_back_copy(&raw mut elements, e);
                }
                let array =
                    ast_builder::array(t, &mut rt::scoped(vector::new_move(&raw mut elements)).0) as *mut Expression;
                match Random::index(r, 6) {
                    0 => make(
                        t,
                        ast_builder::id(t, string_view::of(c"Set")) as *mut Expression,
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[array]))).0,
                    ) as *mut Expression,
                    1 => call_method(
                        t,
                        array,
                        string_view::of(c"values"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ) as *mut Expression,
                    _ => array,
                }
            }
            ArgKind::Callback => {
                if Random::chance(r, Tunable::call(ARGUMENT_CALLBACK_VARIABLE_CHANCE.p())) {
                    let id = Self::variable(this, js_type::FUNCTION);
                    if !id.is_null() {
                        return id as *mut Expression;
                    }
                }
                rt::object!(nested = GenContext::nested((*this).ctx, true, true, false, false));
                rt::object!(
                    vector<*mut Expression, allocator<*mut Expression>>,
                    params = Self::parameters(
                        this,
                        nested,
                        (*spec_).min,
                        string_view::of(c"e"),
                        ptr::null_mut(),
                        ptr::null_mut()
                    )
                );
                let mut inner = Self::new(nested);
                let callback = arrow_expr(
                    t,
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    Self::expression(&raw mut inner, 2),
                    false,
                );
                vector::assign_move(&raw mut (*callback).base_function_data.params, params);
                callback as *mut Expression
            }
            ArgKind::Options => {
                let bag = Environment::options(Self::env(this), (*spec_).name);
                if bag.is_null() {
                    return Self::object_literal(this, depth);
                }
                rt::object!(chosen = VectorBool::construct_with_bool(vector::size(&raw const (*bag).keys), &false));
                let mut count: i32 = 0;
                let mut i: usize = 0;
                while i < VectorBool::size(chosen) {
                    if (*vector::index(&raw const (*bag).keys, i)).required
                        || Random::chance(r, Tunable::call(ARGUMENT_OPTION_KEY_CHANCE.p()))
                    {
                        __bit_reference::assign(&mut VectorBool::index_mut(chosen, i), true);
                        count = count.wrapping_add(1);
                    }
                    i += 1;
                }
                while count < (*bag).min_keys && count < VectorBool::size(chosen) as i32 {
                    let mut i = Random::index(r, VectorBool::size(chosen));
                    if !VectorBool::index_mut(chosen, i).to_bool() {
                        __bit_reference::assign(&mut VectorBool::index_mut(chosen, i), true);
                        count += 1;
                    }
                }
                rt::scoped!(
                    vector<*mut Node, allocator<*mut Node>>,
                    properties = vector::<*mut Node, allocator<*mut Node>>::new()
                );
                let mut i: usize = 0;
                while i < VectorBool::size(chosen) {
                    if VectorBool::index_mut(chosen, i).to_bool() {
                        vector::push_back(
                            &raw mut properties,
                            prop(
                                t,
                                (*vector::index(&raw const (*bag).keys, i)).key,
                                Self::argument_for(
                                    this,
                                    &raw const (*vector::index(&raw const (*bag).keys, i)).value,
                                    depth.wrapping_add(1),
                                ),
                            ) as *mut Node,
                        );
                    }
                    i += 1;
                }
                object(t, &mut rt::scoped(vector::new_move(&raw mut properties)).0) as *mut Expression
            }
            ArgKind::Enum => {
                let list = Environment::enum_(Self::env(this), (*spec_).name);
                if list.is_null()
                    || vector::empty(&raw const (*list).values)
                    || Random::chance(r, Tunable::call(ARGUMENT_ENUM_INVALID_CHANCE.p()))
                {
                    return Self::string(this);
                }
                str_(t, *Random::pick(r, &raw const (*list).values)) as *mut Expression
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

    /// A new object of a builtin type of the model (`new DataView(buf)`,
    /// `Temporal.PlainDate.from(...)`, `[].values()`), or nullptr.
    pub unsafe fn instance(this: *mut Self, type_: JsType, depth: i32) -> *mut Expression {
        let _guard = rt::scoped(ExprDepthGuard::new((*this).ctx));
        if Self::too_deep(this) {
            return ptr::null_mut();
        }
        let r = Self::rng(this);
        let t = Self::tree(this);
        match type_ {
            js_type::ITERATOR => {
                // Iterator is abstract: take the iterator of an iterable.
                let source = Self::argument_for(this, &iterable(js_type::UNKNOWN), depth);
                return {
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
                    (if Random::coin(r) {
                        call_method(
                            t,
                            id(t, string_view::of(c"Iterator")) as *mut Expression,
                            string_view::of(c"from"),
                            {
                                t_4 = [source];
                                *t_2.p() = vector::from_initializer_list(initializer_list::<*mut Expression>::of(
                                    &raw const t_4,
                                ));
                                t_2.live()
                            },
                        )
                    } else {
                        call_method(t, Self::array_literal(this, depth), string_view::of(c"values"), {
                            *t_3.p() = vector::new();
                            t_3.live()
                        })
                    }) as *mut Expression
                };
            }
            js_type::TYPED_ARRAY => {
                // An integer element type, so that Atomics accepts it.
                let kind = string_view::from_value(Random::pick_initializer_list(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"Int8Array".as_ptr(),
                        c"Uint8Array".as_ptr(),
                        c"Int16Array".as_ptr(),
                        c"Uint16Array".as_ptr(),
                        c"Int32Array".as_ptr(),
                        c"Uint32Array".as_ptr(),
                    ]),
                ));
                return make(
                    t,
                    id(t, kind) as *mut Expression,
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(
                        t,
                        Random::range(
                            r,
                            Tunable::as_int(ARGUMENT_TYPED_ARRAY_MIN_LENGTH.p()) as isize,
                            Tunable::as_int(ARGUMENT_TYPED_ARRAY_MAX_LENGTH.p()) as isize,
                        ) as f64,
                    )
                        as *mut Expression])))
                    .0,
                ) as *mut Expression;
            }
            js_type::ARRAY => return Self::array_literal(this, depth),
            js_type::UNKNOWN
            | js_type::NUMBER
            | js_type::STRING
            | js_type::BOOLEAN
            | js_type::BIGINT
            | js_type::SYMBOL
            | js_type::NULLISH
            | js_type::REGEXP
            | js_type::OBJECT
            | js_type::FUNCTION => return Self::value(this, type_, depth),
            _ => {}
        }
        // A static factory that returns the type (Temporal.PlainDate.from(..),
        // Temporal.now.instant()), or a typed constructor.
        if Random::chance(r, Tunable::call(ARGUMENT_FACTORY_CHANCE.p())) {
            rt::scoped!(VectorBuiltinGlobal, factories = VectorBuiltinGlobal::new());
            let range = Environment::globals(Self::env(this));
            for g in rt::each(vector::begin(range).__i, vector::end(range).__i) {
                for f in rt::each(
                    vector::begin(&raw const (*g).static_methods).__i,
                    vector::end(&raw const (*g).static_methods).__i,
                ) {
                    if (*f).result == type_ && !(*f).params.empty() {
                        VectorBuiltinGlobal::push_back(&raw mut factories, pair::with_u1(g, f));
                    }
                }
            }
            if !VectorBuiltinGlobal::empty(&raw const factories) {
                let parts = Random::pick_mut(r, &raw mut factories)
                    as *const pair<*const BuiltinGlobal, *const BuiltinFunction>;
                let g = &raw const (*parts).first;
                let f = &raw const (*parts).second;
                return {
                    rt::temp!(t_4, vector<*mut Expression, allocator<*mut Expression>>);
                    call(t, member(t, Self::global_path(this, (**g).name), (**f).name) as *mut Expression, {
                        Self::arguments_for_arg_spec(t_4.p(), this, (**f).params, depth);
                        t_4.live()
                    }) as *mut Expression
                };
            }
        }
        rt::object!(
            vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>,
            constructors = Environment::constructors_of(Self::env(this), type_)
        );
        if vector::empty(constructors) {
            return ptr::null_mut();
        }
        let g = *Random::pick_mut(r, constructors);
        if (*g).params.empty() {
            let f = BuiltinFunction {
                name: (*g).name,
                min_args: (*g).min_args,
                max_args: (*g).max_args,
                result: (*g).instance_type,
                args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            return {
                rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                make(t, Self::global_path(this, (*g).name), {
                    Self::arguments(t_2.p(), this, &raw const f);
                    t_2.live()
                }) as *mut Expression
            };
        }
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            make(t, Self::global_path(this, (*g).name), {
                Self::arguments_for_arg_spec(t_2.p(), this, (*g).params, depth);
                t_2.live()
            }) as *mut Expression
        }
    }
}
