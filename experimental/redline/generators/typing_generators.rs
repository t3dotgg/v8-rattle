// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/typing_generators.cc, experimental/redline/generators/typing_generators.h

use std::marker::PhantomData;
use crate::experimental::redline::copies::lib::functional;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, assign, binary, block, break_, call, call_method, const_, counted_loop, declare, expr_stmt, id, let_, make,
    member, num, object, prop, prop_expression, rest, return_, seq, str_, try_, update, with_default, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, js_type};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, Expression, FunctionData, FunctionDeclaration, Identifier, Node, Property, Statement, UpdateOp,
    VariableKind,
};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::experimental::redline::generators::generators::FnGenerator;
use crate::lib::algorithm::find_ptr_wrap_iter_3;
use crate::lib::functional::function;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorExpression, vector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use rt::{Place as _, Ptr, Text as _};

/// The argument lists for the calls of one function in a JIT warm-up, after
/// Fuzzilli's chooseArgumentLists() (V8CommonProfile.swift:155-194). The
/// first call gets the first list. A later call reuses an earlier list with
/// a given probability, else it gets a new list. There are at most
/// `max_lists` lists. A reused list is a copy of the same expressions, so
/// that the function sees the same types again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentLists {
    pub cg: Ptr<CodeGen>,
    pub make: function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    pub max_lists: usize,
    pub lists: VectorExpression,
}

impl ArgumentLists {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.lists.destroy_2();
        self.make.destroy();
    }
}

impl rt::Destroy for ArgumentLists {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArgumentLists) { ArgumentLists::destroy(&*this) }
}

impl ArgumentLists {
    // --- helpers
    // -------------------------------------------------------------------

    pub unsafe fn construct(
        &self,
        cg: Ptr<CodeGen>,
        make: Ptr<function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>>>,
        max_lists: i32,
    ) {
        self.m().cg = cg;
        self.m().make = function::new_move(make);
        self.m().max_lists = max_lists.max(1) as usize;
        self.m().lists = VectorExpression::new();
    }

    pub unsafe fn copy(
        &self,
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        list: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ) {
        *ret.m() = vector::new();
        let _copy = rt::guard(ret);
        ret.reserve(list.size());
        let begin = list.begin();
        let end = list.end();
        while !eq_wrap_iter(begin, end) {
            let e = *begin.deref();
            ret.push_back_move((*self.cg.tree()).clone_node(e));
            begin.inc();
        }
        core::mem::forget(_copy);
    }

    /// The arguments for the next call.
    pub unsafe fn next(&self, ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>, reuse_chance: f64) {
        let r = self.cg.rng();
        if self.lists.empty() || (self.lists.size() < self.max_lists && !r.chance(reuse_chance)) {
            {
                rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = self.make.call());
                self.lists.push_back(t);
            }
            // The stored list stays unused in the tree: each call gets a copy.
            self.copy(ret, self.lists.back_mut());
            return;
        }
        self.copy(ret, self.lists.index_mut(r.index(self.lists.size())));
    }

    /// Arguments of other types than the first list, for a call that makes
    /// the optimized code deoptimize. Empty if the first list is empty.
    pub unsafe fn other_types(&self, ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        if self.lists.empty() {
            core::mem::forget(_result);
            return;
        }
        let r = self.cg.rng();
        let range = self.lists.front_mut();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !eq_wrap_iter(begin, end) {
            let arg = *begin.deref();
            let old_type = argument_type(self.cg.ctx(), arg);
            let mut type_ = old_type;
            while type_ == old_type {
                type_ = *OTHER_TYPES_TYPES
                    .p()
                    .cast::<JsType>()
                    .add(r.index(rt::len(OTHER_TYPES_TYPES.p()) / size_of::<JsType>()));
            }
            ret.push_back_move(self.cg.value(type_, 1));
            begin.inc();
        }
        core::mem::forget(_result);
    }
}

pub static OTHER_TYPES_TYPES: rt::Const<[JsType; 8]> = rt::Const::new([
    js_type::NUMBER,
    js_type::STRING,
    js_type::BOOLEAN,
    js_type::OBJECT,
    js_type::ARRAY,
    js_type::NULLISH,
    js_type::BIGINT,
    js_type::FUNCTION,
]);

/// The type of an argument expression: the type of the visible variable
/// that it names, or the guess for the expression.
pub unsafe fn argument_type(ctx: Ptr<GenContext>, argument: Ptr<Expression>) -> JsType {
    let id = argument.as_::<Identifier, { Identifier::KIND as u8 }>();
    if !id.is_null() {
        for v in rt::each(ctx.visible.begin().__i, ctx.visible.end().__i) {
            if eq(v.name, id.name) {
                return v.type_;
            }
        }
    }
    Builder::guess_type(argument)
}

pub static ITERABLE_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_max_length() {
    ITERABLE_MAX_LENGTH.p().construct(
        string_view::of(c"generators.Iterable.max_length"),
        4.0,
        1.0,
        64.0,
        string_view::of(
            c"most values of a new Map, Set, generator or custom iterable that a destructuring source makes",
        ),
    );
}

/// `{[Symbol.iterator]: function() { let i = 0; return {next: function() {
/// return {done: i >= n, value: i++}; }}; }}`: a custom iterable with a
/// counter (Fuzzilli's IteratorGenerator, CodeGenerators.swift:3550).
pub unsafe fn custom_iterable(ctx: Ptr<GenContext>, length: i32) -> Ptr<Expression> {
    let t = ctx.tree();
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    let result = object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                prop(
                    t,
                    string_view::of(c"done"),
                    binary(t, BinaryOp::GreaterThanEq, id(t, counter).cast(), num(t, length as f64).cast()).cast(),
                )
                .cast(),
                prop(t, string_view::of(c"value"), update(t, UpdateOp::Increment, false, id(t, counter).cast()).cast())
                    .cast(),
            ])))
            .0,
        ),
    )
    .cast::<Expression>();
    let next = ast_builder::function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(t, result).cast()]))).0),
        false,
        false,
    )
    .cast::<Expression>();
    let iterator = object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                t,
                string_view::of(c"next"),
                next,
            )
            .cast()])))
            .0,
        ),
    )
    .cast::<Expression>();
    let method = ast_builder::function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                let_(t, counter, num(t, 0.0).cast()).cast(),
                return_(t, iterator).cast(),
            ])))
            .0,
        ),
        false,
        false,
    )
    .cast::<Expression>();
    object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop_expression(
                t,
                member(t, id(t, string_view::of(c"Symbol")).cast(), string_view::of(c"iterator")).cast(),
                method,
                /* computed= */ true,
            )
            .cast()])))
            .0,
        ),
    )
    .cast()
}

/// An iterable of any kind. It is a visible array, string, Map, Set or typed
/// array, or an iterator over one of them. It can also be a new Map or Set,
/// a generator object, or an object with a [Symbol.iterator] method.
pub unsafe fn iterable_source(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    let length: i32 = 1i32.wrapping_add(r.small_count(ITERABLE_MAX_LENGTH.p().as_int().wrapping_sub(1), 0.5));
    match r.index(9) {
        0 => {
            let v = cg.variable(js_type::ARRAY);
            if !v.is_null() {
                return v.cast();
            }
        }
        1 => {
            let v = cg.variable(js_type::STRING);
            if !v.is_null() {
                return v.cast();
            }
        }
        2 => {
            let v = cg.variable(if r.coin() { js_type::MAP } else { js_type::SET });
            if !v.is_null() {
                return if r.coin() {
                    v.cast()
                } else {
                    call_method(
                        t,
                        v.cast(),
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"entries".p(),
                            c"keys".p(),
                            c"values".p(),
                        ]))),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast()
                };
            }
        }
        3 => {
            let v = cg.variable(js_type::TYPED_ARRAY);
            if !v.is_null() {
                return v.cast();
            }
        }
        4 => {
            // new Map([[k, v], ...])
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                entries = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            for _ in 0..length {
                entries.push_back_move(
                    array(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                cg.value(js_type::UNKNOWN, 1),
                                cg.value(js_type::UNKNOWN, 1),
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                );
            }
            return make(
                t,
                id(t, string_view::of(c"Map")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[array(
                        t,
                        Ptr::to(&mut rt::scoped(vector::new_move(entries.p())).0),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast();
        }
        5 => {
            return make(
                t,
                id(t, string_view::of(c"Set")).cast(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.array_literal(1)]))).0),
            )
            .cast();
        }
        6 => {
            // A generator object of a function that yields some values.
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            for _ in 0..length {
                body.push_back_move(expr_stmt(t, yield_(t, cg.value(js_type::UNKNOWN, 1), false).cast()).cast());
            }
            return call(
                t,
                ast_builder::function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                    false,
                    true,
                )
                .cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast();
        }
        7 => return custom_iterable(ctx, length),
        _ => {}
    }
    cg.array_literal(1)
}

pub unsafe fn t(ctx: Ptr<GenContext>) -> Ptr<Tree> { ctx.tree() }

/// A visible function, or a new function declaration (appended to `out`)
/// if none is visible and the depth allows one. nullptr if neither exists.
/// `*is_generator` tells if the function is a new generator function.
pub unsafe fn existing_or_new_function(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_generator: Ptr<bool>,
) -> Ptr<Identifier> {
    *is_generator.m() = false;
    let f = cg.variable(js_type::FUNCTION);
    if !f.is_null() {
        return f;
    }
    let declare = ctx.generators.find(string_view::of(c"FunctionDecl"));
    if declare.is_null() || ctx.depth >= ctx.max_depth {
        return Ptr::null();
    }
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        decl = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if !declare.cast::<FnGenerator>().generate(ctx, decl.p()) || decl.empty() {
        return Ptr::null();
    }
    let fn_ = (*decl.front_mut()).as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>();
    if fn_.is_null() || rt::base_after!(fn_, Statement, FunctionData).name.is_null() {
        return Ptr::null();
    }
    // Only the declaration: the loop makes the calls.
    out.push_back_move(fn_.cast());
    *is_generator.m() = rt::base_after!(fn_, Statement, FunctionData).is_generator;
    id(t(ctx), rt::base_after!(fn_, Statement, FunctionData).name.name)
}

// --- functions and JIT
// ---------------------------------------------------------

pub static HOT_LOOP_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_hot_loop_iterations() {
    HOT_LOOP_ITERATIONS.p().construct(
        string_view::of(c"generators.HotLoop.iterations"),
        1e02,
        2.0,
        1e04,
        string_view::of(c"iterations of the loop that calls the function"),
    );
}

pub static HOT_LOOP_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_hot_loop_guard_chance() {
    HOT_LOOP_GUARD_CHANCE.p().construct(string_view::of(c"generators.HotLoop.guard_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that the call is in a try block whose handler ends the loop, so that an exception does not end the program"));
}

/// Fuzzilli's ForceJITCompilationThroughLoopGenerator
/// (V8CommonProfile.swift:142-151). A loop calls an existing function many
/// times with the same arguments. The function then gets stable feedback,
/// and the JIT tiers compile it without a %Optimize... call.
pub unsafe fn gen_hot_loop(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut is_generator = false;
    let f = existing_or_new_function(ctx, cg, out, is_generator.p());
    if f.is_null() {
        return false;
    }
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    rt::object!(GenContext, loop_ = ctx.inner(true, false));
    loop_.declare(counter, js_type::NUMBER, true);
    let lcg = CodeGen::new(loop_);
    // One call expression: each iteration evaluates the same arguments.
    let mut call = lcg.call_with_arguments(id(t, f.name).cast(), 3).cast::<Expression>();
    if is_generator {
        // The call only makes the generator object. next() runs the body.
        call = call_method(
            t,
            call,
            string_view::of(c"next"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast();
    }
    let mut body = lcg.stmt(call);
    if r.chance(HOT_LOOP_GUARD_CHANCE.p().call()) {
        // A function that throws once usually throws in each iteration, so
        // the handler ends the loop.
        body = try_(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[body]))).0),
            ctx.builder.fresh_name(string_view::of(c"e")),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    break_(t, string_view::new()).cast()
                ])))
                .0,
            ),
            Ptr::null(),
        )
        .cast();
    }
    out.push_back_move(
        counted_loop(
            t,
            counter,
            num(t, HOT_LOOP_ITERATIONS.p().as_int() as f64).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[body]))).0)).cast(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_hot_loop_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_hot_loop(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- destructuring
// -------------------------------------------------------------

/// True if a variable that code may assign to is visible: Fuzzilli's
/// reassigning generators need one (they use randomJsVariable()).
pub unsafe fn has_mutable_variable(ctx: Ptr<GenContext>) -> bool {
    for v in rt::each(ctx.visible.begin().__i, ctx.visible.end().__i) {
        if !v.is_constant && !eq(v.name, string_view::of(c"arguments")) && !eq(v.name, string_view::of(c"eval")) {
            return true;
        }
    }
    false
}

/// A key for an object pattern: a property name of the environment. Names
/// like "Symbol.iterator" become computed keys, other names that are not
/// identifiers become string keys.
pub unsafe fn pattern_property(ctx: Ptr<GenContext>, name: string_view, value: Ptr<Expression>) -> Ptr<Property> {
    let t = ctx.tree();
    if is_identifier_name(name) {
        return prop(t, name, value);
    }
    if name.starts_with_str_2(c"Symbol.".p()) {
        return prop_expression(
            t,
            member(t, id(t, string_view::of(c"Symbol")).cast(), name.substr_i8(7, usize::MAX)).cast(),
            value,
            /* computed= */ true,
        );
    }
    prop_expression(t, str_(t, name).cast(), value, /* computed= */ false)
}

/// Names for the properties of an object pattern: the known keys of the
/// source first, if any (Fuzzilli's randomProperty()), then names of the
/// environment. No name is used twice.
pub unsafe fn pattern_keys(
    ret: Ptr<vector<string_view, allocator<string_view>>>,
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    source: Ptr<Expression>,
    count: i32,
) {
    rt::scoped!(vector<string_view, allocator<string_view>>, known = vector::<string_view, allocator<string_view>>::new());
    let id = source.as_::<Identifier, { Identifier::KIND as u8 }>();
    if !id.is_null() {
        let info = ctx.builder.info_of(id.name);
        if !info.is_null() {
            for key in rt::each(info.keys.begin().__i, info.keys.end().__i) {
                known.push_back_copy(key.name);
            }
        }
    }
    *ret.m() = vector::new();
    let _keys = rt::guard(ret);
    for _ in 0..count {
        let name: string_view =
            if !known.empty() && ctx.rng().coin() { *ctx.rng().pick_mut(known.p()) } else { cg.property_name() };
        if !eq(name, string_view::of(c"__proto__"))
            && eq_wrap_iter(find_ptr_wrap_iter_3(ret.begin_mut(), ret.end_mut(), name.p()), ret.end_mut())
        {
            ret.push_back_copy(name);
        }
    }
    core::mem::forget(_keys);
}

pub static DESTRUCTURING_ASSIGN_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_array_chance() {
    DESTRUCTURING_ASSIGN_ARRAY_CHANCE.p().construct(
        string_view::of(c"generators.DestructuringAssign.array_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of an array pattern rather than an object pattern"),
    );
}

pub static DESTRUCTURING_ASSIGN_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_max_elements() {
    DESTRUCTURING_ASSIGN_MAX_ELEMENTS.p().construct(
        string_view::of(c"generators.DestructuringAssign.max_elements"),
        5.0,
        1.0,
        16.0,
        string_view::of(c"most elements and holes of an array pattern"),
    );
}

pub static DESTRUCTURING_ASSIGN_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_element_chance() {
    DESTRUCTURING_ASSIGN_ELEMENT_CHANCE.p().construct(
        string_view::of(c"generators.DestructuringAssign.element_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that an element of an array pattern has a target rather than a hole"),
    );
}

pub static DESTRUCTURING_ASSIGN_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_max_properties() {
    DESTRUCTURING_ASSIGN_MAX_PROPERTIES.p().construct(
        string_view::of(c"generators.DestructuringAssign.max_properties"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most properties of an object pattern"),
    );
}

pub static DESTRUCTURING_ASSIGN_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_rest_chance() {
    DESTRUCTURING_ASSIGN_REST_CHANCE.p().construct(
        string_view::of(c"generators.DestructuringAssign.rest_chance"),
        0.33,
        0.0,
        1.0,
        string_view::of(c"probability that the pattern ends with a ...rest target"),
    );
}

pub static DESTRUCTURING_ASSIGN_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_assign_default_chance() {
    DESTRUCTURING_ASSIGN_DEFAULT_CHANCE.p().construct(
        string_view::of(c"generators.DestructuringAssign.default_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a target gets a default value"),
    );
}

/// Fuzzilli's DestructArrayAndReassignGenerator and
/// DestructObjectAndReassignGenerator (CodeGenerators.swift:2508, :2547).
/// A destructuring assignment stores into existing variables and members:
/// `[a, o.p, , ...r] = iterable;` or `({x: a, y: o[k], ...r} = obj);`.
pub unsafe fn gen_destructuring_assign(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    if !has_mutable_variable(ctx) {
        return false;
    }
    let target = move || -> Ptr<Expression> {
        let mut e = cg.target();
        if r.chance(DESTRUCTURING_ASSIGN_DEFAULT_CHANCE.p().call()) {
            e = with_default(t, e, cg.value(js_type::UNKNOWN, 1)).cast();
        }
        e
    };
    let mut has_target = false;
    let pattern: Ptr<Expression>;
    let source: Ptr<Expression>;
    if r.chance(DESTRUCTURING_ASSIGN_ARRAY_CHANCE.p().call()) {
        let array = t.make_array_pattern(-1, -1);
        let count = r.index(DESTRUCTURING_ASSIGN_MAX_ELEMENTS.p().as_int() as usize) as i32;
        for _ in 0..count {
            if r.chance(DESTRUCTURING_ASSIGN_ELEMENT_CHANCE.p().call()) {
                array.elements.push_back_move(target());
                has_target = true;
            } else {
                array.elements.push_back_move(Ptr::null());
            }
        }
        if has_target && r.chance(DESTRUCTURING_ASSIGN_REST_CHANCE.p().call()) {
            array.elements.push_back_move(rest(t, cg.target()).cast());
        }
        pattern = array.cast();
        source = iterable_source(ctx, cg);
    } else {
        let object = t.make_object_pattern(-1, -1);
        source = cg.object_like();
        let count: i32 =
            1i32.wrapping_add(r.small_count(DESTRUCTURING_ASSIGN_MAX_PROPERTIES.p().as_int().wrapping_sub(1), 0.5));
        {
            rt::object!(vector<string_view, allocator<string_view>>, range = pattern_keys(ctx, cg, source, count));
            for key in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                object.properties.push_back_move(pattern_property(ctx, key, target()).cast());
                has_target = true;
            }
        }
        if r.chance(DESTRUCTURING_ASSIGN_REST_CHANCE.p().call()) {
            object.properties.push_back_move(rest(t, cg.target()).base.base.p());
        }
        pattern = object.cast();
    }
    out.push_back_move(cg.stmt(assign(t, pattern, source, AssignOp::Assign).cast()));
    true
}

pub unsafe fn gen_destructuring_assign_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_destructuring_assign(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static FOR_OF_PATTERN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_max_statements() {
    FOR_OF_PATTERN_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ForOfPattern.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static FOR_OF_PATTERN_OBJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_object_chance() {
    FOR_OF_PATTERN_OBJECT_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.object_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of an object pattern rather than an array pattern"),
    );
}

pub static FOR_OF_PATTERN_ASSIGN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_assign_chance() {
    FOR_OF_PATTERN_ASSIGN_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.assign_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(
            c"probability that the loop head assigns to existing targets rather than declaring new variables",
        ),
    );
}

pub static FOR_OF_PATTERN_FOR_IN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_for_in_chance() {
    FOR_OF_PATTERN_FOR_IN_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.for_in_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability of a for-in loop: its array pattern splits each key string"),
    );
}

pub static FOR_OF_PATTERN_AWAIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_await_chance() {
    FOR_OF_PATTERN_AWAIT_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.await_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of for await when in an async function"),
    );
}

pub static FOR_OF_PATTERN_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_max_elements() {
    FOR_OF_PATTERN_MAX_ELEMENTS.p().construct(
        string_view::of(c"generators.ForOfPattern.max_elements"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most elements and holes of an array pattern"),
    );
}

pub static FOR_OF_PATTERN_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_element_chance() {
    FOR_OF_PATTERN_ELEMENT_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.element_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that an element of an array pattern has a target rather than a hole"),
    );
}

pub static FOR_OF_PATTERN_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_max_properties() {
    FOR_OF_PATTERN_MAX_PROPERTIES.p().construct(
        string_view::of(c"generators.ForOfPattern.max_properties"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most properties of an object pattern"),
    );
}

pub static FOR_OF_PATTERN_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_rest_chance() {
    FOR_OF_PATTERN_REST_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.rest_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the pattern ends with a ...rest target"),
    );
}

pub static FOR_OF_PATTERN_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_pattern_default_chance() {
    FOR_OF_PATTERN_DEFAULT_CHANCE.p().construct(
        string_view::of(c"generators.ForOfPattern.default_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a target gets a default value"),
    );
}

/// A source whose elements an array pattern can destructure. Its elements
/// are iterable themselves: pairs of a Map or of entries(), arrays, or the
/// characters of a string.
pub unsafe fn pairs_source(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    match r.index(5) {
        0 => {
            let v = cg.variable(js_type::MAP);
            if !v.is_null() {
                return v.cast();
            }
        }
        1 => {
            let v = cg.variable(js_type::STRING);
            if !v.is_null() {
                return v.cast();
            }
        }
        2 => {
            let mut holder = cg.variable(js_type::ARRAY).cast::<Expression>();
            if holder.is_null() {
                holder = cg.variable(js_type::SET).cast();
            }
            if !holder.is_null() {
                return call_method(
                    t,
                    holder,
                    string_view::of(c"entries"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast();
            }
        }
        3 => {
            return call_method(
                t,
                id(t, string_view::of(c"Object")).cast(),
                string_view::of(c"entries"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.object_like()]))).0),
            )
            .cast();
        }
        _ => {}
    }
    // [[v, v], [v], ...]
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        rows = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    let length: i32 = 1i32.wrapping_add(r.small_count(ITERABLE_MAX_LENGTH.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..length {
        rows.push_back_move(cg.array_literal(1));
    }
    array(t, Ptr::to(&mut rt::scoped(vector::new_move(rows.p())).0)).cast()
}

/// A source whose elements an object pattern can destructure: elements that
/// are not null or undefined.
pub unsafe fn objects_source(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    if r.coin() {
        let v = cg.variable(js_type::STRING);
        if !v.is_null() {
            return v.cast();
        }
    }
    if r.coin() {
        return pairs_source(ctx, cg);
    }
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        objects = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    let length: i32 = 1i32.wrapping_add(r.small_count(ITERABLE_MAX_LENGTH.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..length {
        objects.push_back_move(cg.object_literal(1));
    }
    array(t, Ptr::to(&mut rt::scoped(vector::new_move(objects.p())).0)).cast()
}

/// Fuzzilli's ForOfWithArrayDestructLoop and ForOfWithObjectDestructLoop
/// generators and their for-await versions (CodeGenerators.swift:2956-2974,
/// :194-254). The head of a for-of (sometimes for-in) loop is a pattern: it
/// declares new variables, or it assigns to existing variables and members.
pub unsafe fn gen_for_of_pattern(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let for_in = r.chance(FOR_OF_PATTERN_FOR_IN_CHANCE.p().call());
    let object = !for_in && r.chance(FOR_OF_PATTERN_OBJECT_CHANCE.p().call());
    let assign = has_mutable_variable(ctx) && r.chance(FOR_OF_PATTERN_ASSIGN_CHANCE.p().call());
    let is_const = r.coin();
    rt::object!(GenContext, inner = ctx.inner(true, false));
    // A target of the pattern: a new name for a declaration, or an existing
    // target for an assignment.
    let target = move |type_: JsType| -> Ptr<Expression> {
        let mut e: Ptr<Expression> = if assign {
            cg.target()
        } else {
            let name = ctx.builder.fresh_name(string_view::of(c"d"));
            inner.declare(name, type_, is_const);
            id(t, name).cast()
        };
        if r.chance(FOR_OF_PATTERN_DEFAULT_CHANCE.p().call()) {
            e = with_default(t, e, cg.value(js_type::UNKNOWN, 1)).cast();
        }
        e
    };
    let rest = move |type_: JsType| -> Ptr<Expression> {
        if assign {
            return ast_builder::rest(t, cg.target()).cast();
        }
        let name = ctx.builder.fresh_name(string_view::of(c"rest"));
        inner.declare(name, type_, is_const);
        ast_builder::rest(t, id(t, name).cast()).cast()
    };
    let pattern: Ptr<Expression>;
    let source: Ptr<Expression>;
    if object {
        let p = t.make_object_pattern(-1, -1);
        source = objects_source(ctx, cg);
        let count: i32 =
            1i32.wrapping_add(r.small_count(FOR_OF_PATTERN_MAX_PROPERTIES.p().as_int().wrapping_sub(1), 0.5));
        {
            rt::object!(vector<string_view, allocator<string_view>>, range = pattern_keys(ctx, cg, source, count));
            for key in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                p.properties.push_back_move(pattern_property(ctx, key, target(js_type::UNKNOWN)).cast());
            }
        }
        if r.chance(FOR_OF_PATTERN_REST_CHANCE.p().call()) {
            p.properties.push_back_move(rest(js_type::OBJECT).cast());
        }
        pattern = p.cast();
    } else {
        let p = t.make_array_pattern(-1, -1);
        source = if for_in { cg.object_like() } else { pairs_source(ctx, cg) };
        let count: i32 = 1i32.wrapping_add(r.index(FOR_OF_PATTERN_MAX_ELEMENTS.p().as_int() as usize) as i32);
        let mut has_target = false;
        for i in 0..count {
            if r.chance(FOR_OF_PATTERN_ELEMENT_CHANCE.p().call()) || i == count - 1 {
                p.elements.push_back_move(target(if for_in { js_type::STRING } else { js_type::UNKNOWN }));
                has_target = true;
            } else {
                p.elements.push_back_move(Ptr::null());
            }
        }
        if has_target && r.chance(FOR_OF_PATTERN_REST_CHANCE.p().call()) {
            p.elements.push_back_move(rest(js_type::ARRAY));
        }
        pattern = p.cast();
    }
    let icg = CodeGen::new(inner);
    let body: Ptr<Statement> = {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = icg.body(
                inner,
                1i32.wrapping_add(r.small_count(FOR_OF_PATTERN_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
            )
        );
        block(t, t_2).cast()
    };
    let mut left = pattern.cast::<Node>();
    if !assign {
        let decl = declare(
            t,
            if is_const { VariableKind::Const } else { VariableKind::Let },
            string_view::of(c"x"),
            Ptr::null(),
        );
        (*decl.declarations.index_mut(0)).m().target = pattern;
        left = decl.base.base.p();
    }
    if for_in {
        let loop_ = t.make_for_in_statement(-1, -1);
        loop_.m().left = left;
        loop_.m().right = source;
        loop_.m().body = body;
        out.push_back_move(loop_.cast());
        return true;
    }
    let loop_ = t.make_for_of_statement(-1, -1);
    loop_.m().left = left;
    loop_.m().right = source;
    loop_.m().body = body;
    loop_.m().is_await =
        ctx.syntax.in_async && !ctx.syntax.in_static_block && r.chance(FOR_OF_PATTERN_AWAIT_CHANCE.p().call());
    out.push_back_move(loop_.cast());
    true
}

pub unsafe fn gen_for_of_pattern_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_for_of_pattern(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- scopes
// ----------------------------------------------------------------------

/// Fuzzilli's NamedVariableGenerator (CodeGenerators.swift:1650): let and
/// const declarations over a small shared pool of names. At depth 0, there
/// are also var declarations and implicit globals, and a declaration can
/// shadow or redeclare a variable of the tree. Nested blocks do not shadow
/// visible variables.
pub unsafe fn gen_shared_name_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let init = cg.value(js_type::UNKNOWN, 1);
    let s = cg.shared_name_statement(init, argument_type(ctx, init));
    if s.is_null() {
        return false;
    }
    out.push_back_copy(s);
    true
}

pub unsafe fn gen_shared_name_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_shared_name_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static EVAL_CODE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_code_max_statements() {
    EVAL_CODE_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.EvalCode.max_statements"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"most generated statements in the evaluated code"),
    );
}

pub static EVAL_CODE_INDIRECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_code_indirect_chance() {
    EVAL_CODE_INDIRECT_CHANCE.p().construct(
        string_view::of(c"generators.EvalCode.indirect_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability of an indirect eval: the code runs in the global scope and sees no local variable",
        ),
    );
}

pub static EVAL_CODE_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_code_guard_chance() {
    EVAL_CODE_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.EvalCode.guard_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that the eval call is in a try block, so that an exception does not end the program",
        ),
    );
}

/// Fuzzilli's EvalGenerator (CodeGenerators.swift:3318): eval of generated
/// code. The generated statements are printed to a string. A direct eval
/// sees the variables of its position. An indirect eval, `(0, eval)(s)`,
/// runs the code in the global scope.
pub unsafe fn gen_eval_code(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let indirect = r.chance(EVAL_CODE_INDIRECT_CHANCE.p().call());
    rt::object!(GenContext, code = ctx.inner(false, false));
    // Eval code is a script: no return, yield, await, break, continue or
    // super access, and no enclosing labels.
    let s = code.syntax.p();
    s.m().in_function = false;
    s.m().in_async = false;
    s.m().in_generator = false;
    s.m().in_loop = false;
    s.m().in_switch = false;
    s.m().in_method = false;
    s.m().in_constructor = false;
    s.m().has_super_class = false;
    s.m().in_static_block = false;
    s.m().in_class_field = false;
    s.labels.clear();
    if indirect {
        s.m().strict = false;
        s.m().has_arguments = false;
        code.visible.clear();
    }
    let ccg = CodeGen::new(code);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = ccg
            .body(code, 1i32.wrapping_add(r.small_count(EVAL_CODE_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    if body.empty() {
        return false;
    }
    let mut options = PrintOptions::new();
    options.pretty = false;
    rt::scoped!(string, source = string::new());
    let begin = body.begin_mut();
    let end = body.end_mut();
    while !eq_wrap_iter(begin, end) {
        {
            let statement = *begin.deref();
            if !source.empty() {
                source.add_assign_i8(b' ' as i8);
            }
            rt::object!(string, t_2 = print(statement.cast(), options.p()));
            source.add_assign(t_2);
        }
        begin.inc();
    }
    let mut callee = id(t, string_view::of(c"eval")).cast::<Expression>();
    if indirect {
        callee = seq(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(t, 0.0).cast(), callee]))).0,
            ),
        )
        .cast();
    }
    let mut call = cg.stmt(
        ast_builder::call(
            t,
            callee,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[str_(
                    t,
                    source.to_basic_string_view(),
                )
                .cast()])))
                .0,
            ),
        )
        .cast(),
    );
    if r.chance(EVAL_CODE_GUARD_CHANCE.p().call()) {
        call = try_(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call]))).0),
            ctx.builder.fresh_name(string_view::of(c"e")),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast();
    }
    out.push_back_copy(call);
    true
}

pub unsafe fn gen_eval_code_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_eval_code(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static BUILTIN_REASSIGN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_reassign_max_statements() {
    BUILTIN_REASSIGN_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.BuiltinReassign.max_statements"),
        3.0,
        0.0,
        32.0,
        string_view::of(c"most generated statements that run while the global has its new value"),
    );
}

pub static BUILTIN_REASSIGN_CALLABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_reassign_callable_chance() {
    BUILTIN_REASSIGN_CALLABLE_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinReassign.callable_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the new value of the global is callable"),
    );
}

/// True if `name` refers to the global object at this position. Then no
/// variable and no binding of the tree has this name, and no scope is
/// dynamic.
pub unsafe fn is_global_here(ctx: Ptr<GenContext>, name: string_view) -> bool {
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if eq(v.name, name) {
            return false;
        }
    }
    if !ctx.slot.valid() {
        return true;
    }
    let analysis = ctx.builder.scopes();
    let mut scope = analysis.scope_of(ctx.slot.owner);
    while !scope.is_null() {
        if raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::contains::<
            string_view,
            map_slot_type<string_view, Ptr<Binding>>,
            (),
        >(&scope.by_name, name.p())
            || scope.is_dynamic()
        {
            return false;
        }
        scope = scope.parent;
    }
    true
}

/// Fuzzilli's BuiltinOverwriteGenerator (CodeGenerators.swift:1667): a
/// global builtin binding gets a new value (`Intl = v`), and generated code
/// runs with it. A try/finally block gives the global its old value back,
/// so that the rest of the program still finds the builtin. The catch
/// clause keeps an exception of the generated code inside the block.
pub unsafe fn gen_builtin_reassign(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    let range = ctx.env.globals();
    for g in rt::each(range.begin().__i, range.end().__i) {
        if !eq(g.name, string_view::of(c"undefined"))
            && !eq(g.name, string_view::of(c"NaN"))
            && !eq(g.name, string_view::of(c"Infinity"))
            && is_identifier_name(g.name)
            && is_global_here(ctx, g.name)
        {
            names.push_back_copy(g.name);
        }
    }
    if names.empty() {
        return false;
    }
    let global = *r.pick_mut(names.p());
    let saved = ctx.builder.fresh_name(string_view::of(c"saved"));
    rt::object!(GenContext, inner = ctx.inner(false, false));
    let icg = CodeGen::new(inner);
    let value: Ptr<Expression> = if r.chance(BUILTIN_REASSIGN_CALLABLE_CHANCE.p().call()) {
        icg.callable()
    } else {
        icg.value(js_type::UNKNOWN, 1)
    };
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::from_initializer_list(initializer_list::of(&[
            icg.stmt(assign(t, id(t, global).cast(), value, AssignOp::Assign).cast())
        ]))
    );
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        more = icg.body(inner, r.small_count(BUILTIN_REASSIGN_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), more.begin_mut(), more.end_mut());
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        restore = vector::from_initializer_list(initializer_list::of(&[
            icg.stmt(assign(t, id(t, global).cast(), id(t, saved).cast(), AssignOp::Assign).cast())
        ]))
    );
    out.push_back_move(
        block(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    const_(t, saved, id(t, global).cast()).cast(),
                    try_(
                        t,
                        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                        ctx.builder.fresh_name(string_view::of(c"e")),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                        restore.p(),
                    )
                    .cast(),
                ])))
                .0,
            ),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_builtin_reassign_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_builtin_reassign(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// Adds the generators of typing_generators.cc with `add` (name,
/// description, weight, requirements, function).
pub unsafe fn register_typing_generators(add: Ptr<functional::function>) {
    add.call(
        c"HotLoop".p(),
        c"for (let i = 0; i < 100; i++) f(args); with the same args".p(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_hot_loop_plain),
    );
    add.call(
        c"DestructuringAssign".p(),
        c"[a, o.p, ...r] = iterable / ({x: a, ...r} = o)".p(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_destructuring_assign_plain),
    );
    add.call(
        c"ForOfPattern".p(),
        c"for (const [a, , b] of pairs) / for ({x: o.p} of objs)".p(),
        0.8,
        GenRequirement::Recursive as u32,
        Some(gen_for_of_pattern_plain),
    );
    add.call(
        c"EvalCode".p(),
        c"eval(\"<generated code>\") / (0, eval)(\"...\")".p(),
        0.4,
        GenRequirement::Recursive as u32,
        Some(gen_eval_code_plain),
    );
    add.call(
        c"SharedNameDecl".p(),
        c"var a = v / let b = v / c = v over a shared name pool".p(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_shared_name_decl_plain),
    );
    add.call(
        c"BuiltinReassign".p(),
        c"{ const s = Intl; try { Intl = v; ... } catch {} finally { Intl = s; } }".p(),
        0.4,
        GenRequirement::Recursive as u32,
        Some(gen_builtin_reassign_plain),
    );
}
