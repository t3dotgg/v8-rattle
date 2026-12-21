// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen_typed.cc

use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    arrow_expr, call, call_method, id, make, member, num, object, prop, str_,
};
use crate::experimental::redline::core_::builder::{JsType, Variable, js_type};
use crate::experimental::redline::core_::environment::{ArgKind, ArgSpec, BuiltinFunction, BuiltinGlobal, iterable};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{Expression, Identifier, Node};
use crate::experimental::redline::generators::codegen::{CodeGen, ExprDepthGuard};
use crate::experimental::redline::generators::generator::GenContext;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBuiltinGlobal, vector};
use crate::src::copies::lib::vector::VectorBool;
use rt::{Place as _, Ptr, Text as _};

pub static ARGUMENT_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_reuse_chance() {
    ARGUMENT_REUSE_CHANCE.p().construct(string_view::of(c"codegen.argument.reuse_chance"), 0.9, 0.0, 1.0, string_view::of(c"probability that a typed object argument is a visible variable of its type, if there is one (Fuzzilli: 0.9)"));
}

pub static ARGUMENT_REUSE_PRIMITIVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_reuse_primitive_chance() {
    ARGUMENT_REUSE_PRIMITIVE_CHANCE.p().construct(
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
    ARGUMENT_OPTIONAL_STOP_CHANCE.p().construct(
        string_view::of(c"codegen.argument.optional_stop_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a typed call stops at an optional parameter (Fuzzilli: 0.5)"),
    );
}

pub static ARGUMENT_MAX_REST_VALUES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_max_rest_values() {
    ARGUMENT_MAX_REST_VALUES.p().construct(
        string_view::of(c"codegen.argument.max_rest_values"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most values that a rest parameter takes"),
    );
}

pub static ARGUMENT_INDEX_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_index_max() {
    ARGUMENT_INDEX_MAX.p().construct(
        string_view::of(c"codegen.argument.index_max"),
        8.0,
        0.0,
        1024.0,
        string_view::of(c"largest value of a new index argument"),
    );
}

pub static ARGUMENT_LENGTH_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_length_max() {
    ARGUMENT_LENGTH_MAX.p().construct(
        string_view::of(c"codegen.argument.length_max"),
        16.0,
        0.0,
        4096.0,
        string_view::of(c"largest value of a new length or count argument"),
    );
}

pub static ARGUMENT_BOUNDARY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_boundary_chance() {
    ARGUMENT_BOUNDARY_CHANCE.p().construct(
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
    ARGUMENT_RANGE_EDGE_CHANCE.p().construct(
        string_view::of(c"codegen.argument.range_edge_chance"),
        0.01,
        0.0,
        1.0,
        string_view::of(c"probability that a new range argument is one past the end of its range"),
    );
}

pub static ARGUMENT_CALLBACK_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_callback_variable_chance() {
    ARGUMENT_CALLBACK_VARIABLE_CHANCE.p().construct(
        string_view::of(c"codegen.argument.callback_variable_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a callback argument is a visible function variable instead of a new arrow"),
    );
}

pub static ARGUMENT_ENUM_INVALID_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_enum_invalid_chance() {
    ARGUMENT_ENUM_INVALID_CHANCE.p().construct(
        string_view::of(c"codegen.argument.enum_invalid_chance"),
        0.02,
        0.0,
        1.0,
        string_view::of(c"probability that an enum argument is a random string that the builtin rejects"),
    );
}

pub static ARGUMENT_OPTION_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_option_key_chance() {
    ARGUMENT_OPTION_KEY_CHANCE.p().construct(
        string_view::of(c"codegen.argument.option_key_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an options bag has each key"),
    );
}

pub static ARGUMENT_ITERABLE_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_iterable_max_elements() {
    ARGUMENT_ITERABLE_MAX_ELEMENTS.p().construct(
        string_view::of(c"codegen.argument.iterable_max_elements"),
        4.0,
        0.0,
        64.0,
        string_view::of(c"most elements of a new iterable argument"),
    );
}

pub static ARGUMENT_TYPED_ARRAY_MIN_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_typed_array_min_length() {
    ARGUMENT_TYPED_ARRAY_MIN_LENGTH.p().construct(
        string_view::of(c"codegen.argument.typed_array_min_length"),
        4.0,
        0.0,
        1024.0,
        string_view::of(c"smallest length of a new typed array argument"),
    );
}

pub static ARGUMENT_TYPED_ARRAY_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_typed_array_max_length() {
    ARGUMENT_TYPED_ARRAY_MAX_LENGTH.p().construct(
        string_view::of(c"codegen.argument.typed_array_max_length"),
        16.0,
        1.0,
        4096.0,
        string_view::of(c"largest length of a new typed array argument"),
    );
}

pub static ARGUMENT_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_max_depth() {
    ARGUMENT_MAX_DEPTH.p().construct(
        string_view::of(c"codegen.argument.max_depth"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"nesting depth at which typed arguments stop making new instances"),
    );
}

pub static ARGUMENT_FACTORY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_argument_factory_chance() {
    ARGUMENT_FACTORY_CHANCE.p().construct(string_view::of(c"codegen.argument.factory_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that a new instance comes from a static factory of the model (Temporal.PlainDate.from) instead of `new`"));
}

pub static TYPED_RECEIVER_RECENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_receiver_recent_chance() {
    TYPED_RECEIVER_RECENT_CHANCE.p().construct(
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
    pub unsafe fn global_path(&self, path: string_view) -> Ptr<Expression> {
        let mut dot = path.find_i8(b'.' as i8, 0);
        let mut e = id(self.tree(), path.substr_i8(0, dot)).cast::<Expression>();
        while dot != usize::MAX {
            let next = path.find_i8(b'.' as i8, dot.wrapping_add(1));
            let part = path.substr_i8(
                dot.wrapping_add(1),
                if next == usize::MAX { usize::MAX } else { next.wrapping_sub(dot).wrapping_sub(1) },
            );
            e = member(self.tree(), e, part).cast();
            dot = next;
        }
        e
    }

    /// A visible variable whose type has methods of its own in the model (not
    /// a plain object or function), or nullptr.
    pub unsafe fn typed_receiver(&self) -> Ptr<Identifier> {
        rt::scoped!(
            vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
            candidates = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
        );
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            match v.type_ {
                js_type::UNKNOWN
                | js_type::OBJECT
                | js_type::FUNCTION
                | js_type::CLASS
                | js_type::NULLISH
                | js_type::BOOLEAN => continue,
                _ => {}
            }
            let bt = self.env().for_type(v.type_);
            if !bt.is_null() && !bt.methods.empty() {
                candidates.push_back_move(v);
            }
        }
        if candidates.empty() {
            return Ptr::null();
        }
        let r = self.rng();
        let index: usize = if r.chance(TYPED_RECEIVER_RECENT_CHANCE.p().call()) {
            r.index(candidates.size().min(4))
        } else {
            r.index(candidates.size())
        };
        id(self.tree(), (*candidates.index_mut(index)).name)
    }

    /// Values for a typed parameter list. The list can stop at an optional
    /// parameter, and a rest parameter takes 0 to 2 values.
    pub unsafe fn arguments_for_arg_spec(
        &self,
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        params: span<ArgSpec>,
        depth: i32,
    ) {
        let r = self.rng();
        *ret.m() = vector::new();
        let _args = rt::guard(ret);
        for spec_ in rt::each(params.begin().__i, params.end().__i) {
            if spec_.optional && r.chance(ARGUMENT_OPTIONAL_STOP_CHANCE.p().call()) {
                break;
            }
            if spec_.rest {
                let n = r.range(0, ARGUMENT_MAX_REST_VALUES.p().as_int() as isize) as i32;
                for _ in 0..n {
                    ret.push_back_move(self.argument_for(spec_, depth));
                }
                break;
            }
            ret.push_back_move(self.argument_for(spec_, depth));
        }
        core::mem::forget(_args);
    }

    // --- typed builtin arguments (Fuzzilli: findOrGenerateArguments and
    // generateTypeInternal, ProgramBuilder.swift:709-1084) ----------------------

    /// A value for one typed parameter: a visible variable of the kind, or a
    /// new value of the kind. A new value can be an enum string, an options
    /// bag, or an instance that its typed constructor makes.
    pub unsafe fn argument_for(&self, spec_: Ptr<ArgSpec>, depth: i32) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        let r = self.rng();
        let t = self.tree();
        if self.too_deep() || depth > ARGUMENT_MAX_DEPTH.p().as_int() {
            if self.too_deep() && matches!(spec_.kind, ArgKind::Iterable) && spec_.type_ == js_type::PROMISE {
                return ast_builder::array(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call_method(
                            t,
                            ast_builder::id(t, string_view::of(c"Promise")).cast(),
                            string_view::of(c"resolve"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    num(t, 0.0).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast();
            }
            // Deep enough: a simple value of the coarse type ends the recursion.
            let type_: JsType =
                if matches!(spec_.kind, ArgKind::Instance | ArgKind::Value) { spec_.type_ } else { js_type::UNKNOWN };
            let id = self.variable(type_);
            if !id.is_null() {
                return id.cast();
            }
            return num(t, 0.0).cast();
        }
        let small = move |max: i32| -> Ptr<Expression> {
            if r.chance(ARGUMENT_BOUNDARY_CHANCE.p().call()) {
                return self.integer();
            }
            num(t, r.range(0, max as isize) as f64).cast()
        };
        match spec_.kind {
            ArgKind::Any => self.value(js_type::UNKNOWN, depth),
            ArgKind::Value => {
                if is_object_kind(spec_.type_) && r.chance(ARGUMENT_REUSE_CHANCE.p().call()) {
                    let id = self.variable(spec_.type_);
                    if !id.is_null() {
                        return id.cast();
                    }
                }
                self.value(spec_.type_, depth)
            }
            ArgKind::Integer | ArgKind::Index | ArgKind::Length => {
                if r.chance(ARGUMENT_REUSE_PRIMITIVE_CHANCE.p().call()) {
                    let id = self.variable(js_type::NUMBER);
                    if !id.is_null() {
                        return id.cast();
                    }
                }
                if matches!(spec_.kind, ArgKind::Integer) {
                    return self.integer();
                }
                small(if matches!(spec_.kind, ArgKind::Index) {
                    ARGUMENT_INDEX_MAX.p().as_int()
                } else {
                    ARGUMENT_LENGTH_MAX.p().as_int()
                })
            }
            ArgKind::Range => {
                let mut value = r.range(spec_.min as isize, spec_.max as isize);
                if r.chance(ARGUMENT_RANGE_EDGE_CHANCE.p().call()) {
                    value = if r.coin() { spec_.min as isize - 1 } else { spec_.max as isize + 1 };
                }
                num(t, value as f64).cast()
            }
            ArgKind::Iterable => {
                if r.chance(ARGUMENT_REUSE_CHANCE.p().call()) {
                    let id = self.variable(js_type::ARRAY);
                    if !id.is_null() {
                        return id.cast();
                    }
                }
                rt::scoped!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                );
                let mut n = r.range(0, ARGUMENT_ITERABLE_MAX_ELEMENTS.p().as_int() as isize) as i32;
                if spec_.type_ == js_type::PROMISE && n == 0 {
                    n = 1; // Promise.any([]) rejects, and nothing handles it.
                }
                for _ in 0..n {
                    let mut e = self.value(
                        if spec_.type_ == js_type::PROMISE { js_type::UNKNOWN } else { spec_.type_ },
                        depth.wrapping_add(1),
                    );
                    if spec_.type_ == js_type::PROMISE && r.coin() {
                        // Promises and plain values for the combinators.
                        e = call_method(
                            t,
                            ast_builder::id(t, string_view::of(c"Promise")).cast(),
                            string_view::of(c"resolve"),
                            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
                        )
                        .cast();
                    }
                    elements.push_back_copy(e);
                }
                let array = ast_builder::array(t, Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0))
                    .cast::<Expression>();
                match r.index(6) {
                    0 => make(
                        t,
                        ast_builder::id(t, string_view::of(c"Set")).cast(),
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[array]))).0),
                    )
                    .cast(),
                    1 => call_method(
                        t,
                        array,
                        string_view::of(c"values"),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                    _ => array,
                }
            }
            ArgKind::Callback => {
                if r.chance(ARGUMENT_CALLBACK_VARIABLE_CHANCE.p().call()) {
                    let id = self.variable(js_type::FUNCTION);
                    if !id.is_null() {
                        return id.cast();
                    }
                }
                rt::object!(GenContext, nested = self.ctx.nested(true, true, false, false));
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    params = self.parameters(nested, spec_.min, string_view::of(c"e"), Ptr::null(), Ptr::null())
                );
                let inner = Self::new(nested);
                let callback = arrow_expr(
                    t,
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    inner.expression(2),
                    false,
                );
                callback.base_function_data.params.assign_move(params);
                callback.cast()
            }
            ArgKind::Options => {
                let bag = self.env().options(spec_.name);
                if bag.is_null() {
                    return self.object_literal(depth);
                }
                rt::object!(chosen = VectorBool::construct_with_bool(bag.keys.size(), Ptr::to(&mut false)));
                let mut count: i32 = 0;
                let mut i: usize = 0;
                while i < chosen.size() {
                    if bag.keys.index(i).required || r.chance(ARGUMENT_OPTION_KEY_CHANCE.p().call()) {
                        Ptr::to(&mut chosen.index_mut(i)).assign(true);
                        count = count.wrapping_add(1);
                    }
                    i += 1;
                }
                while count < bag.min_keys && count < chosen.size() as i32 {
                    let mut i = r.index(chosen.size());
                    if !chosen.index_mut(i).to_bool() {
                        Ptr::to(&mut chosen.index_mut(i)).assign(true);
                        count += 1;
                    }
                }
                rt::scoped!(
                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                    properties = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
                );
                let mut i: usize = 0;
                while i < chosen.size() {
                    if chosen.index_mut(i).to_bool() {
                        properties.push_back_move(
                            prop(
                                t,
                                bag.keys.index(i).key,
                                self.argument_for(bag.keys.index(i).value.p(), depth.wrapping_add(1)),
                            )
                            .cast(),
                        );
                    }
                    i += 1;
                }
                object(t, Ptr::to(&mut rt::scoped(vector::new_move(properties.p())).0)).cast()
            }
            ArgKind::Enum => {
                let list = self.env().enum_(spec_.name);
                if list.is_null() || list.values.empty() || r.chance(ARGUMENT_ENUM_INVALID_CHANCE.p().call()) {
                    return self.string();
                }
                str_(t, *r.pick(list.values.p())).cast()
            }
            ArgKind::Instance => {
                if r.chance(ARGUMENT_REUSE_CHANCE.p().call()) {
                    let id = self.variable(spec_.type_);
                    if !id.is_null() {
                        return id.cast();
                    }
                }
                let mut e = self.instance(spec_.type_, depth.wrapping_add(1));
                if !e.is_null() {
                    return e;
                }
                self.value(spec_.type_, depth)
            }
        }
    }

    /// A new object of a builtin type of the model (`new DataView(buf)`,
    /// `Temporal.PlainDate.from(...)`, `[].values()`), or nullptr.
    pub unsafe fn instance(&self, type_: JsType, depth: i32) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return Ptr::null();
        }
        let r = self.rng();
        let t = self.tree();
        match type_ {
            js_type::ITERATOR => {
                // Iterator is abstract: take the iterator of an iterable.
                let source = self.argument_for(Ptr::to(&mut iterable(js_type::UNKNOWN)), depth);
                let mut t_4 = rt::room!([Ptr<Expression>; 1]);
                rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                rt::temp!(t_3, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                return (if r.coin() {
                    let a = id(t, string_view::of(c"Iterator")).cast::<Expression>();
                    let a_2 = string_view::of(c"from");
                    t_4 = [source];
                    *t_2.p().m() =
                        vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_4.p().raw()));
                    call_method(t, a, a_2, t_2.live())
                } else {
                    let a = self.array_literal(depth);
                    let a_2 = string_view::of(c"values");
                    *t_3.p().m() = vector::new();
                    call_method(t, a, a_2, t_3.live())
                })
                .cast();
            }
            js_type::TYPED_ARRAY => {
                // An integer element type, so that Atomics accepts it.
                let kind = string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"Int8Array".p(),
                    c"Uint8Array".p(),
                    c"Int16Array".p(),
                    c"Uint16Array".p(),
                    c"Int32Array".p(),
                    c"Uint32Array".p(),
                ])));
                return make(
                    t,
                    id(t, kind).cast(),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(
                            t,
                            r.range(
                                ARGUMENT_TYPED_ARRAY_MIN_LENGTH.p().as_int() as isize,
                                ARGUMENT_TYPED_ARRAY_MAX_LENGTH.p().as_int() as isize,
                            ) as f64,
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast();
            }
            js_type::ARRAY => return self.array_literal(depth),
            js_type::UNKNOWN
            | js_type::NUMBER
            | js_type::STRING
            | js_type::BOOLEAN
            | js_type::BIGINT
            | js_type::SYMBOL
            | js_type::NULLISH
            | js_type::REGEXP
            | js_type::OBJECT
            | js_type::FUNCTION => return self.value(type_, depth),
            _ => {}
        }
        // A static factory that returns the type (Temporal.PlainDate.from(..),
        // Temporal.now.instant()), or a typed constructor.
        if r.chance(ARGUMENT_FACTORY_CHANCE.p().call()) {
            rt::scoped!(VectorBuiltinGlobal, factories = VectorBuiltinGlobal::new());
            let range = self.env().globals();
            for g in rt::each(range.begin().__i, range.end().__i) {
                for f in rt::each(g.static_methods.begin().__i, g.static_methods.end().__i) {
                    if f.result == type_ && !f.params.empty() {
                        factories.push_back_move(pair::with_u1(g, f));
                    }
                }
            }
            if !factories.empty() {
                let parts = r.pick_mut(factories.p());
                let g = parts.first.p();
                let f = parts.second.p();
                let a = member(t, self.global_path((*g).name), (*f).name).cast::<Expression>();
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    t_4 = self.arguments_for_arg_spec((*f).params, depth)
                );
                return call(t, a, t_4).cast();
            }
        }
        rt::object!(
            vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
            constructors = self.env().constructors_of(type_)
        );
        if constructors.empty() {
            return Ptr::null();
        }
        let g = *r.pick_mut(constructors);
        if g.params.empty() {
            let f = BuiltinFunction {
                name: g.name,
                min_args: g.min_args,
                max_args: g.max_args,
                result: g.instance_type,
                args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
                params: span::new(),
            };
            let a = self.global_path(g.name);
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = self.arguments(f.p()));
            return make(t, a, t_2).cast();
        }
        let a = self.global_path(g.name);
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_2 = self.arguments_for_arg_spec(g.params, depth)
        );
        make(t, a, t_2).cast()
    }
}
