// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/generators.cc

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::redline_error;
use crate::experimental::redline::copies::lib::memory::make_unique_with_2_args_u32;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::adaptive_selector::{ADAPTIVE_SELECTOR_NAME, AdaptiveSelector};
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, await_, bigint, binary, block, bool_, break_, call, call_method, case, chain,
    class, class_decl, class_field, class_field_expression, class_method, class_method_expression, const_, continue_,
    counted_loop, do_while, expr_stmt, for_in, for_of, function, function_decl, id, if_, index, labeled, let_, logical,
    make, member, method, native, new_target, null, num, object, private_id, private_member, prop, prop_expression,
    return_, seq, spread, str_, switch, template, this_, throw, try_, unary, undefined, update, while_, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, JsType, Variable, js_type};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinGlobal, DiscoveredApi, DiscoveredApiKind, DiscoveredMember, Environment,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, SelectorRegistry, SelectorRegistryEntry, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WEIGHTED_SELECTOR_NAME, WeightedSelector};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, AssignOp, BinaryOp, CallExpression, ClassBody, Expression, FunctionData, FunctionDeclaration,
    Identifier, LogicalOp, MemberExpression, MethodKind, Node, NumericLiteral, ObjectExpression, RestElement,
    SpreadElement, Statement, StringLiteral, SwitchCase, UnaryExpression, UnaryOp, UpdateExpression, UpdateOp,
    VariableDeclaration, VariableKind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::api_generators::{ApiGenerator, api_generators};
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement, Generator, GeneratorSet};
use crate::experimental::redline::generators::members::{
    ClassMemberPlan, ClassMemberSettings, ScopedPrivateNames, build_class_members, gen_class_member_plain,
    gen_literal_member_plain, gen_private_access_plain, gen_super_access_plain, known_key_of, plan_class_members,
    record_class_keys, record_store,
};
use crate::experimental::redline::generators::shapes_generators::{ShapesGenerator, any_iterable, shapes_generators};
use crate::experimental::redline::generators::template_generators::template_generators;
use crate::experimental::redline::generators::typing_generators::{
    ArgumentLists, iterable_source, register_typing_generators,
};
use crate::experimental::redline::generators::values_generators::{
    add_value_generators, gen_using_block, maybe_insert_gc_native, native_arguments_for,
};
use crate::experimental::redline::generators::wasm_module::{WasmModule, random_wasm_module, wasm_type};
use crate::lib::functional;
use crate::lib::algorithm::{find_ptr_wrap_iter_3, find_wrap_iter, min};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrGeneratorSelector, allocator, default_delete, make_unique, make_unique_with_args_i8,
    make_unique_with_args_string_pair, unique_ptr,
};
use crate::lib::string::{add_str, add_string, add_string_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairF64, VectorStringViewExpression, VectorStringViewI32, vector};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};
use rt::{Place as _, Ptr, Text as _};

impl Generator {
    pub unsafe fn applicable(&self, ctx: Ptr<GenContext>) -> bool {
        let s = ctx.syntax.p();
        if (self.requirements & GenRequirement::NeedsFunction as u32) != 0
            && (!s.in_function || s.in_static_block || s.in_class_field)
        {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsAsync as u32) != 0 && (!s.in_async || s.in_static_block) {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsGenerator as u32) != 0 && !s.in_generator {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsLoop as u32) != 0 && !s.in_loop {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsBreak as u32) != 0 && !s.break_allowed() {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsSloppy as u32) != 0 && s.strict {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsArguments as u32) != 0 && !s.has_arguments {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsThis as u32) != 0 && !s.has_this {
            return false;
        }
        if (self.requirements & GenRequirement::Recursive as u32) != 0 && ctx.depth >= ctx.max_depth {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsMethod as u32) != 0 && !s.in_method {
            return false;
        }
        if (self.requirements & GenRequirement::NeedsPrivate as u32) != 0 && s.private_names.empty() {
            return false;
        }
        // Member generators run only at a member slot of their kind, and only
        // they run at member slots.
        let class_slot = !ctx.member_owner.is_null() && ctx.member_owner.is::<{ ClassBody::KIND as u8 }>();
        let literal_slot = !ctx.member_owner.is_null() && !class_slot;
        if ((self.requirements & GenRequirement::ClassSlot as u32) != 0) != class_slot
            || ((self.requirements & GenRequirement::LiteralSlot as u32) != 0) != literal_slot
        {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FnGenerator {
    pub base: Generator,
    pub fn_: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
    >,
}

rt::derives!(FnGenerator, base: Generator);

impl FnGenerator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FnGeneratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Generator::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<string>,
        description: string_view,
        weight: f64,
        requirements: u32,
        fn_: Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
        >,
    ) {
        Generator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::new_move(name)).0),
            description,
            weight,
            requirements,
        );
        self.m().vptr = Ptr::new(rt::table!(FN_GENERATOR_VTABLE));
        self.m().fn_ = fn_;
    }

    #[inline]
    pub unsafe fn generate(
        &self,
        ctx: Ptr<GenContext>,
        out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ) -> bool {
        let mut cg = CodeGen::new(ctx);
        rt::known(self.fn_)(ctx.raw(), cg.p().raw(), out.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FnGeneratorVtable {
    pub destroy: unsafe fn(*mut FnGenerator),
    pub delete: unsafe fn(*mut FnGenerator),
    pub description: unsafe fn(*const FnGenerator) -> string_view,
    pub generate:
        unsafe fn(*mut FnGenerator, *mut GenContext, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
}

pub static FN_GENERATOR_VTABLE: rt::Const<(rt::VTable<FnGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FnGeneratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Generator).description() },
        generate: |p0, p1, p2| unsafe { (*p0).generate(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

/// Shorthands.
pub unsafe fn t(ctx: Ptr<GenContext>) -> Ptr<Tree> { ctx.tree() }

pub unsafe fn push(out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, s: Ptr<Statement>) -> Ptr<Statement> {
    out.push_back_copy(s);
    s
}

/// The name declared by the last cg.Declare() (it registers the variable at
/// the front of the visible list).
pub unsafe fn last_declared(ctx: Ptr<GenContext>) -> string_view { ctx.visible.front_mut().name }

/// A loop counter bound that is small most of the time.
pub unsafe fn loop_count(r: Ptr<Random>) -> f64 {
    // Mostly small: a handful of iterations is enough to warm up feedback,
    // and %OptimizeOsr()/%optimize_function_on_next_call() replace long warm-up
    // loops (which only cost time and timeouts).
    *LOOP_COUNT_COUNTS.p().cast::<f64>().add(r.index(rt::len(LOOP_COUNT_COUNTS.p())))
}

/// Mostly small: a handful of iterations is enough to warm up feedback,
/// and %OptimizeOsr()/%optimize_function_on_next_call() replace long warm-up
/// loops (which only cost time and timeouts).
pub static LOOP_COUNT_COUNTS: rt::Const<[f64; 15]> =
    rt::Const::new([1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 8.0, 1e01, 1e01, 16.0, 2e01, 32.0, 1e02, 1e03]);

pub static INNER_BODY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_inner_body_max_statements() {
    INNER_BODY_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.InnerBody.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in a nested if/try body unless the generator asks for another bound"),
    );
}

/// A nested body for a loop/if/try at this position.
pub unsafe fn inner_body(
    ret: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    in_loop: bool,
    in_switch: bool,
    max_statements: i32,
) {
    rt::object!(GenContext, inner = ctx.inner(in_loop, in_switch));
    cg.body(ret, inner, 1i32.wrapping_add(ctx.rng().small_count(max_statements.wrapping_sub(1), 0.5)));
}

/// The context of a class field initializer at this position: strict code
/// with `this`, but without `arguments`.
pub unsafe fn class_field_context(ret: Ptr<GenContext>, ctx: Ptr<GenContext>) {
    ctx.nested(ret, true, true, false, false);
    let _nested = rt::guard(ret);
    ret.m().syntax.strict = true;
    ret.m().syntax.in_class_field = true;
    ret.m().syntax.has_arguments = false;
    ret.m().syntax.in_method = true;
    core::mem::forget(_nested);
}

/// The context of the body of a plain class method at this position.
pub unsafe fn class_method_context(ret: Ptr<GenContext>, ctx: Ptr<GenContext>) {
    ctx.nested(ret, true, false, false, false);
    let _nested = rt::guard(ret);
    ret.m().syntax.strict = true;
    ret.m().syntax.in_method = true;
    core::mem::forget(_nested);
}

// --- value declarations
// ---------------------------------------------------------

pub unsafe fn gen_wasm_module(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    rt::object!(WasmModule, m = random_wasm_module(ctx.rng()));
    // Create Uint8Array with the bytes
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        byte_exprs = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    byte_exprs.reserve(m.bytes.size());
    for b in rt::values(m.bytes.begin_mut().__i, m.bytes.end_mut().__i) {
        byte_exprs.push_back_move(num(self::t(ctx), b as f64).cast());
    }
    let arr = array(self::t(ctx), Ptr::to(&mut rt::scoped(vector::new_copy(byte_exprs.p())).0)).cast::<Expression>();
    let typed_arr = make(
        self::t(ctx),
        id(self::t(ctx), string_view::of(c"Uint8Array")).cast(),
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arr]))).0),
    )
    .cast::<Expression>();
    let bytes_name = ctx.builder.fresh_name(string_view::of(c"bytes"));
    let bytes_decl = const_(self::t(ctx), bytes_name, typed_arr).cast::<Statement>();
    push(out, bytes_decl);
    ctx.declare(bytes_name, js_type::OBJECT, true);
    // Create import object {m: {f0: ..., f1: ...}}
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, m_props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    let mut i: usize = 0;
    while i < m.imports.size() {
        {
            let mut func_expr = cg.callable();
            if func_expr.is_null() {
                func_expr = arrow_expr(
                    self::t(ctx),
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    num(self::t(ctx), 0.0).cast(),
                    false,
                )
                .cast();
            }
            let mut fname = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_usize(t.p().raw(), i);
                add_str(fname.p(), c"f".p(), t.live());
            }
            let _fname = rt::guard(fname.p());
            m_props.push_back_move(prop(self::t(ctx), fname.to_basic_string_view(), func_expr).cast());
        }
        i += 1;
    }
    let m_obj = object(self::t(ctx), Ptr::to(&mut rt::scoped(vector::new_copy(m_props.p())).0)).cast::<Expression>();
    let import_obj = object(
        self::t(ctx),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                self::t(ctx),
                string_view::of(c"m"),
                m_obj,
            )
            .cast()])))
            .0,
        ),
    )
    .cast::<Expression>();
    // new WebAssembly.Module(bytes)
    let module_expr = make(
        self::t(ctx),
        member(self::t(ctx), id(self::t(ctx), string_view::of(c"WebAssembly")).cast(), string_view::of(c"Module"))
            .cast(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(
                &[id(self::t(ctx), bytes_name).cast()],
            )))
            .0,
        ),
    )
    .cast::<Expression>();
    let module_name = ctx.builder.fresh_name(string_view::of(c"module"));
    let module_decl = const_(self::t(ctx), module_name, module_expr).cast::<Statement>();
    push(out, module_decl);
    ctx.declare(module_name, js_type::OBJECT, true);
    // new WebAssembly.Instance(module, import_obj)
    let instance_expr = make(
        self::t(ctx),
        member(self::t(ctx), id(self::t(ctx), string_view::of(c"WebAssembly")).cast(), string_view::of(c"Instance"))
            .cast(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                id(self::t(ctx), module_name).cast(),
                import_obj,
            ])))
            .0,
        ),
    )
    .cast::<Expression>();
    let instance_name = ctx.builder.fresh_name(string_view::of(c"instance"));
    let instance_decl = const_(self::t(ctx), instance_name, instance_expr).cast::<Statement>();
    push(out, instance_decl);
    ctx.declare(instance_name, js_type::OBJECT, true);
    // exports = instance.exports
    let exports_expr =
        member(self::t(ctx), id(self::t(ctx), instance_name).cast(), string_view::of(c"exports")).cast::<Expression>();
    let exports_name = ctx.builder.fresh_name(string_view::of(c"exports"));
    let exports_decl = const_(self::t(ctx), exports_name, exports_expr).cast::<Statement>();
    push(out, exports_decl);
    ctx.declare(exports_name, js_type::OBJECT, true);
    // exported functions
    let mut i: usize = 0;
    while i < m.functions.size() {
        {
            let mut ename = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_usize(t.p().raw(), i);
                add_str(ename.p(), c"e".p(), t.live());
            }
            let _ename = rt::guard(ename.p());
            let func_load = member(self::t(ctx), id(self::t(ctx), exports_name).cast(), ename.to_basic_string_view())
                .cast::<Expression>();
            let func_name = ctx.builder.fresh_name(string_view::of(c"f"));
            let func_decl = const_(self::t(ctx), func_name, func_load).cast::<Statement>();
            push(out, func_decl);
            ctx.declare(func_name, js_type::FUNCTION, true);
            // Call it 1-3 times
            let calls: i32 = 1i32.wrapping_add(ctx.rng().index(3) as i32);
            for _ in 0..calls {
                rt::scoped!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                );
                let range = m.functions.index_mut(i).params.p();
                for t in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    if t == wasm_type::I64 {
                        rt::temp!(t_2, string);
                        args.push_back_move(
                            bigint(
                                self::t(ctx),
                                ({
                                    to_string_isize(t_2.p().raw(), ctx.rng().range(0, 100));
                                    t_2.live()
                                })
                                .to_basic_string_view(),
                            )
                            .cast(),
                        );
                    } else {
                        args.push_back_move(num(self::t(ctx), ctx.rng().double() * 1e02).cast());
                    }
                }
                let call_expr = call(
                    self::t(ctx),
                    id(self::t(ctx), func_name).cast(),
                    Ptr::to(&mut rt::scoped(vector::new_copy(args.p())).0),
                )
                .cast::<Expression>();
                push(out, cg.stmt(call_expr));
            }
        }
        i += 1;
    }
    if m.memory {
        let mem_load =
            member(self::t(ctx), id(self::t(ctx), exports_name).cast(), string_view::of(c"mem")).cast::<Expression>();
        let mem_name = ctx.builder.fresh_name(string_view::of(c"mem"));
        let mem_decl = const_(self::t(ctx), mem_name, mem_load).cast::<Statement>();
        push(out, mem_decl);
        ctx.declare(mem_name, js_type::OBJECT, true);
        if ctx.rng().coin() {
            let buf_load = member(self::t(ctx), id(self::t(ctx), mem_name).cast(), string_view::of(c"buffer"))
                .cast::<Expression>();
            let view_expr = make(
                self::t(ctx),
                id(self::t(ctx), string_view::of(c"Uint8Array")).cast(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[buf_load]))).0),
            )
            .cast::<Expression>();
            let view_name = ctx.builder.fresh_name(string_view::of(c"view"));
            let view_decl = const_(self::t(ctx), view_name, view_expr).cast::<Statement>();
            push(out, view_decl);
            ctx.declare(view_name, js_type::TYPED_ARRAY, true);
        } else {
            let grow_call = call_method(
                self::t(ctx),
                id(self::t(ctx), mem_name).cast(),
                string_view::of(c"grow"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        num(self::t(ctx), 1.0).cast()
                    ])))
                    .0,
                ),
            )
            .cast::<Expression>();
            push(out, cg.stmt(grow_call));
        }
    }
    if m.table {
        let tab_load =
            member(self::t(ctx), id(self::t(ctx), exports_name).cast(), string_view::of(c"tab")).cast::<Expression>();
        let tab_name = ctx.builder.fresh_name(string_view::of(c"tab"));
        let tab_decl = const_(self::t(ctx), tab_name, tab_load).cast::<Statement>();
        push(out, tab_decl);
        ctx.declare(tab_name, js_type::OBJECT, true);
        if ctx.rng().coin() {
            let get_call = call_method(
                self::t(ctx),
                id(self::t(ctx), tab_name).cast(),
                string_view::of(c"get"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        num(self::t(ctx), 0.0).cast()
                    ])))
                    .0,
                ),
            )
            .cast::<Expression>();
            push(out, cg.stmt(get_call));
        } else {
            let len_load = member(self::t(ctx), id(self::t(ctx), tab_name).cast(), string_view::of(c"length"))
                .cast::<Expression>();
            push(out, cg.stmt(len_load));
        }
    }
    let mut g_idx: i32 = 0;
    for t in rt::values(m.globals.begin_mut().__i, m.globals.end_mut().__i) {
        let mut gname = rt::room!(string);
        {
            rt::temp!(t_2, string);
            to_string(t_2.p().raw(), g_idx);
            add_str(gname.p(), c"g".p(), t_2.live());
        }
        let _gname = rt::guard(gname.p());
        g_idx = g_idx.wrapping_add(1);
        let glob_load = member(self::t(ctx), id(self::t(ctx), exports_name).cast(), gname.to_basic_string_view())
            .cast::<Expression>();
        let glob_name = ctx.builder.fresh_name(string_view::of(c"g"));
        let glob_decl = const_(self::t(ctx), glob_name, glob_load).cast::<Statement>();
        push(out, glob_decl);
        ctx.declare(glob_name, js_type::OBJECT, true);
        if ctx.rng().coin() {
            let val_load = member(self::t(ctx), id(self::t(ctx), glob_name).cast(), string_view::of(c"value"))
                .cast::<Expression>();
            push(out, cg.stmt(val_load));
        } else {
            let val_store = assign(
                self::t(ctx),
                member(self::t(ctx), id(self::t(ctx), glob_name).cast(), string_view::of(c"value")).cast(),
                if t == wasm_type::I64 {
                    bigint(self::t(ctx), string_view::of(c"42")).cast()
                } else {
                    num(self::t(ctx), 42.0).cast()
                },
                AssignOp::Assign,
            )
            .cast::<Expression>();
            push(out, cg.stmt(val_store));
        }
    }
    true
}

pub unsafe fn gen_wasm_module_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_wasm_module(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_integer_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.integer(), js_type::NUMBER, string_view::of(c"v")));
    true
}

pub unsafe fn gen_integer_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_integer_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static FLOAT_DECL_INTERESTING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_float_decl_interesting_chance() {
    FLOAT_DECL_INTERESTING_CHANCE.p().construct(
        string_view::of(c"generators.FloatDecl.interesting_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that the number is one of the environment's interesting values rather than a fresh literal",
        ),
    );
}

pub unsafe fn gen_float_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let v: Ptr<Expression> = if r.chance(FLOAT_DECL_INTERESTING_CHANCE.p().call()) {
        num(t(ctx), *r.pick(ctx.env.numbers())).cast()
    } else {
        cg.number()
    };
    push(out, cg.declare(v, js_type::NUMBER, string_view::of(c"v")));
    true
}

pub unsafe fn gen_float_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_float_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_string_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.string(), js_type::STRING, string_view::of(c"s")));
    true
}

pub unsafe fn gen_string_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_string_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_boolean_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.boolean(), js_type::BOOLEAN, string_view::of(c"b")));
    true
}

pub unsafe fn gen_boolean_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_boolean_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_bigint_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.bigint(), js_type::BIGINT, string_view::of(c"n")));
    true
}

pub unsafe fn gen_bigint_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_bigint_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_regexp_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.regexp(), js_type::REGEXP, string_view::of(c"re")));
    true
}

pub unsafe fn gen_regexp_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_regexp_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_nullish_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.nullish(), js_type::NULLISH, string_view::of(c"v")));
    true
}

pub unsafe fn gen_nullish_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_nullish_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static UNINITIALIZED_DECL_BRANCH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_uninitialized_decl_branch_chance() {
    UNINITIALIZED_DECL_BRANCH_CHANCE.p().construct(
        string_view::of(c"generators.UninitializedDecl.branch_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that an if statement right after the declaration assigns a number to the variable",
        ),
    );
}

/// `let v;`: the variable is undefined until code assigns to it. Its type
/// guess is a number, so later generators assign numbers to it and compute
/// with it. Thus it is undefined on some paths and a number on others.
pub unsafe fn gen_uninitialized_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"v"));
    push(out, let_(t, name, Ptr::null()).cast());
    ctx.declare(name, js_type::NUMBER, false);
    if ctx.rng().chance(UNINITIALIZED_DECL_BRANCH_CHANCE.p().call()) {
        let test = cg.condition(0);
        let value = cg.value(js_type::NUMBER, 0);
        push(
            out,
            if_(
                t,
                test,
                block(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            cg.stmt(assign(t, id(t, name).cast(), value, AssignOp::Assign).cast())
                        ])))
                        .0,
                    ),
                )
                .cast(),
                Ptr::null(),
            )
            .cast(),
        );
    }
    true
}

pub unsafe fn gen_uninitialized_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_uninitialized_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_symbol_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let v: Ptr<Expression> = if r.coin() {
        call(
            t(ctx),
            id(t(ctx), string_view::of(c"Symbol")).cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.string()]))).0),
        )
        .cast()
    } else {
        member(
            t(ctx),
            id(t(ctx), string_view::of(c"Symbol")).cast(),
            string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                c"iterator".p(),
                c"toPrimitive".p(),
                c"hasInstance".p(),
                c"species".p(),
                c"toStringTag".p(),
                c"asyncIterator".p(),
            ]))),
        )
        .cast()
    };
    push(out, cg.declare(v, js_type::SYMBOL, string_view::of(c"sym")));
    true
}

pub unsafe fn gen_symbol_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_symbol_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_array_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.array_literal(0), js_type::ARRAY, string_view::of(c"arr")));
    true
}

pub unsafe fn gen_array_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_array_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_object_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.object_literal(0), js_type::OBJECT, string_view::of(c"obj")));
    true
}

pub unsafe fn gen_object_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_object_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_construct_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    rt::scoped!(
        vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
        ctors = vector::<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>::new()
    );
    let range = ctx.env.globals();
    for g in rt::each(range.begin().__i, range.end().__i) {
        if g.constructible {
            ctors.push_back_move(g);
        }
    }
    if ctors.empty() {
        return false;
    }
    let g = *r.pick_mut(ctors.p());
    let v = cg.construct(g.instance_type);
    if v.is_null() {
        return false;
    }
    push(out, cg.declare(v, g.instance_type, string_view::of(c"o")));
    true
}

pub unsafe fn gen_construct_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_construct_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static TYPED_ARRAY_DECL_SAFE_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_array_decl_safe_max_length() {
    TYPED_ARRAY_DECL_SAFE_MAX_LENGTH.p().construct(
        string_view::of(c"generators.TypedArrayDecl.safe_max_length"),
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view::of(
            c"largest length of a typed array in code that must not throw (Fuzzilli: randomSize(upTo: 0x1000))",
        ),
    );
}

pub unsafe fn gen_typed_array_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    if ctx.cannot_throw {
        // A negative or huge length, a misaligned buffer or a BigInt element
        // throws: `new X(n)` with a valid length only.
        rt::object!(
            vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
            kinds = ctx.env.constructors_of(js_type::TYPED_ARRAY)
        );
        if kinds.empty() {
            return false;
        }
        let length = num(t(ctx), ctx.rng().range(0, TYPED_ARRAY_DECL_SAFE_MAX_LENGTH.p().as_int() as isize) as f64)
            .cast::<Expression>();
        push(
            out,
            cg.declare(
                make(
                    t(ctx),
                    id(t(ctx), (*ctx.rng().pick_mut(kinds)).name).cast(),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[length]))).0),
                )
                .cast(),
                js_type::TYPED_ARRAY,
                string_view::of(c"ta"),
            ),
        );
        return true;
    }
    let v = cg.construct(js_type::TYPED_ARRAY);
    if v.is_null() {
        return false;
    }
    push(out, cg.declare(v, js_type::TYPED_ARRAY, string_view::of(c"ta")));
    true
}

pub unsafe fn gen_typed_array_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_typed_array_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_computed_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let v = cg.expression(0);
    push(out, cg.declare(v, Builder::guess_type(v), string_view::of(c"v")));
    true
}

pub unsafe fn gen_computed_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_computed_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static TEMPLATE_DECL_MIN_SUBSTITUTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_min_substitutions() {
    TEMPLATE_DECL_MIN_SUBSTITUTIONS.p().construct(
        string_view::of(c"generators.TemplateDecl.min_substitutions"),
        1.0,
        0.0,
        64.0,
        string_view::of(c"fewest ${...} substitutions in the template literal"),
    );
}

pub static TEMPLATE_DECL_MAX_SUBSTITUTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_max_substitutions() {
    TEMPLATE_DECL_MAX_SUBSTITUTIONS.p().construct(
        string_view::of(c"generators.TemplateDecl.max_substitutions"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most ${...} substitutions in the template literal"),
    );
}

pub static TEMPLATE_DECL_TAGGED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_tagged_chance() {
    TEMPLATE_DECL_TAGGED_CHANCE.p().construct(
        string_view::of(c"generators.TemplateDecl.tagged_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the template is tagged (tag`...`) with a function variable or String.raw"),
    );
}

pub unsafe fn gen_template_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    rt::scoped!(vector<string_view, allocator<string_view>>, strings = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        expressions = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    let n = r.range(
        TEMPLATE_DECL_MIN_SUBSTITUTIONS.p().as_int() as isize,
        TEMPLATE_DECL_MAX_SUBSTITUTIONS.p().as_int() as isize,
    ) as i32;
    for _ in 0..n {
        strings.emplace_back_with_arg::<Ptr<Ptr<i8>>, _>(
            *GEN_TEMPLATE_DECL_PARTS.p().cast::<Ptr<i8>>().add(r.index(rt::len(GEN_TEMPLATE_DECL_PARTS.p()))),
        );
        if ctx.cannot_throw {
            // The conversion of a symbol, or of an object with a generated
            // toString, can throw: only primitives.
            let type_ = r.pick_initializer_list(initializer_list::of(&[
                js_type::NUMBER,
                js_type::STRING,
                js_type::BOOLEAN,
                js_type::BIGINT,
                js_type::NULLISH,
            ]));
            let mut value =
                (if r.coin() { cg.variable(type_) } else { Ptr::<Identifier>::null() }).cast::<Expression>();
            if !value.is_null() && {
                rt::object!(vector<Variable, allocator<Variable>>, t = Builder::of_type(ctx.visible.p(), type_));
                t.empty()
            } {
                value = Ptr::null(); // a fallback to a variable of unknown type
            }
            expressions.push_back_move(if !value.is_null() { value } else { cg.literal(type_) });
            continue;
        }
        expressions.push_back_move(cg.value(js_type::UNKNOWN, 1));
    }
    strings.emplace_back_with_arg::<Ptr<Ptr<i8>>, _>(
        *GEN_TEMPLATE_DECL_PARTS.p().cast::<Ptr<i8>>().add(r.index(rt::len(GEN_TEMPLATE_DECL_PARTS.p()))),
    );
    let literal = template(
        self::t(ctx),
        Ptr::to(&mut rt::scoped(vector::new_move(strings.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(expressions.p())).0),
    );
    if r.chance(TEMPLATE_DECL_TAGGED_CHANCE.p().call()) {
        // The tag gets the array of strings and the substituted values. A
        // generated function can throw: String.raw only, where that matters.
        let mut tag = (if ctx.cannot_throw { Ptr::<Identifier>::null() } else { cg.variable(js_type::FUNCTION) })
            .cast::<Expression>();
        if tag.is_null() {
            tag = member(self::t(ctx), id(self::t(ctx), string_view::of(c"String")).cast(), string_view::of(c"raw"))
                .cast();
        }
        let tagged = self::t(ctx).make_tagged_template_expression(-1, -1);
        tagged.m().tag = tag;
        tagged.m().quasi = literal;
        push(out, cg.declare(tagged.cast(), js_type::UNKNOWN, string_view::of(c"s")));
        return true;
    }
    push(out, cg.declare(literal.cast(), js_type::STRING, string_view::of(c"s")));
    true
}

pub unsafe fn gen_template_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_template_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static GEN_TEMPLATE_DECL_PARTS: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(rt::EMPTY.as_ptr()),
    Ptr::new(c"a".as_ptr()),
    Ptr::new(c"b".as_ptr()),
    Ptr::new(c" ".as_ptr()),
    Ptr::new(c"foo".as_ptr()),
    Ptr::new(c"x=".as_ptr()),
    Ptr::new(c", ".as_ptr()),
    Ptr::new(c"!".as_ptr()),
]);

pub static DESTRUCTURING_MIN_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_min_properties() {
    DESTRUCTURING_MIN_PROPERTIES.p().construct(
        string_view::of(c"generators.Destructuring.min_properties"),
        1.0,
        0.0,
        64.0,
        string_view::of(c"fewest properties in an object destructuring pattern"),
    );
}

pub static DESTRUCTURING_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_max_properties() {
    DESTRUCTURING_MAX_PROPERTIES.p().construct(
        string_view::of(c"generators.Destructuring.max_properties"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most properties in an object destructuring pattern"),
    );
}

pub static DESTRUCTURING_MIN_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_min_elements() {
    DESTRUCTURING_MIN_ELEMENTS.p().construct(
        string_view::of(c"generators.Destructuring.min_elements"),
        1.0,
        0.0,
        64.0,
        string_view::of(c"fewest elements in an array destructuring pattern"),
    );
}

pub static DESTRUCTURING_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_max_elements() {
    DESTRUCTURING_MAX_ELEMENTS.p().construct(
        string_view::of(c"generators.Destructuring.max_elements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most elements in an array destructuring pattern"),
    );
}

pub static DESTRUCTURING_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_default_chance() {
    DESTRUCTURING_DEFAULT_CHANCE.p().construct(
        string_view::of(c"generators.Destructuring.default_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a destructured binding gets a default value"),
    );
}

pub static DESTRUCTURING_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_rest_chance() {
    DESTRUCTURING_REST_CHANCE.p().construct(
        string_view::of(c"generators.Destructuring.rest_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the pattern ends with a ...rest element"),
    );
}

pub static DESTRUCTURING_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_hole_chance() {
    DESTRUCTURING_HOLE_CHANCE.p().construct(
        string_view::of(c"generators.Destructuring.hole_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that an array pattern element is a hole"),
    );
}

pub static DESTRUCTURING_ITERABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_iterable_chance() {
    DESTRUCTURING_ITERABLE_CHANCE.p().construct(string_view::of(c"generators.Destructuring.iterable_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that an array pattern destructures an iterable of any kind (Map, Set, generator, custom iterable) rather than an array or a string"));
}

pub unsafe fn gen_destructuring(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.coin() {
        // let {a, b: v1, ...rest} = obj;
        let source = cg.object_like();
        let pattern = t.make_object_pattern(-1, -1);
        let n = r.range(
            DESTRUCTURING_MIN_PROPERTIES.p().as_int() as isize,
            DESTRUCTURING_MAX_PROPERTIES.p().as_int() as isize,
        ) as i32;
        for _ in 0..n {
            let mut key = cg.property_name();
            if !is_identifier_name(key) {
                key = string_view::of(c"a");
            }
            let name = ctx.builder.fresh_name(string_view::of(c"d"));
            let p = prop(t, key, ast_builder::id(t, name).cast());
            if r.chance(DESTRUCTURING_DEFAULT_CHANCE.p().call()) {
                let ap = t.make_assignment_pattern(-1, -1);
                ap.m().left = ast_builder::id(t, name).cast();
                ap.m().right = cg.value(js_type::UNKNOWN, 1);
                p.m().value = ap.cast();
            }
            pattern.properties.push_back_move(p.cast());
            ctx.declare(name, js_type::UNKNOWN, false);
        }
        if r.chance(DESTRUCTURING_REST_CHANCE.p().call()) {
            let rest = t.make_rest_element(-1, -1);
            let name = ctx.builder.fresh_name(string_view::of(c"rest"));
            rest.m().argument = ast_builder::id(t, name).cast();
            pattern.properties.push_back_move(rest.base.base.p());
            ctx.declare(name, js_type::OBJECT, false);
        }
        let decl = let_(t, string_view::of(c"x"), source);
        (*decl.declarations.index_mut(0)).m().target = pattern.cast();
        push(out, decl.cast());
    } else {
        // let [a, , b = 1, ...rest] = iterable
        let source: Ptr<Expression> = if r.chance(DESTRUCTURING_ITERABLE_CHANCE.p().call()) {
            // Any iterable kind (Fuzzilli's DestructArrayGenerator takes any
            // iterable, CodeGenerators.swift:2487).
            iterable_source(ctx, cg)
        } else {
            let id = cg.variable(js_type::ARRAY);
            if !id.is_null() {
                id.cast()
            } else {
                let id2 = cg.variable(js_type::STRING);
                if !id2.is_null() { id2.cast() } else { cg.array_literal(1) }
            }
        };
        let pattern = t.make_array_pattern(-1, -1);
        let n = r
            .range(DESTRUCTURING_MIN_ELEMENTS.p().as_int() as isize, DESTRUCTURING_MAX_ELEMENTS.p().as_int() as isize)
            as i32;
        for _ in 0..n {
            if r.chance(DESTRUCTURING_HOLE_CHANCE.p().call()) {
                pattern.elements.push_back_move(Ptr::null());
                continue;
            }
            let name = ctx.builder.fresh_name(string_view::of(c"d"));
            if r.chance(DESTRUCTURING_DEFAULT_CHANCE.p().call()) {
                let ap = t.make_assignment_pattern(-1, -1);
                ap.m().left = ast_builder::id(t, name).cast();
                ap.m().right = cg.value(js_type::UNKNOWN, 1);
                pattern.elements.push_back_move(ap.cast());
            } else {
                pattern.elements.push_back_move(ast_builder::id(t, name).cast());
            }
            ctx.declare(name, js_type::UNKNOWN, false);
        }
        if r.chance(DESTRUCTURING_REST_CHANCE.p().call()) {
            let rest = t.make_rest_element(-1, -1);
            let name = ctx.builder.fresh_name(string_view::of(c"rest"));
            rest.m().argument = ast_builder::id(t, name).cast();
            pattern.elements.push_back_move(rest.cast());
            ctx.declare(name, js_type::ARRAY, false);
        }
        let decl = let_(t, string_view::of(c"x"), source);
        (*decl.declarations.index_mut(0)).m().target = pattern.cast();
        push(out, decl.cast());
    }
    true
}

pub unsafe fn gen_destructuring_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_destructuring(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- functions and classes
// ------------------------------------------------------

pub static FUNCTION_DECL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_params() {
    FUNCTION_DECL_MAX_PARAMS.p().construct(
        string_view::of(c"generators.FunctionDecl.max_params"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of the function"),
    );
}

pub static FUNCTION_DECL_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_async_chance() {
    FUNCTION_DECL_ASYNC_CHANCE.p().construct(
        string_view::of(c"generators.FunctionDecl.async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the function is async"),
    );
}

pub static FUNCTION_DECL_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_generator_chance() {
    FUNCTION_DECL_GENERATOR_CHANCE.p().construct(
        string_view::of(c"generators.FunctionDecl.generator_chance"),
        0.08,
        0.0,
        1.0,
        string_view::of(c"probability that the function is a generator"),
    );
}

pub static FUNCTION_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_statements() {
    FUNCTION_DECL_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.FunctionDecl.max_statements"),
        5.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the function body before the optional return"),
    );
}

pub static FUNCTION_DECL_RETURN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_return_chance() {
    FUNCTION_DECL_RETURN_CHANCE.p().construct(
        string_view::of(c"generators.FunctionDecl.return_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the body ends with a return of a value"),
    );
}

pub static FUNCTION_DECL_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_call_chance() {
    FUNCTION_DECL_CALL_CHANCE.p().construct(
        string_view::of(c"generators.FunctionDecl.call_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the function is called right after its declaration"),
    );
}

pub static FUNCTION_DECL_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_calls() {
    FUNCTION_DECL_MAX_CALLS.p().construct(
        string_view::of(c"generators.FunctionDecl.max_calls"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most calls emitted right after the declaration"),
    );
}

pub static FUNCTION_DECL_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_strict_chance() {
    FUNCTION_DECL_STRICT_CHANCE.p().construct(
        string_view::of(c"generators.FunctionDecl.strict_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a function with simple parameters starts with a 'use strict' directive"),
    );
}

pub unsafe fn gen_function_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let name = ctx.builder.fresh_name(string_view::of(c"f"));
    let n = r.range(0, FUNCTION_DECL_MAX_PARAMS.p().as_int() as isize) as i32;
    let is_async = r.chance(FUNCTION_DECL_ASYNC_CHANCE.p().call());
    let is_generator = r.chance(FUNCTION_DECL_GENERATOR_CHANCE.p().call());
    rt::object!(GenContext, nested = ctx.nested(true, false, is_async, is_generator));
    // The function may call itself.
    nested.declare(name, js_type::FUNCTION, false);
    // Typed parameters (Fuzzilli's randomParameters()): the body uses them as
    // values of their types, and the calls pass values of these types.
    rt::scoped!(vector<u8, allocator<u8>>, types = vector::<u8, allocator<u8>>::new());
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = cg.parameters(nested, n, string_view::of(c"a"), Ptr::null(), types.p())
    );
    ctx.builder.record_info(name).parameters.assign_value_vector_2(types.p());
    // A "use strict" directive (Fuzzilli's StrictModeFunctionGenerator,
    // CodeGenerators.swift:1703) needs a simple parameter list.
    let strict =
        !ctx.syntax.strict && CodeGen::simple_parameters(params) && r.chance(FUNCTION_DECL_STRICT_CHANCE.p().call());
    if strict {
        nested.m().syntax.strict = true;
    }
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(
            nested,
            1i32.wrapping_add(r.small_count(FUNCTION_DECL_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
        )
    );
    if r.chance(FUNCTION_DECL_RETURN_CHANCE.p().call()) {
        body.push_back_move(return_(t(ctx), inner.value(js_type::UNKNOWN, 1)).cast());
    }
    if strict {
        body.insert(__wrap_iter::from_ptr(body.begin_mut()), Ptr::to(&mut cg.use_strict()));
    }
    let fn_ = function_decl(
        t(ctx),
        name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        is_async,
        is_generator,
    );
    fn_.base_function_data.params.assign_move(params);
    fn_.m().base_function_data.strict = strict;
    push(out, fn_.cast());
    ctx.declare(name, js_type::FUNCTION, false);
    // Use it right away most of the time.
    if r.chance(FUNCTION_DECL_CALL_CHANCE.p().call()) {
        let calls: i32 = 1i32.wrapping_add(r.small_count(FUNCTION_DECL_MAX_CALLS.p().as_int().wrapping_sub(1), 0.5));
        for _ in 0..calls {
            let mut call = cg.call_with_arguments(id(t(ctx), name).cast(), n.wrapping_add(1)).cast::<Expression>();
            if is_generator {
                // The call only makes the generator object. next() runs the body.
                call = call_method(
                    t(ctx),
                    call,
                    string_view::of(c"next"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast();
            }
            push(out, cg.stmt(call));
        }
    }
    true
}

pub unsafe fn gen_function_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_function_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_arrow_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    rt::scoped!(vector<u8, allocator<u8>>, types = vector::<u8, allocator<u8>>::new());
    let fn_ = cg.function_value(ctx.depth, types.p());
    push(out, cg.declare(fn_, js_type::FUNCTION, string_view::of(c"f")));
    ctx.builder.record_info(last_declared(ctx)).parameters.assign_value_vector_2(types.p());
    true
}

pub unsafe fn gen_arrow_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_arrow_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static CLASS_DECL_SUPER_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_super_class_chance() {
    CLASS_DECL_SUPER_CLASS_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.super_class_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the class extends a visible class or a builtin"),
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_params() {
    CLASS_DECL_CONSTRUCTOR_MAX_PARAMS.p().construct(
        string_view::of(c"generators.ClassDecl.constructor_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of the constructor"),
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_fields() {
    CLASS_DECL_CONSTRUCTOR_MAX_FIELDS.p().construct(
        string_view::of(c"generators.ClassDecl.constructor_max_fields"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most this.x = ... initializations in the constructor"),
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_statements() {
    CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ClassDecl.constructor_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most extra statements in the constructor after the field initializations"),
    );
}

pub static CLASS_DECL_MANY_MEMBERS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_many_members_chance() {
    CLASS_DECL_MANY_MEMBERS_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.many_members_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that a class has many members"),
    );
}

pub static CLASS_DECL_MANY_MEMBERS_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_many_members_count() {
    CLASS_DECL_MANY_MEMBERS_COUNT.p().construct(
        string_view::of(c"generators.ClassDecl.many_members_count"),
        5e01,
        1e01,
        2e02,
        string_view::of(c"most members when the class has many"),
    );
}

pub static CLASS_DECL_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_max_members() {
    CLASS_DECL_MAX_MEMBERS.p().construct(
        string_view::of(c"generators.ClassDecl.max_members"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most methods, accessors and fields besides the constructor"),
    );
}

pub static CLASS_DECL_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_chance() {
    CLASS_DECL_STATIC_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.static_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a member is static"),
    );
}

pub static CLASS_DECL_METHOD_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_async_chance() {
    CLASS_DECL_METHOD_ASYNC_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.method_async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a method is async"),
    );
}

pub static CLASS_DECL_METHOD_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_generator_chance() {
    CLASS_DECL_METHOD_GENERATOR_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.method_generator_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a method is a generator"),
    );
}

pub static CLASS_DECL_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_max_params() {
    CLASS_DECL_METHOD_MAX_PARAMS.p().construct(
        string_view::of(c"generators.ClassDecl.method_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of a method"),
    );
}

pub static CLASS_DECL_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_max_statements() {
    CLASS_DECL_METHOD_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ClassDecl.method_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in a method body before its return"),
    );
}

pub static CLASS_DECL_METHOD_THIS_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_this_store_chance() {
    CLASS_DECL_METHOD_THIS_STORE_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.method_this_store_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a method stores to this.x"),
    );
}

pub static CLASS_DECL_SUPER_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_super_call_chance() {
    CLASS_DECL_SUPER_CALL_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.super_call_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a method of a derived class calls a super method"),
    );
}

pub static CLASS_DECL_INSTANTIATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_instantiate_chance() {
    CLASS_DECL_INSTANTIATE_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.instantiate_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the class is instantiated right after its declaration"),
    );
}

pub static CLASS_DECL_INSTANTIATE_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_instantiate_max_args() {
    CLASS_DECL_INSTANTIATE_MAX_ARGS.p().construct(
        string_view::of(c"generators.ClassDecl.instantiate_max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to new C(...)"),
    );
}

pub static CLASS_DECL_EXPRESSION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_expression_chance() {
    CLASS_DECL_EXPRESSION_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.expression_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that the class is a class expression bound to a const (const C = class {...})"),
    );
}

pub static CLASS_DECL_STATIC_BLOCK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_block_chance() {
    CLASS_DECL_STATIC_BLOCK_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.static_block_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that the class gets a static { ... } block"),
    );
}

pub static CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_block_max_statements() {
    CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ClassDecl.static_block_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the static block"),
    );
}

pub unsafe fn gen_class_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"C"));
    let mut super_class: Ptr<Expression> = Ptr::null();
    if r.chance(CLASS_DECL_SUPER_CLASS_CHANCE.p().call()) {
        let id = cg.variable(js_type::CLASS);
        if !id.is_null() {
            super_class = id.cast();
        } else if r.coin() {
            super_class = ast_builder::id(
                t,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"Array".p(),
                    c"Error".p(),
                    c"Map".p(),
                    c"Set".p(),
                    c"Object".p(),
                    c"Promise".p(),
                    c"Uint8Array".p(),
                    c"Function".p(),
                    c"RegExp".p(),
                    c"Date".p(),
                ]))),
            )
            .cast();
        }
    }
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    // Plan the members first: their private names are visible in the whole
    // class body, the constructor and the static block included.
    let mut settings = ClassMemberSettings::new();
    settings.count = 1i32.wrapping_add(r.small_count(CLASS_DECL_MAX_MEMBERS.p().as_int().wrapping_sub(1), 0.5));
    if r.chance(CLASS_DECL_MANY_MEMBERS_CHANCE.p().call()) {
        settings.count = r.range(10, CLASS_DECL_MANY_MEMBERS_COUNT.p().as_int() as isize) as i32;
    }
    settings.has_super_class = !super_class.is_null();
    settings.static_chance = CLASS_DECL_STATIC_CHANCE.p().call();
    settings.method_async_chance = CLASS_DECL_METHOD_ASYNC_CHANCE.p().call();
    settings.method_generator_chance = CLASS_DECL_METHOD_GENERATOR_CHANCE.p().call();
    settings.method_max_params = CLASS_DECL_METHOD_MAX_PARAMS.p().as_int();
    settings.method_max_statements = CLASS_DECL_METHOD_MAX_STATEMENTS.p().as_int();
    settings.method_this_store_chance = CLASS_DECL_METHOD_THIS_STORE_CHANCE.p().call();
    settings.super_call_chance = CLASS_DECL_SUPER_CALL_CHANCE.p().call();
    rt::object!(ClassMemberPlan, plan = plan_class_members(ctx, cg, settings.p()));
    rt::object!(private_names = ScopedPrivateNames::construct(ctx, plan.private_names.p()));
    // Constructor.
    rt::scoped!(vector<u8, allocator<u8>>, constructor_types = vector::<u8, allocator<u8>>::new());
    {
        rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
        nested.m().syntax.strict = true;
        nested.m().syntax.in_method = true;
        nested.m().syntax.in_constructor = true;
        nested.m().syntax.has_super_class = !super_class.is_null();
        nested.m().syntax.class_this = true;
        let n = r.range(0, CLASS_DECL_CONSTRUCTOR_MAX_PARAMS.p().as_int() as isize) as i32;
        rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            params = cg.parameters(nested, n, string_view::of(c"a"), names.p(), constructor_types.p())
        );
        let inner = CodeGen::new(nested);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        if !super_class.is_null() {
            // Forward the parameters, a rest parameter as a spread.
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            args.reserve(names.size());
            let mut i: usize = 0;
            while i < names.size() {
                let mut arg = ast_builder::id(t, *names.index_mut(i)).cast::<Expression>();
                if (*params.index_mut(i)).is::<{ RestElement::KIND as u8 }>() {
                    arg = spread(t, arg).cast();
                }
                args.push_back_copy(arg);
                i += 1;
            }
            body.push_back_move(inner.stmt(
                call(t, t.make_super(-1, -1).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast(),
            ));
        }
        let fields: i32 =
            1i32.wrapping_add(r.small_count(CLASS_DECL_CONSTRUCTOR_MAX_FIELDS.p().as_int().wrapping_sub(1), 0.5));
        for _ in 0..fields {
            body.push_back_move(
                inner.stmt(
                    assign(
                        t,
                        inner.property_with_name(this_(t).cast(), inner.property_name()),
                        inner.value(js_type::UNKNOWN, 1),
                        AssignOp::Assign,
                    )
                    .cast(),
                ),
            );
        }
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            more = inner.body(nested, r.small_count(CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS.p().as_int(), 0.5))
        );
        body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), more.begin_mut(), more.end_mut());
        let constructor = function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            false,
            false,
        );
        constructor.base_function_data.params.assign_move(params);
        members.push_back_move(
            class_method(t, string_view::of(c"constructor"), constructor, MethodKind::Constructor, false).cast(),
        );
    }
    // Methods, accessors, fields.
    build_class_members(ctx, cg, settings.p(), plan, members.p());
    if r.chance(CLASS_DECL_STATIC_BLOCK_CHANCE.p().call()) {
        // static { ... }: runs once when the class is defined; `this` is the
        // class. The same context as the builder computes for a static block
        // of an imported program (Builder::context_at_slot).
        rt::object!(GenContext, nested = ctx.nested(false, false, false, false));
        nested.m().syntax.in_static_block = true;
        nested.m().syntax.in_method = true;
        nested.m().syntax.strict = true;
        nested.m().syntax.in_function = false;
        nested.m().syntax.in_async = false;
        nested.m().syntax.in_generator = false;
        nested.m().syntax.in_loop = false;
        nested.m().syntax.in_switch = false;
        nested.m().syntax.in_constructor = false;
        nested.m().syntax.has_arguments = false;
        nested.m().syntax.has_super_class = !super_class.is_null();
        nested.m().syntax.static_member = true;
        nested.m().syntax.class_this = true;
        nested.syntax.labels.clear();
        nested.syntax.loop_labels.clear();
        let inner = CodeGen::new(nested);
        let block = t.make_static_block(-1, -1);
        {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t_2 = inner.body(
                    nested,
                    1i32.wrapping_add(
                        r.small_count(CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)
                    )
                )
            );
            block.body.assign_move(t_2);
        }
        members.push_back_move(block.cast());
    }
    // Code after the class body cannot use its private names.
    private_names.restore();
    if r.chance(CLASS_DECL_EXPRESSION_CHANCE.p().call()) {
        push(
            out,
            const_(
                t,
                name,
                class(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    super_class,
                    Ptr::to(&mut rt::scoped(vector::new_move(members.p())).0),
                )
                .cast(),
            )
            .cast(),
        );
    } else {
        push(out, class_decl(t, name, super_class, Ptr::to(&mut rt::scoped(vector::new_move(members.p())).0)).cast());
    }
    ctx.declare(name, js_type::CLASS, true);
    ctx.builder.record_info(name).parameters.assign_value_vector_2(constructor_types.p());
    record_class_keys(ctx, name, *out.back_mut());
    // Instantiate it, with arguments of the constructor's parameter types.
    if r.chance(CLASS_DECL_INSTANTIATE_CHANCE.p().call()) {
        rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        push(
            out,
            cg.declare(
                make(t, ast_builder::id(t, name).cast(), {
                    if constructor_types.empty() {
                        cg.arguments_i32(t_2.p(), 0, CLASS_DECL_INSTANTIATE_MAX_ARGS.p().as_int());
                    } else {
                        cg.arguments_for(t_2.p(), constructor_types.p());
                    }
                    t_2.live()
                })
                .cast(),
                js_type::OBJECT,
                string_view::of(c"o"),
            ),
        );
    }
    true
}

pub unsafe fn gen_class_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_class_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static IIFE_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iife_async_chance() {
    IIFE_ASYNC_CHANCE.p().construct(
        string_view::of(c"generators.Iife.async_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the IIFE is async"),
    );
}

pub static IIFE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iife_max_statements() {
    IIFE_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.Iife.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the IIFE body"),
    );
}

pub unsafe fn gen_iife(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let is_async = r.chance(IIFE_ASYNC_CHANCE.p().call());
    let is_arrow = r.coin();
    rt::object!(GenContext, nested = ctx.nested(true, is_arrow, is_async, false));
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body =
            inner.body(nested, 1i32.wrapping_add(r.small_count(IIFE_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    let fn_: Ptr<Expression> = if is_arrow {
        arrow(
            t(ctx),
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            is_async,
        )
        .cast()
    } else {
        function(
            t(ctx),
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            is_async,
            false,
        )
        .cast()
    };
    push(
        out,
        cg.stmt(
            call(t(ctx), fn_, Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0))
                .cast(),
        ),
    );
    true
}

pub unsafe fn gen_iife_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_iife(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- operations
// -----------------------------------------------------------------

pub unsafe fn gen_binary_op(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let v = cg.binary_operation(0);
    push(out, cg.declare(v, Builder::guess_type(v), string_view::of(c"v")));
    true
}

pub unsafe fn gen_binary_op_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_binary_op(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_compare(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.declare(cg.comparison(0), js_type::BOOLEAN, string_view::of(c"b")));
    true
}

pub unsafe fn gen_compare_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_compare(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_unary_op(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let v = cg.unary_operation(0);
    if v.is::<{ UpdateExpression::KIND as u8 }>()
        || (v.is::<{ UnaryExpression::KIND as u8 }>()
            && matches!((*v).cast_mut::<UnaryExpression>().op, UnaryOp::Delete))
    {
        push(out, cg.stmt(v));
        return true;
    }
    push(out, cg.declare(v, Builder::guess_type(v), string_view::of(c"v")));
    true
}

pub unsafe fn gen_unary_op_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_unary_op(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_update(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let mut target = cg.mutable_variable(js_type::NUMBER).cast::<Expression>();
    if target.is_null() {
        target = cg.target();
    }
    if target.is::<{ Identifier::KIND as u8 }>()
        && eq((*target).cast_mut::<Identifier>().name, string_view::of(c"arguments"))
    {
        return false;
    }
    push(
        out,
        cg.stmt(
            update(t(ctx), if r.coin() { UpdateOp::Increment } else { UpdateOp::Decrement }, r.coin(), target).cast(),
        ),
    );
    true
}

pub unsafe fn gen_update_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_update(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ASSIGNMENT_PLAIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_assignment_plain_chance() {
    ASSIGNMENT_PLAIN_CHANCE.p().construct(
        string_view::of(c"generators.Assignment.plain_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of a plain = rather than a compound assignment operator"),
    );
}

pub static ASSIGNMENT_NUMBER_HINT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_assignment_number_hint_chance() {
    ASSIGNMENT_NUMBER_HINT_CHANCE.p().construct(
        string_view::of(c"generators.Assignment.number_hint_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the right-hand side of a compound assignment is generated as a number"),
    );
}

pub unsafe fn gen_assignment(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let target = cg.target();
    let op: AssignOp = if r.chance(ASSIGNMENT_PLAIN_CHANCE.p().call()) {
        AssignOp::Assign
    } else {
        CodeGen::random_compound_assign_op(r)
    };
    let mut hint = js_type::UNKNOWN;
    if target.is::<{ Identifier::KIND as u8 }>() {
        for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
            if eq(v.name, (*target).cast_mut::<Identifier>().name) {
                hint = v.type_;
            }
        }
    }
    if !matches!(op, AssignOp::Assign) && r.chance(ASSIGNMENT_NUMBER_HINT_CHANCE.p().call()) {
        hint = js_type::NUMBER;
    }
    push(out, cg.stmt(assign(t(ctx), target, cg.value(hint, 0), op).cast()));
    true
}

pub unsafe fn gen_assignment_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_assignment(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// `object?.name` or `object?.[key]` from a property load.
pub unsafe fn optional_chain(t: Ptr<Tree>, load: Ptr<Expression>) -> Ptr<Expression> {
    if !load.is::<{ MemberExpression::KIND as u8 }>() {
        return load;
    }
    (*load).cast_mut::<MemberExpression>().m().optional = true;
    chain(t, load).cast()
}

pub static PROPERTY_LOAD_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_load_optional_chance() {
    PROPERTY_LOAD_OPTIONAL_CHANCE.p().construct(
        string_view::of(c"generators.PropertyLoad.optional_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the load is an optional chain (o?.p)"),
    );
}

pub unsafe fn gen_property_load(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let mut v = cg.property(cg.object_like());
    if ctx.rng().chance(PROPERTY_LOAD_OPTIONAL_CHANCE.p().call()) {
        v = optional_chain(t(ctx), v);
    }
    push(out, cg.declare(v, js_type::UNKNOWN, string_view::of(c"v")));
    true
}

pub unsafe fn gen_property_load_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_property_load(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static PROPERTY_STORE_WRITABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_store_writable_chance() {
    PROPERTY_STORE_WRITABLE_CHANCE.p().construct(string_view::of(c"generators.PropertyStore.writable_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that a store to a value of known type uses a property that a store changes, for example lastIndex of a regexp or length of an array"));
}

pub static PROPERTY_STORE_KEEP_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_store_keep_type_chance() {
    PROPERTY_STORE_KEEP_TYPE_CHANCE.p().construct(
        string_view::of(c"generators.PropertyStore.keep_type_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a store to a known key stores a value of the type that the key had"),
    );
}

pub unsafe fn gen_property_store(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let mut object = cg.object_like();
    if object.is::<{ ObjectExpression::KIND as u8 }>() || object.is::<{ ArrayExpression::KIND as u8 }>() {
        // Bind literals first so that the store is observable.
        let decl = cg.declare(object, js_type::OBJECT, string_view::of(c"obj"));
        push(out, decl);
        object = ast_builder::id(
            t(ctx),
            (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target)
                .cast_mut::<Identifier>()
                .name,
        )
        .cast();
    }
    let mut target: Ptr<Expression> = Ptr::null();
    if r.chance(PROPERTY_STORE_WRITABLE_CHANCE.p().call()) {
        // Most properties of a builtin type are getters of its prototype.
        let mut type_ = Builder::guess_type(object);
        let id = object.as_mut::<Identifier, { Identifier::KIND as u8 }>();
        if !id.is_null() {
            for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
                if eq(v.name, id.name) {
                    type_ = v.type_;
                    break;
                }
            }
        }
        let bt = ctx.env.for_type(type_);
        if !bt.is_null() && !bt.writable.empty() {
            target = cg.property_with_name(object, *r.pick(bt.writable.p()));
        }
    }
    if target.is_null() {
        target = cg.property(object);
    }
    // A store to a known key mostly keeps the type of its value, so that the
    // field keeps its representation. Other stores generalize the field.
    // Fuzzilli: PropertyAssignmentGenerator, CodeGenerators.swift:1955.
    let mut type_ = js_type::UNKNOWN;
    let key = known_key_of(ctx, target);
    if key.base.has_value_2() && r.chance(PROPERTY_STORE_KEEP_TYPE_CHANCE.p().call()) {
        type_ = key.arrow_mut_2().type_;
    }
    let value = cg.value(type_, 0);
    record_store(ctx, target, value);
    push(out, cg.stmt(assign(t(ctx), target, value, AssignOp::Assign).cast()));
    true
}

pub unsafe fn gen_property_store_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_property_store(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ELEMENT_LOAD_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_load_variable_key_chance() {
    ELEMENT_LOAD_VARIABLE_KEY_CHANCE.p().construct(
        string_view::of(c"generators.ElementLoad.variable_key_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the index is a visible number variable rather than a generated key"),
    );
}

pub static ELEMENT_LOAD_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_load_optional_chance() {
    ELEMENT_LOAD_OPTIONAL_CHANCE.p().construct(
        string_view::of(c"generators.ElementLoad.optional_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the load is an optional chain (a?.[i])"),
    );
}

pub unsafe fn gen_element_load(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let id = cg.variable(if r.coin() { js_type::ARRAY } else { js_type::TYPED_ARRAY });
    let object: Ptr<Expression> = if !id.is_null() { id.cast() } else { cg.object_like() };
    let mut key: Ptr<Expression> = Ptr::null();
    if r.chance(ELEMENT_LOAD_VARIABLE_KEY_CHANCE.p().call()) {
        let id = cg.variable(js_type::NUMBER);
        if !id.is_null() {
            key = id.cast();
        }
    }
    if key.is_null() {
        key = cg.key();
    }
    let mut load = index(t(ctx), object, key).cast::<Expression>();
    if r.chance(ELEMENT_LOAD_OPTIONAL_CHANCE.p().call()) {
        load = optional_chain(t(ctx), load);
    }
    push(out, cg.declare(load, js_type::UNKNOWN, string_view::of(c"v")));
    true
}

pub unsafe fn gen_element_load_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_element_load(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ELEMENT_STORE_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_store_variable_key_chance() {
    ELEMENT_STORE_VARIABLE_KEY_CHANCE.p().construct(
        string_view::of(c"generators.ElementStore.variable_key_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the index is a visible number variable rather than a generated key"),
    );
}

pub unsafe fn gen_element_store(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let id = cg.variable(if r.coin() { js_type::ARRAY } else { js_type::TYPED_ARRAY });
    let object: Ptr<Expression> = if !id.is_null() {
        id.cast()
    } else {
        let id2 = cg.variable(js_type::OBJECT);
        if !id2.is_null() { id2.cast() } else { return false }
    };
    let mut key: Ptr<Expression> = Ptr::null();
    if r.chance(ELEMENT_STORE_VARIABLE_KEY_CHANCE.p().call()) {
        let id = cg.variable(js_type::NUMBER);
        if !id.is_null() {
            key = id.cast();
        }
    }
    if key.is_null() {
        key = cg.key();
    }
    push(
        out,
        cg.stmt(
            assign(t(ctx), index(t(ctx), object, key).cast(), cg.value(js_type::UNKNOWN, 0), AssignOp::Assign).cast(),
        ),
    );
    true
}

pub unsafe fn gen_element_store_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_element_store(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_property_delete(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let mut object = cg.variable(js_type::OBJECT);
    if object.is_null() {
        object = cg.variable(js_type::ARRAY);
    }
    if object.is_null() {
        return false;
    }
    push(out, cg.stmt(unary(t(ctx), UnaryOp::Delete, cg.property(object.cast())).cast()));
    true
}

pub unsafe fn gen_property_delete_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_property_delete(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static METHOD_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_declare_chance() {
    METHOD_CALL_DECLARE_CHANCE.p().construct(
        string_view::of(c"generators.MethodCall.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the call result is bound to a variable rather than discarded"),
    );
}

pub static METHOD_CALL_KEY_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_key_variable_chance() {
    METHOD_CALL_KEY_VARIABLE_CHANCE.p().construct(
        string_view::of(c"generators.MethodCall.key_variable_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(
            c"probability that the method name goes to a const first and the call reads the method with it (o[k](...))",
        ),
    );
}

pub static METHOD_CALL_TYPED_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_typed_receiver_chance() {
    METHOD_CALL_TYPED_RECEIVER_CHANCE.p().construct(string_view::of(c"generators.MethodCall.typed_receiver_chance"), 0.6, 0.0, 1.0, string_view::of(c"probability that the receiver is a visible variable of a builtin type with its own methods, if there is one (Fuzzilli's MethodCallGenerator calls the methods of the receiver's type)"));
}

/// The result type of `object.name(...)` in the model, or UNKNOWN.
pub unsafe fn method_result_type(ctx: Ptr<GenContext>, object: Ptr<Expression>, name: string_view) -> JsType {
    let id = object.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if id.is_null() {
        return js_type::UNKNOWN;
    }
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if !eq(v.name, id.name) {
            continue;
        }
        let bt = ctx.env.for_type(v.type_);
        if !bt.is_null() {
            for m in rt::each(bt.methods.begin().__i, bt.methods.end().__i) {
                if eq(m.name, name) {
                    return m.result;
                }
            }
        }
        break;
    }
    js_type::UNKNOWN
}

/// CodeGenerators.swift:2262 (MethodCallGenerator).
pub unsafe fn gen_method_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut object: Ptr<Expression> = Ptr::null();
    if r.chance(METHOD_CALL_TYPED_RECEIVER_CHANCE.p().call()) {
        object = cg.typed_receiver().cast();
    }
    if object.is_null() {
        object = cg.object_like();
    }
    let call = cg.method_call(object, Builder::guess_type(object));
    let callee =
        (*call).cast_mut::<CallExpression>().callee.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>();
    let mut result = js_type::UNKNOWN;
    if !callee.is_null() && !callee.computed {
        let id = callee.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
        if !id.is_null() {
            result = method_result_type(ctx, object, id.name);
        }
    }
    if !callee.is_null() && r.chance(METHOD_CALL_KEY_VARIABLE_CHANCE.p().call()) {
        // The name goes to a const k, and the call reads the method with o[k].
        let mut name = string_view::new();
        if !callee.computed {
            let id = callee.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
            if !id.is_null() {
                name = id.name;
            }
        } else {
            let key = callee.property.as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
            if !key.is_null() {
                name = t.intern(key.value.to_basic_string_view());
            }
        }
        if !name.empty() {
            push(out, cg.declare(str_(t, name).cast(), js_type::STRING, string_view::of(c"k")));
            callee.m().property = ast_builder::id(t, last_declared(ctx)).cast();
            callee.m().computed = true;
        }
    }
    if r.chance(METHOD_CALL_DECLARE_CHANCE.p().call()) {
        // The result type lets later calls use the result (an iterator of
        // m.keys(), the Temporal.Duration of d.until(x)).
        push(out, cg.declare(call, result, string_view::of(c"v")));
    } else {
        push(out, cg.stmt(call));
    }
    true
}

pub unsafe fn gen_method_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_method_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static FUNCTION_CALL_UNTYPED_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_untyped_callee_chance() {
    FUNCTION_CALL_UNTYPED_CALLEE_CHANCE.p().construct(
        string_view::of(c"generators.FunctionCall.untyped_callee_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of calling an untyped variable when no function variable is visible"),
    );
}

pub static FUNCTION_CALL_CALL_APPLY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_call_apply_chance() {
    FUNCTION_CALL_CALL_APPLY_CHANCE.p().construct(
        string_view::of(c"generators.FunctionCall.call_apply_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of f.call(thisArg, ...)/f.apply(thisArg, [...]) rather than a direct call"),
    );
}

pub static FUNCTION_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_declare_chance() {
    FUNCTION_CALL_DECLARE_CHANCE.p().construct(
        string_view::of(c"generators.FunctionCall.declare_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the call result is bound to a variable rather than discarded"),
    );
}

pub unsafe fn gen_function_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let mut callee = cg.variable(js_type::FUNCTION);
    if callee.is_null() && r.chance(FUNCTION_CALL_UNTYPED_CALLEE_CHANCE.p().call()) {
        callee = cg.variable(js_type::UNKNOWN);
    }
    if callee.is_null() {
        return false;
    }
    let mut call = cg.call_with_arguments(callee.cast(), 3).cast::<Expression>();
    if r.chance(FUNCTION_CALL_CALL_APPLY_CHANCE.p().call()) {
        // f.call(thisArg, ...) / f.apply(thisArg, [...]), with arguments of the
        // parameter types if they are known.
        let info = ctx.builder.info_of(callee.name);
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            typed = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        if !info.is_null() && !info.parameters.empty() {
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = cg.arguments_for(info.parameters.p()));
            typed.assign_move(t);
        }
        if r.coin() {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::from_initializer_list(initializer_list::of(&[cg.object_like()]))
            );
            if typed.empty() {
                args.push_back_move(cg.value(js_type::UNKNOWN, 1));
            }
            args.insert_copy_with_last(__wrap_iter::from_ptr(args.end_mut()), typed.begin_mut(), typed.end_mut());
            call = call_method(
                self::t(ctx),
                callee.cast(),
                string_view::of(c"call"),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast();
        } else {
            let list: Ptr<Expression> = if typed.empty() {
                cg.array_literal(1)
            } else {
                array(self::t(ctx), Ptr::to(&mut rt::scoped(vector::new_copy(typed.p())).0)).cast()
            };
            call = call_method(
                self::t(ctx),
                callee.cast(),
                string_view::of(c"apply"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.object_like(), list]))).0,
                ),
            )
            .cast();
        }
    }
    if r.chance(FUNCTION_CALL_DECLARE_CHANCE.p().call()) {
        push(out, cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        push(out, cg.stmt(call));
    }
    true
}

pub unsafe fn gen_function_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_function_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static BUILTIN_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_call_declare_chance() {
    BUILTIN_CALL_DECLARE_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinCall.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the call result is bound to a variable rather than discarded"),
    );
}

pub unsafe fn gen_builtin_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let call = cg.builtin_call();
    if r.chance(BUILTIN_CALL_DECLARE_CHANCE.p().call()) {
        push(out, cg.declare(call, Builder::guess_type(call), string_view::of(c"v")));
    } else {
        push(out, cg.stmt(call));
    }
    true
}

pub unsafe fn gen_builtin_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_builtin_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static CONSTRUCT_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_max_args() {
    CONSTRUCT_MAX_ARGS.p().construct(
        string_view::of(c"generators.Construct.max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to new on a visible class or function"),
    );
}

pub unsafe fn gen_construct(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let mut v: Ptr<Expression> = Ptr::null();
    if r.coin() {
        let id = cg.variable(js_type::CLASS);
        if !id.is_null() {
            let a = self::t(ctx);
            rt::object!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                t = cg.arguments_i32(0, CONSTRUCT_MAX_ARGS.p().as_int())
            );
            v = make(a, id.cast(), t).cast();
        }
    }
    if v.is_null() && r.coin() {
        let id = cg.variable(js_type::FUNCTION);
        if !id.is_null() {
            let a = self::t(ctx);
            rt::object!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                t = cg.arguments_i32(0, CONSTRUCT_MAX_ARGS.p().as_int())
            );
            v = make(a, id.cast(), t).cast();
        }
    }
    if v.is_null() {
        v = cg.construct(js_type::UNKNOWN);
    }
    if v.is_null() {
        return false;
    }
    push(out, cg.declare(v, Builder::guess_type(v), string_view::of(c"o")));
    true
}

pub unsafe fn gen_construct_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_construct(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_type_check(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let v: Ptr<Expression> = match r.index(4) {
        0 => unary(t(ctx), UnaryOp::Typeof, cg.value(js_type::UNKNOWN, 1)).cast(),
        1 => {
            let mut ctor = cg.variable(js_type::CLASS).cast::<Expression>();
            if ctor.is_null() {
                ctor = id(
                    t(ctx),
                    string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"Object".p(),
                        c"Array".p(),
                        c"Function".p(),
                        c"Error".p(),
                        c"Map".p(),
                        c"Set".p(),
                    ]))),
                )
                .cast();
            }
            binary(t(ctx), BinaryOp::Instanceof, cg.value(js_type::UNKNOWN, 1), ctor).cast()
        }
        2 => binary(
            t(ctx),
            BinaryOp::In,
            if r.coin() { cg.key() } else { str_(t(ctx), cg.property_name()).cast() },
            cg.object_like(),
        )
        .cast(),
        _ => {
            let type_str = str_(
                t(ctx),
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"undefined".p(),
                    c"object".p(),
                    c"boolean".p(),
                    c"number".p(),
                    c"bigint".p(),
                    c"string".p(),
                    c"symbol".p(),
                    c"function".p(),
                ]))),
            )
            .cast::<Expression>();
            binary(
                t(ctx),
                CodeGen::random_comparison_op(r),
                unary(t(ctx), UnaryOp::Typeof, cg.value(js_type::UNKNOWN, 1)).cast(),
                type_str,
            )
            .cast()
        }
    };
    push(out, cg.declare(v, Builder::guess_type(v), string_view::of(c"b")));
    true
}

pub unsafe fn gen_type_check_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_type_check(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static SPREAD_CALL_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_method_chance() {
    SPREAD_CALL_METHOD_CHANCE.p().construct(string_view::of(c"generators.SpreadCall.method_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that the spread goes to a method call on an object (o.m(...arr), o[\"m\"](...arr)) rather than to a function call"));
}

pub static SPREAD_CALL_CONSTRUCT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_construct_chance() {
    SPREAD_CALL_CONSTRUCT_CHANCE.p().construct(
        string_view::of(c"generators.SpreadCall.construct_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a function call spread is a new C(...it) of a visible class instead"),
    );
}

pub static SPREAD_CALL_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_max_args() {
    SPREAD_CALL_MAX_ARGS.p().construct(
        string_view::of(c"generators.SpreadCall.max_args"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most arguments of a function call with spreads"),
    );
}

pub static SPREAD_CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_spread_chance() {
    SPREAD_CALL_SPREAD_CHANCE.p().construct(
        string_view::of(c"generators.SpreadCall.spread_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that each further argument is a spread too"),
    );
}

/// Spreads take any iterable kind: strings, Maps, Sets, typed arrays,
/// iterators and generator objects (any_iterable), several times in one call,
/// as in Fuzzilli's *CallWithSpreadGenerator (CodeGenerators.swift:2283-2373).
pub unsafe fn gen_spread_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    if r.chance(SPREAD_CALL_METHOD_CHANCE.p().call()) {
        let object = cg.object_like();
        let call = (*cg.method_call(object, Builder::guess_type(object))).cast_mut::<CallExpression>();
        if call.arguments.empty() || !(*call.arguments.back_mut()).is::<{ SpreadElement::KIND as u8 }>() {
            call.arguments.push_back_move(spread(t(ctx), any_iterable(cg)).cast());
        }
        push(out, cg.declare(call.cast(), js_type::UNKNOWN, string_view::of(c"v")));
        return true;
    }
    // The first spread is at a random position, the other arguments are
    // spreads or values.
    let n: i32 = 1i32.wrapping_add(r.index(SPREAD_CALL_MAX_ARGS.p().as_int() as usize) as i32);
    let first = r.index(n as usize);
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for i in 0..n {
        if i as usize == first || r.chance(SPREAD_CALL_SPREAD_CHANCE.p().call()) {
            args.push_back_move(spread(t(ctx), any_iterable(cg)).cast());
        } else {
            args.push_back_move(cg.value(js_type::UNKNOWN, 1));
        }
    }
    if r.chance(SPREAD_CALL_CONSTRUCT_CHANCE.p().call()) {
        let cls = cg.variable(js_type::CLASS);
        if !cls.is_null() {
            cg.declare_maybe_guarded(
                out,
                make(t(ctx), cls.cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast(),
                js_type::OBJECT,
                string_view::of(c"o"),
                1.0,
            );
            return true;
        }
    }
    let callee = cg.callable();
    push(
        out,
        cg.declare(
            ast_builder::call(t(ctx), callee, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast(),
            js_type::UNKNOWN,
            string_view::of(c"v"),
        ),
    );
    true
}

pub unsafe fn gen_spread_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_spread_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- control flow
// ---------------------------------------------------------------

pub static COUNTED_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_max_statements() {
    COUNTED_LOOP_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.CountedLoop.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static COUNTED_LOOP_LITERAL_COUNT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_literal_count_chance() {
    COUNTED_LOOP_LITERAL_COUNT_CHANCE.p().construct(
        string_view::of(c"generators.CountedLoop.literal_count_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the loop bound is a literal count rather than a computed number"),
    );
}

pub static COUNTED_LOOP_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_length_chance() {
    COUNTED_LOOP_LENGTH_CHANCE.p().construct(string_view::of(c"generators.CountedLoop.length_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability that the loop bound is the length of a visible variable (no iteration if the value has no length)"));
}

pub static COUNTED_LOOP_ZERO_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_zero_chance() {
    COUNTED_LOOP_ZERO_CHANCE.p().construct(
        string_view::of(c"generators.CountedLoop.zero_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(
            c"probability that the loop bound is 0, so that the body never runs and its feedback stays empty",
        ),
    );
}

/// `v.length` for a visible variable that is not null or undefined, or
/// nullptr. An untyped variable gets `v?.length`, because it can be
/// undefined, for example a parameter without an argument.
pub unsafe fn length_of_variable(ctx: Ptr<GenContext>) -> Ptr<Expression> {
    rt::scoped!(
        vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
        candidates = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
    );
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if v.type_ == js_type::NULLISH || (eq(v.name, string_view::of(c"arguments")) && !ctx.syntax.has_arguments) {
            continue;
        }
        candidates.push_back_move(v);
    }
    if candidates.empty() {
        return Ptr::null();
    }
    let v = *ctx.rng().pick_mut(candidates.p());
    let length = member(t(ctx), id(t(ctx), v.name).cast(), string_view::of(c"length")).cast::<Expression>();
    if v.type_ == js_type::UNKNOWN { optional_chain(t(ctx), length) } else { length }
}

pub unsafe fn gen_counted_loop(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    rt::object!(GenContext, inner = ctx.inner(true, false));
    inner.declare(counter, js_type::NUMBER, false);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = icg.body(
            inner,
            1i32.wrapping_add(r.small_count(COUNTED_LOOP_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
        )
    );
    let mut count: Ptr<Expression> = Ptr::null();
    if r.chance(COUNTED_LOOP_LENGTH_CHANCE.p().call()) {
        count = length_of_variable(ctx);
    }
    if count.is_null() && r.chance(COUNTED_LOOP_ZERO_CHANCE.p().call()) {
        count = num(t(ctx), 0.0).cast();
    }
    if count.is_null() {
        count = if r.chance(COUNTED_LOOP_LITERAL_COUNT_CHANCE.p().call()) {
            num(t(ctx), loop_count(r)).cast()
        } else {
            cg.value(js_type::NUMBER, 1)
        };
    }
    push(
        out,
        counted_loop(t(ctx), counter, count, block(t(ctx), Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast())
            .cast(),
    );
    true
}

pub unsafe fn gen_counted_loop_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_counted_loop(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static WHILE_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_while_loop_max_statements() {
    WHILE_LOOP_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.WhileLoop.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static WHILE_LOOP_DO_WHILE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_while_loop_do_while_chance() {
    WHILE_LOOP_DO_WHILE_CHANCE.p().construct(
        string_view::of(c"generators.WhileLoop.do_while_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of do-while rather than while"),
    );
}

pub unsafe fn gen_while_loop(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    // Bounded: let n = 0; while (cond && n++ < N) { ... }
    let counter = ctx.builder.fresh_name(string_view::of(c"n"));
    push(out, let_(t, counter, num(t, 0.0).cast()).cast());
    rt::object!(GenContext, inner = ctx.inner(true, false));
    inner.declare(counter, js_type::NUMBER, false);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = icg
            .body(inner, 1i32.wrapping_add(r.small_count(WHILE_LOOP_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    let bound = binary(
        t,
        BinaryOp::LessThan,
        update(t, UpdateOp::Increment, false, id(t, counter).cast()).cast(),
        num(t, loop_count(r)).cast(),
    )
    .cast::<Expression>();
    let test: Ptr<Expression> =
        if r.coin() { bound } else { logical(t, LogicalOp::And, cg.condition(1), bound).cast() };
    if r.chance(WHILE_LOOP_DO_WHILE_CHANCE.p().call()) {
        push(out, do_while(t, block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast(), test).cast());
    } else {
        push(out, while_(t, test, block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast()).cast());
    }
    true
}

pub unsafe fn gen_while_loop_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_while_loop(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static FOR_OF_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_max_statements() {
    FOR_OF_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ForOf.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static FOR_OF_AWAIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_await_chance() {
    FOR_OF_AWAIT_CHANCE.p().construct(
        string_view::of(c"generators.ForOf.await_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of for await when in an async context"),
    );
}

pub static FOR_OF_CONST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_const_chance() {
    FOR_OF_CONST_CHANCE.p().construct(
        string_view::of(c"generators.ForOf.const_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the loop variable is const rather than let"),
    );
}

pub unsafe fn gen_for_of(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut iterable: Ptr<Expression> = Ptr::null();
    match r.index(6) {
        0 => {
            iterable = cg.variable(js_type::ARRAY).cast();
        }
        1 => {
            iterable = cg.variable(js_type::STRING).cast();
        }
        2 => {
            iterable = cg.variable(if r.coin() { js_type::MAP } else { js_type::SET }).cast();
        }
        3 => {
            iterable = cg.variable(js_type::TYPED_ARRAY).cast();
        }
        4 => {
            iterable = call_method(
                t,
                id(t, string_view::of(c"Object")).cast(),
                if r.coin() { string_view::of(c"keys") } else { string_view::of(c"entries") },
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.object_like()]))).0),
            )
            .cast();
        }
        _ => {}
    }
    if iterable.is_null() {
        iterable = cg.array_literal(1);
    }
    let name = ctx.builder.fresh_name(string_view::of(c"e"));
    rt::object!(GenContext, inner = ctx.inner(true, false));
    inner.declare(name, js_type::UNKNOWN, false);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body =
            icg.body(inner, 1i32.wrapping_add(r.small_count(FOR_OF_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    let is_await = ctx.syntax.in_async && !ctx.syntax.in_static_block && r.chance(FOR_OF_AWAIT_CHANCE.p().call());
    push(
        out,
        for_of(
            t,
            if r.chance(FOR_OF_CONST_CHANCE.p().call()) { VariableKind::Const } else { VariableKind::Let },
            name,
            iterable,
            block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast(),
            is_await,
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_for_of_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_for_of(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static FOR_IN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_in_max_statements() {
    FOR_IN_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ForIn.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static FOR_IN_TOUCH_PROPERTY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_in_touch_property_chance() {
    FOR_IN_TOUCH_PROPERTY_CHANCE.p().construct(
        string_view::of(c"generators.ForIn.touch_property_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the body starts by loading obj[k] when the object is a variable"),
    );
}

pub unsafe fn gen_for_in(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"k"));
    let object = cg.object_like();
    rt::object!(GenContext, inner = ctx.inner(true, false));
    inner.declare(name, js_type::STRING, false);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body =
            icg.body(inner, 1i32.wrapping_add(r.small_count(FOR_IN_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    if r.chance(FOR_IN_TOUCH_PROPERTY_CHANCE.p().call()) && object.is::<{ Identifier::KIND as u8 }>() {
        // Touch the property inside the loop.
        body.insert(
            __wrap_iter::from_ptr(body.begin_mut()),
            Ptr::to(&mut icg.declare(
                index(t, id(t, (*object).cast_mut::<Identifier>().name).cast(), id(t, name).cast()).cast(),
                js_type::UNKNOWN,
                string_view::of(c"v"),
            )),
        );
    }
    push(
        out,
        for_in(t, VariableKind::Let, name, object, block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast())
            .cast(),
    );
    true
}

pub unsafe fn gen_for_in_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_for_in(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static IF_ELSE_ELSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_if_else_else_chance() {
    IF_ELSE_ELSE_CHANCE.p().construct(
        string_view::of(c"generators.IfElse.else_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the if has an else branch"),
    );
}

pub unsafe fn gen_if_else(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        consequent = inner_body(ctx, cg, false, false, INNER_BODY_MAX_STATEMENTS.p().as_int())
    );
    let mut alternate: Ptr<Statement> = Ptr::null();
    if r.chance(IF_ELSE_ELSE_CHANCE.p().call()) {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            alt = inner_body(ctx, cg, false, false, INNER_BODY_MAX_STATEMENTS.p().as_int())
        );
        alternate = block(t, Ptr::to(&mut rt::scoped(vector::new_move(alt)).0)).cast();
    }
    push(
        out,
        if_(t, cg.condition(0), block(t, Ptr::to(&mut rt::scoped(vector::new_move(consequent)).0)).cast(), alternate)
            .cast(),
    );
    true
}

pub unsafe fn gen_if_else_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_if_else(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static SWITCH_MAX_CASES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_max_cases() {
    SWITCH_MAX_CASES.p().construct(
        string_view::of(c"generators.Switch.max_cases"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most case clauses, not counting default"),
    );
}

pub static SWITCH_CASE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_case_max_statements() {
    SWITCH_CASE_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.Switch.case_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in a case or default body"),
    );
}

pub static SWITCH_BREAK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_break_chance() {
    SWITCH_BREAK_CHANCE.p().construct(
        string_view::of(c"generators.Switch.break_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a case ends with break"),
    );
}

pub static SWITCH_INTEGER_LABEL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_integer_label_chance() {
    SWITCH_INTEGER_LABEL_CHANCE.p().construct(
        string_view::of(c"generators.Switch.integer_label_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a case label is an integer literal rather than an arbitrary value"),
    );
}

pub static SWITCH_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_default_chance() {
    SWITCH_DEFAULT_CHANCE.p().construct(
        string_view::of(c"generators.Switch.default_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the switch has a default clause"),
    );
}

pub unsafe fn gen_switch(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let discriminant = cg.value(if r.coin() { js_type::NUMBER } else { js_type::UNKNOWN }, 0);
    rt::scoped!(
        vector<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>,
        cases = vector::<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>::new()
    );
    let n: i32 = 1i32.wrapping_add(r.small_count(SWITCH_MAX_CASES.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..n {
        rt::object!(GenContext, inner = ctx.inner(false, true));
        let icg = CodeGen::new(inner);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = icg.body(
                inner,
                1i32.wrapping_add(r.small_count(SWITCH_CASE_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
            )
        );
        if r.chance(SWITCH_BREAK_CHANCE.p().call()) {
            body.push_back_move(break_(t, string_view::new()).cast());
        }
        cases.push_back_move(case(
            t,
            if r.chance(SWITCH_INTEGER_LABEL_CHANCE.p().call()) { cg.integer() } else { cg.value(js_type::UNKNOWN, 1) },
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        ));
    }
    if r.chance(SWITCH_DEFAULT_CHANCE.p().call()) {
        rt::object!(GenContext, inner = ctx.inner(false, true));
        let icg = CodeGen::new(inner);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = icg.body(
                inner,
                1i32.wrapping_add(r.small_count(SWITCH_CASE_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
            )
        );
        cases.insert(
            __wrap_iter::from_ptr(cases.begin_mut().add(r.index(cases.size().wrapping_add(1)) as isize)),
            Ptr::to(&mut case(t, Ptr::null(), Ptr::to(&mut rt::scoped(vector::new_move(body)).0))),
        );
    }
    push(out, switch(t, discriminant, Ptr::to(&mut rt::scoped(vector::new_move(cases.p())).0)).cast());
    true
}

pub unsafe fn gen_switch_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_switch(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static TRY_CATCH_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_throw_chance() {
    TRY_CATCH_THROW_CHANCE.p().construct(
        string_view::of(c"generators.TryCatch.throw_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the try block ends with a throw"),
    );
}

pub static TRY_CATCH_PARAM_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_param_chance() {
    TRY_CATCH_PARAM_CHANCE.p().construct(
        string_view::of(c"generators.TryCatch.param_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the catch clause binds the exception"),
    );
}

pub static TRY_CATCH_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_handler_max_statements() {
    TRY_CATCH_HANDLER_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.TryCatch.handler_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in the catch handler"),
    );
}

pub static TRY_CATCH_FINALLY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_finally_chance() {
    TRY_CATCH_FINALLY_CHANCE.p().construct(
        string_view::of(c"generators.TryCatch.finally_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of a finally block"),
    );
}

pub static TRY_CATCH_FINALLY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_finally_max_statements() {
    TRY_CATCH_FINALLY_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.TryCatch.finally_max_statements"),
        2.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the finally block"),
    );
}

pub static TRY_CATCH_RICH_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_rich_handler_chance() {
    TRY_CATCH_RICH_HANDLER_CHANCE.p().construct(string_view::of(c"generators.TryCatch.rich_handler_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the catch handler gets a full nested body (loops, and await or yield where the function allows them)"));
}

pub static TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_rich_handler_max_statements() {
    TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.TryCatch.rich_handler_max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in such a catch handler"),
    );
}

pub unsafe fn gen_try_catch(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        block = inner_body(ctx, cg, false, false, INNER_BODY_MAX_STATEMENTS.p().as_int())
    );
    if r.chance(TRY_CATCH_THROW_CHANCE.p().call()) {
        block.push_back_move(throw(t, cg.value(js_type::UNKNOWN, 1)).cast());
    }
    let param: string_view = if r.chance(TRY_CATCH_PARAM_CHANCE.p().call()) {
        ctx.builder.fresh_name(string_view::of(c"e"))
    } else {
        string_view::new()
    };
    rt::object!(GenContext, inner = ctx.inner(false, false));
    if !param.empty() {
        inner.declare(param, js_type::ERROR, false);
    }
    let icg = CodeGen::new(inner);
    // The handler is a merge point of the exception edges of the try block.
    let handler_statements: i32 = if r.chance(TRY_CATCH_RICH_HANDLER_CHANCE.p().call()) {
        1i32.wrapping_add(r.small_count(TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
    } else {
        r.small_count(TRY_CATCH_HANDLER_MAX_STATEMENTS.p().as_int(), 0.5)
    };
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, handler = icg.body(inner, handler_statements));
    if r.chance(TRY_CATCH_FINALLY_CHANCE.p().call()) {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            finalizer = inner_body(ctx, cg, false, false, TRY_CATCH_FINALLY_MAX_STATEMENTS.p().as_int())
        );
        push(
            out,
            try_(
                t,
                Ptr::to(&mut rt::scoped(vector::new_move(block)).0),
                param,
                Ptr::to(&mut rt::scoped(vector::new_move(handler)).0),
                finalizer,
            )
            .cast(),
        );
    } else {
        push(
            out,
            try_(
                t,
                Ptr::to(&mut rt::scoped(vector::new_move(block)).0),
                param,
                Ptr::to(&mut rt::scoped(vector::new_move(handler)).0),
                Ptr::null(),
            )
            .cast(),
        );
    }
    true
}

pub unsafe fn gen_try_catch_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_try_catch(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static THROW_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_throw_handler_chance() {
    THROW_HANDLER_CHANCE.p().construct(
        string_view::of(c"generators.Throw.handler_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the catch handler gets statements, which can use the exception"),
    );
}

pub static THROW_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_throw_handler_max_statements() {
    THROW_HANDLER_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.Throw.handler_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in such a catch handler"),
    );
}

pub unsafe fn gen_throw(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let error = r.coin();
    let value: Ptr<Expression> = if error {
        make(
            t,
            id(
                t,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"Error".p(),
                    c"TypeError".p(),
                    c"RangeError".p(),
                    c"SyntaxError".p(),
                ]))),
            )
            .cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.string()]))).0),
        )
        .cast()
    } else {
        cg.value(js_type::UNKNOWN, 1)
    };
    // Only inside a try so that execution continues.
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        block = vector::from_initializer_list(initializer_list::of(&[throw(t, value).cast()]))
    );
    let param = ctx.builder.fresh_name(string_view::of(c"e"));
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        handler = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if r.chance(THROW_HANDLER_CHANCE.p().call()) {
        rt::object!(GenContext, inner = ctx.inner(false, false));
        inner.declare(param, if error { js_type::ERROR } else { js_type::UNKNOWN }, false);
        let icg = CodeGen::new(inner);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = icg.body(
                inner,
                1i32.wrapping_add(r.small_count(THROW_HANDLER_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
            )
        );
        handler.assign_move(t_2);
    }
    push(
        out,
        try_(
            t,
            Ptr::to(&mut rt::scoped(vector::new_move(block.p())).0),
            param,
            Ptr::to(&mut rt::scoped(vector::new_move(handler.p())).0),
            Ptr::null(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_throw_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_throw(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static LABELED_BLOCK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_block_max_statements() {
    LABELED_BLOCK_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.LabeledBlock.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the labeled block"),
    );
}

pub unsafe fn gen_labeled_block(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let label = ctx.builder.fresh_name(string_view::of(c"L"));
    rt::object!(GenContext, inner = ctx.inner(false, false));
    inner.syntax.labels.push_back_copy(label);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = icg.body(
            inner,
            1i32.wrapping_add(r.small_count(LABELED_BLOCK_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
        )
    );
    if r.coin() {
        body.insert(
            __wrap_iter::from_ptr(body.begin_mut().add(r.index(body.size().wrapping_add(1)) as isize)),
            Ptr::to(&mut if_(t, icg.condition(1), break_(t, label).cast(), Ptr::null()).cast()),
        );
    } else {
        body.push_back_move(break_(t, label).cast());
    }
    push(out, labeled(t, label, block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast()).cast());
    true
}

pub unsafe fn gen_labeled_block_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_labeled_block(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static RETURN_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_value_chance() {
    RETURN_VALUE_CHANCE.p().construct(
        string_view::of(c"generators.Return.value_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the return has a value"),
    );
}

pub static RETURN_CONDITIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_conditional_chance() {
    RETURN_CONDITIONAL_CHANCE.p().construct(
        string_view::of(c"generators.Return.conditional_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(
            c"probability that the return is guarded by an if (keeping the rest of the function reachable)",
        ),
    );
}

pub unsafe fn gen_return(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    // Conditional returns keep the rest of the function reachable.
    let ret_ = return_(
        t(ctx),
        if r.chance(RETURN_VALUE_CHANCE.p().call()) { cg.value(js_type::UNKNOWN, 0) } else { Ptr::null() },
    )
    .cast::<Statement>();
    if r.chance(RETURN_CONDITIONAL_CHANCE.p().call()) {
        push(
            out,
            if_(
                t(ctx),
                cg.condition(0),
                block(t(ctx), Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[ret_]))).0))
                    .cast(),
                Ptr::null(),
            )
            .cast(),
        );
    } else {
        push(out, ret_);
    }
    true
}

pub unsafe fn gen_return_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_return(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static BREAK_CONTINUE_LABEL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_break_continue_label_chance() {
    BREAK_CONTINUE_LABEL_CHANCE.p().construct(
        string_view::of(c"generators.BreakContinue.label_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the break or continue names an enclosing label (a loop label for continue)"),
    );
}

/// Fuzzilli's LoopBreakGenerator and ContinueGenerator
/// (CodeGenerators.swift:3026, :3031) also name a label.
pub unsafe fn gen_break_continue(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    // The loop labels that are still in reach.
    rt::scoped!(vector<string_view, allocator<string_view>>, loop_labels = vector::<string_view, allocator<string_view>>::new());
    for label in rt::values(ctx.syntax.loop_labels.begin_mut().__i, ctx.syntax.loop_labels.end_mut().__i) {
        if !eq_wrap_iter(
            find_ptr_wrap_iter_3(ctx.syntax.labels.begin_mut(), ctx.syntax.labels.end_mut(), label.p()),
            ctx.syntax.labels.end_mut(),
        ) {
            loop_labels.push_back_copy(label);
        }
    }
    let labeled = r.chance(BREAK_CONTINUE_LABEL_CHANCE.p().call());
    let s: Ptr<Statement> = if ctx.syntax.in_loop && r.coin() {
        continue_(t, if labeled && !loop_labels.empty() { *r.pick_mut(loop_labels.p()) } else { string_view::new() })
            .cast()
    } else {
        break_(
            t,
            if labeled && !ctx.syntax.labels.empty() { *r.pick_mut(ctx.syntax.labels.p()) } else { string_view::new() },
        )
        .cast()
    };
    push(
        out,
        if_(
            t,
            cg.condition(0),
            block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[s]))).0)).cast(),
            Ptr::null(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_break_continue_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_break_continue(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- JIT
// ------------------------------------------------------------------------

/// Picks a function to compile: a visible function variable, or a fresh one.
/// `*is_generator` tells if the function is a fresh generator function.
pub unsafe fn function_for_jit(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_generator: Ptr<bool>,
) -> Ptr<Identifier> {
    if !is_generator.is_null() {
        *is_generator.m() = false;
    }
    let f = cg.variable(js_type::FUNCTION);
    if !f.is_null() {
        return f;
    }
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        decl = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if !gen_function_decl(ctx, cg, decl.p()) {
        return Ptr::null();
    }
    out.insert_copy_with_last(__wrap_iter::from_ptr(out.end_mut()), decl.begin_mut(), decl.end_mut());
    if !is_generator.is_null() {
        *is_generator.m() =
            rt::base_after!((*(*decl.front_mut())).cast_mut::<FunctionDeclaration>(), Statement, FunctionData)
                .is_generator;
    }
    // The declaration registered the name as the newest visible function.
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if v.type_ == js_type::FUNCTION {
            return id(t(ctx), v.name);
        }
    }
    Ptr::null()
}

pub static JIT_OPTIMIZE_MAX_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_max_warmup_calls() {
    JIT_OPTIMIZE_MAX_WARMUP_CALLS.p().construct(
        string_view::of(c"generators.JitOptimize.max_warmup_calls"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most calls between %PrepareFunctionForOptimization and the optimization request"),
    );
}

pub static JIT_OPTIMIZE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_turbofan_chance() {
    JIT_OPTIMIZE_TURBOFAN_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub static JIT_OPTIMIZE_EXTRA_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_extra_call_chance() {
    JIT_OPTIMIZE_EXTRA_CALL_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.extra_call_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of a second call of the optimized function"),
    );
}

pub static JIT_OPTIMIZE_DEOPT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_deopt_chance() {
    JIT_OPTIMIZE_DEOPT_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.deopt_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of a %DeoptimizeFunction followed by another call"),
    );
}

pub static JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_constant_caller_chance() {
    JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE.p().construct(string_view::of(c"generators.JitOptimize.constant_caller_chance"), 0.2, 0.0, 1.0, string_view::of(c"probability that the optimized function is a new caller passing literal arguments to the warmed-up function"));
}

pub static JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_outline_callee_chance() {
    JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p().construct(string_view::of(c"generators.JitOptimize.outline_callee_chance"), 0.25, 0.0, 1.0, string_view::of(c"probability that the optimized function is a new caller and the callee gets %NeverOptimizeFunction or %DisableEagerInlining"));
}

pub static JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_never_optimize_callee_chance() {
    JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.never_optimize_callee_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that an outlined callee gets %NeverOptimizeFunction rather than %DisableEagerInlining",
        ),
    );
}

pub static JIT_OPTIMIZE_CALLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_caller_max_statements() {
    JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.JitOptimize.caller_max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the caller of an outlined callee"),
    );
}

pub static JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_caller_post_call_chance() {
    JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.caller_post_call_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a generated caller runs statements after the inner call before returning"),
    );
}

pub static JIT_OPTIMIZE_PREPARE_HELPER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_prepare_helper_chance() {
    JIT_OPTIMIZE_PREPARE_HELPER_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.prepare_helper_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that another visible function is prepared for inlining before the warm-up calls"),
    );
}

pub static JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_array_warmup_chance() {
    JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE.p().construct(string_view::of(c"generators.JitOptimize.array_warmup_chance"), 0.2, 0.0, 1.0, string_view::of(c"probability that each warm-up call passes a new array literal first, so that the calls see arrays of different elements kinds"));
}

pub static JIT_OPTIMIZE_MAX_ARGUMENT_LISTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_max_argument_lists() {
    JIT_OPTIMIZE_MAX_ARGUMENT_LISTS.p().construct(
        string_view::of(c"generators.JitOptimize.max_argument_lists"),
        2.0,
        1.0,
        8.0,
        string_view::of(c"most different argument lists among the calls of the function to optimize"),
    );
}

pub static JIT_OPTIMIZE_WARMUP_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_warmup_reuse_chance() {
    JIT_OPTIMIZE_WARMUP_REUSE_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.warmup_reuse_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a warm-up call after the first one reuses an earlier argument list"),
    );
}

pub static JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_optimized_reuse_chance() {
    JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE.p().construct(
        string_view::of(c"generators.JitOptimize.optimized_reuse_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a call of the optimized function reuses an earlier argument list"),
    );
}

pub static JIT_OPTIMIZE_OTHER_TYPES_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_other_types_chance() {
    JIT_OPTIMIZE_OTHER_TYPES_CHANCE.p().construct(string_view::of(c"generators.JitOptimize.other_types_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability that the first call of the optimized function passes arguments of other types than the warm-up, to force a deoptimization"));
}

pub unsafe fn gen_jit_optimize(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut is_generator = false;
    let f = function_for_jit(ctx, cg, out, is_generator.p());
    if f.is_null() {
        return false;
    }
    if !out.empty() {
        // A function that function_for_jit just declared: maybe a GC inside it.
        let decl = (*out.back_mut()).as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>();
        if !decl.is_null()
            && !rt::base_after!(decl, Statement, FunctionData).name.is_null()
            && eq(rt::base_after!(decl, Statement, FunctionData).name.name, f.name)
            && !rt::base_after!(decl, Statement, FunctionData).body.is_null()
        {
            maybe_insert_gc_native(ctx, cg, rt::base_after!(decl, Statement, FunctionData).body.body.p());
        }
    }
    let name = f.name;
    let mut target_name = name;
    let constant_caller = r.chance(JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE.p().call());
    let outline_callee = r.chance(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p().call());
    let wrapped_caller = constant_caller || outline_callee;
    if wrapped_caller {
        target_name = ctx.builder.fresh_name(string_view::of(c"caller"));
        rt::object!(GenContext, caller_ctx = ctx.nested(true, false, false, false));
        let caller_cg = CodeGen::new(caller_ctx);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            caller_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let mut inner_call: Ptr<Expression> = if constant_caller {
            // Literal arguments, of the parameter types if they are known.
            rt::scoped!(vector<u8, allocator<u8>>, types = vector::<u8, allocator<u8>>::new());
            let info = ctx.builder.info_of(name);
            if !info.is_null() {
                types.assign_value_vector_2(info.parameters.p());
            }
            if types.empty() {
                types.assign_usize(1usize.wrapping_add(r.index(3)), Ptr::to(&mut js_type::UNKNOWN));
            }
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            args.reserve(types.size());
            for type_ in rt::values(types.begin_mut().__i, types.end_mut().__i) {
                args.push_back_move(cg.literal(type_));
            }
            ast_builder::call(t, id(t, name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast()
        } else {
            {
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    t_2 = caller_cg.body(
                        caller_ctx,
                        1i32.wrapping_add(
                            r.small_count(JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)
                        )
                    )
                );
                caller_body.assign_move(t_2);
            }
            caller_cg.call_with_arguments(id(t, name).cast(), 3).cast()
        };
        if is_generator {
            // Without next(), the body of the generator does not run.
            inner_call = call_method(
                t,
                inner_call,
                string_view::of(c"next"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast();
        }
        if r.chance(JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE.p().call()) {
            let res = ctx.builder.fresh_name(string_view::of(c"r"));
            caller_body.push_back_move(let_(t, res, inner_call).cast());
            caller_ctx.declare(res, js_type::UNKNOWN, false);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                post_body = caller_cg.body(
                    caller_ctx,
                    1i32.wrapping_add(
                        r.small_count(JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)
                    )
                )
            );
            for stmt in rt::values(post_body.begin_mut().__i, post_body.end_mut().__i) {
                caller_body.push_back_copy(stmt);
            }
            caller_body.push_back_move(return_(t, id(t, res).cast()).cast());
        } else {
            caller_body.push_back_move(return_(t, inner_call).cast());
        }
        maybe_insert_gc_native(ctx, cg, caller_body.p());
        push(
            out,
            function_decl(
                t,
                target_name,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(caller_body.p())).0),
                false,
                false,
            )
            .cast(),
        );
        ctx.declare(target_name, js_type::FUNCTION, false);
        if outline_callee {
            // Mark the callee so that the optimized caller emits a non-inlined or
            // non-eagerly-inlined call.
            if r.chance(JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE.p().call()) {
                push(
                    out,
                    cg.stmt(
                        native(
                            t,
                            string_view::of(c"NeverOptimizeFunction"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    id(t, name).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
            } else {
                push(
                    out,
                    cg.stmt(
                        native(
                            t,
                            string_view::of(c"PrepareFunctionForOptimization"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    id(t, name).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
                push(
                    out,
                    cg.stmt(
                        native(
                            t,
                            string_view::of(c"DisableEagerInlining"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    id(t, name).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
            }
        } else {
            // The callee gets feedback too, so that the caller can inline it.
            push(
                out,
                cg.stmt(
                    native(
                        t,
                        string_view::of(c"PrepareFunctionForOptimization"),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, name).cast()])))
                                .0,
                        ),
                    )
                    .cast(),
                ),
            );
        }
    } else if r.chance(JIT_OPTIMIZE_PREPARE_HELPER_CHANCE.p().call()) {
        rt::scoped!(vector<string_view, allocator<string_view>>, helpers = vector::<string_view, allocator<string_view>>::new());
        for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
            if v.type_ == js_type::FUNCTION && !eq(v.name, name) {
                helpers.push_back_copy(v.name);
            }
        }
        if !helpers.empty() {
            let helper = *helpers.index_mut(r.index(helpers.size()));
            push(
                out,
                cg.stmt(
                    native(
                        t,
                        string_view::of(c"PrepareFunctionForOptimization"),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                id(t, helper).cast()
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                ),
            );
            if r.chance(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p().call()) {
                push(
                    out,
                    cg.stmt(
                        native(
                            t,
                            string_view::of(c"DisableEagerInlining"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    id(t, helper).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
            }
        }
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, target_name).cast()])))
                        .0,
                ),
            )
            .cast(),
        ),
    );
    let array_warmup = r.chance(JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE.p().call());
    // A call of the function to optimize. A call of a generator function also
    // runs the body up to the first yield. The calls share at most a few
    // argument lists, with the reuse probabilities of Fuzzilli's
    // chooseArgumentLists() (V8CommonProfile.swift:155-194). The optimized
    // code then sees the types of the warm-up. Sometimes only the optimized
    // call gets arguments of other types, to force a deoptimization. A new
    // list has the arguments of call_with_arguments().
    rt::object!(
        lists = ArgumentLists::construct(
            cg,
            Ptr::to(
                &mut rt::scoped::<functional::function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>>>(
                    rt::function!(move |ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>| {
                        *ret.m() = vector::new_copy(cg.call_with_arguments(id(t, name).cast(), 3).arguments.p());
                    })
                )
                .0
            ),
            JIT_OPTIMIZE_MAX_ARGUMENT_LISTS.p().as_int()
        )
    );
    let other_types = r.chance(JIT_OPTIMIZE_OTHER_TYPES_CHANCE.p().call());
    let call_target = {
        let target_name = target_name.p();
        let is_generator = is_generator.p();
        move |warmup: bool, call_idx: i32| -> Ptr<Statement> {
            if wrapped_caller {
                return cg.stmt(
                    ast_builder::call(
                        t,
                        id(t, *target_name).cast(),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                );
            }
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            if warmup {
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    t_2 = lists.next(if call_idx == 0 { 1.0 } else { JIT_OPTIMIZE_WARMUP_REUSE_CHANCE.p().call() })
                );
                args.assign_move(t_2);
            } else if call_idx == 0 && other_types {
                rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = lists.other_types());
                args.assign_move(t_2);
            }
            if !warmup && args.empty() {
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    t_2 = lists.next(JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE.p().call())
                );
                args.assign_move(t_2);
            }
            let call = ast_builder::call(t, id(t, name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0));
            if warmup && array_warmup {
                call.arguments
                    .insert(__wrap_iter::from_ptr(call.arguments.begin_mut()), Ptr::to(&mut cg.array_literal(1)));
            }
            if *is_generator {
                return cg.stmt(
                    call_method(
                        t,
                        call.cast(),
                        string_view::of(c"next"),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                );
            }
            cg.stmt(call.cast())
        }
    };
    let warmup: i32 = 1i32.wrapping_add(r.small_count(JIT_OPTIMIZE_MAX_WARMUP_CALLS.p().as_int().wrapping_sub(1), 0.5));
    for i in 0..warmup {
        push(out, call_target(true, i));
    }
    let tier: Ptr<i8> = if r.chance(JIT_OPTIMIZE_TURBOFAN_CHANCE.p().call()) {
        c"OptimizeFunctionOnNextCall".p()
    } else {
        c"OptimizeMaglevOnNextCall".p()
    };
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::from_value(tier),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, target_name).cast()])))
                        .0,
                ),
            )
            .cast(),
        ),
    );
    push(out, call_target(false, 0));
    if r.chance(JIT_OPTIMIZE_EXTRA_CALL_CHANCE.p().call()) {
        push(out, call_target(false, 1));
    }
    if r.chance(JIT_OPTIMIZE_DEOPT_CHANCE.p().call()) {
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::of(c"DeoptimizeFunction"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            id(t, target_name).cast()
                        ])))
                        .0,
                    ),
                )
                .cast(),
            ),
        );
        push(out, call_target(false, 2));
    }
    true
}

pub unsafe fn gen_jit_optimize_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_jit_optimize(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_jit_baseline(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let f = function_for_jit(ctx, cg, out, Ptr::null());
    if f.is_null() {
        return false;
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"CompileBaseline"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[f.cast()]))).0),
            )
            .cast(),
        ),
    );
    push(out, cg.stmt(cg.call_with_arguments(id(t, f.name).cast(), 3).cast()));
    true
}

pub unsafe fn gen_jit_baseline_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_jit_baseline(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static DEOPT_DEOPTIMIZE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_deopt_deoptimize_function_chance() {
    DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p().construct(
        string_view::of(c"generators.Deopt.deoptimize_function_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of %DeoptimizeFunction(f) rather than %NeverOptimizeFunction(f)"),
    );
}

pub unsafe fn gen_deopt(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.coin() {
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::of(c"DeoptimizeNow"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast(),
            ),
        );
        return true;
    }
    let f = cg.variable(js_type::FUNCTION);
    if f.is_null() {
        return false;
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                if r.chance(DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p().call()) {
                    string_view::of(c"DeoptimizeFunction")
                } else {
                    string_view::of(c"NeverOptimizeFunction")
                },
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[f.cast()]))).0),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_deopt_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_deopt(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static OSR_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_max_statements() {
    OSR_LOOP_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.OsrLoop.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the OSR loop body"),
    );
}

pub static OSR_LOOP_MIN_TRIGGER_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_min_trigger_iteration() {
    OSR_LOOP_MIN_TRIGGER_ITERATION.p().construct(
        string_view::of(c"generators.OsrLoop.min_trigger_iteration"),
        1.0,
        0.0,
        256.0,
        string_view::of(c"earliest loop iteration at which %OptimizeOsr/%BaselineOsr is requested"),
    );
}

pub static OSR_LOOP_MAX_TRIGGER_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_max_trigger_iteration() {
    OSR_LOOP_MAX_TRIGGER_ITERATION.p().construct(
        string_view::of(c"generators.OsrLoop.max_trigger_iteration"),
        5e01,
        1.0,
        256.0,
        string_view::of(c"latest loop iteration at which %OptimizeOsr/%BaselineOsr is requested"),
    );
}

pub static OSR_LOOP_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_function_chance() {
    OSR_LOOP_FUNCTION_CHANCE.p().construct(
        string_view::of(c"generators.OsrLoop.function_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability that the loop is in a new function that gets %PrepareFunctionForOptimization before its call",
        ),
    );
}

pub unsafe fn gen_osr_loop(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    // The loop runs here, or in a new function that gets
    // %PrepareFunctionForOptimization before its call. Then the OSR request
    // finds a function with feedback.
    let in_function = r.chance(OSR_LOOP_FUNCTION_CHANCE.p().call());
    rt::object!(GenContext, function_ctx = ctx.nested(true, false, false, false));
    let at: Ptr<GenContext> = if in_function { function_ctx } else { ctx };
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    rt::object!(GenContext, inner = at.inner(true, false));
    inner.declare(counter, js_type::NUMBER, false);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = icg
            .body(inner, 1i32.wrapping_add(r.small_count(OSR_LOOP_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    let osr = icg.stmt(
        native(
            t,
            if r.coin() { string_view::of(c"OptimizeOsr") } else { string_view::of(c"BaselineOsr") },
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast(),
    );
    body.insert(
        __wrap_iter::from_ptr(body.begin_mut()),
        Ptr::to(
            &mut if_(
                t,
                binary(
                    t,
                    BinaryOp::StrictEq,
                    id(t, counter).cast(),
                    num(
                        t,
                        r.range(
                            OSR_LOOP_MIN_TRIGGER_ITERATION.p().as_int() as isize,
                            OSR_LOOP_MAX_TRIGGER_ITERATION.p().as_int() as isize,
                        ) as f64,
                    )
                    .cast(),
                )
                .cast(),
                block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[osr]))).0))
                    .cast(),
                Ptr::null(),
            )
            .cast(),
        ),
    );
    let loop_ = counted_loop(
        t,
        counter,
        num(t, r.pick_initializer_list(initializer_list::<f64>::of(&[5.0, 7.0, 10.0, 20.0, 100.0]))).cast(),
        block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast(),
    )
    .cast::<Statement>();
    if !in_function {
        push(out, loop_);
        return true;
    }
    let name = ctx.builder.fresh_name(string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            name,
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[loop_]))).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(name, js_type::FUNCTION, false);
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, name).cast()]))).0),
            )
            .cast(),
        ),
    );
    push(
        out,
        cg.stmt(
            call(
                t,
                id(t, name).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_osr_loop_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_osr_loop(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static JIT_TRICKY_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_iterations() {
    JIT_TRICKY_ITERATIONS.p().construct(
        string_view::of(c"generators.JitTricky.iterations"),
        5e01,
        1e01,
        1e03,
        string_view::of(c"iterations of each loop that calls the function"),
    );
}

pub static JIT_TRICKY_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_params() {
    JIT_TRICKY_MAX_PARAMS.p().construct(
        string_view::of(c"generators.JitTricky.max_params"),
        2.0,
        0.0,
        8.0,
        string_view::of(c"most parameters after the iteration count"),
    );
}

pub static JIT_TRICKY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_statements() {
    JIT_TRICKY_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.JitTricky.max_statements"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"most statements in each part of the function body and in a gated block"),
    );
}

pub static JIT_TRICKY_ONE_ITERATION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_one_iteration_chance() {
    JIT_TRICKY_ONE_ITERATION_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.one_iteration_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that gated code runs in one iteration (i === k) rather than in every m-th iteration",
        ),
    );
}

pub static JIT_TRICKY_LATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_late_chance() {
    JIT_TRICKY_LATE_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.late_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the one iteration is among the last ones"),
    );
}

pub static JIT_TRICKY_LATE_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_late_iterations() {
    JIT_TRICKY_LATE_ITERATIONS.p().construct(
        string_view::of(c"generators.JitTricky.late_iterations"),
        5.0,
        1.0,
        1e03,
        string_view::of(c"number of last iterations that a late gate picks from"),
    );
}

pub static JIT_TRICKY_MAX_MODULUS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_modulus() {
    JIT_TRICKY_MAX_MODULUS.p().construct(
        string_view::of(c"generators.JitTricky.max_modulus"),
        25.0,
        2.0,
        1e03,
        string_view::of(c"largest m of a gate that runs in every m-th iteration"),
    );
}

pub static JIT_TRICKY_CALLER_GATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_caller_gate_chance() {
    JIT_TRICKY_CALLER_GATE_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.caller_gate_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a calling loop runs gated code too"),
    );
}

pub static JIT_TRICKY_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_optimize_chance() {
    JIT_TRICKY_OPTIMIZE_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.optimize_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of an optimization request in the calling loop"),
    );
}

pub static JIT_TRICKY_MAX_OPTIMIZE_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_optimize_iteration() {
    JIT_TRICKY_MAX_OPTIMIZE_ITERATION.p().construct(
        string_view::of(c"generators.JitTricky.max_optimize_iteration"),
        25.0,
        0.0,
        1e03,
        string_view::of(c"latest iteration of the optimization request"),
    );
}

pub static JIT_TRICKY_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_turbofan_chance() {
    JIT_TRICKY_TURBOFAN_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub static JIT_TRICKY_REPEAT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_repeat_chance() {
    JIT_TRICKY_REPEAT_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.repeat_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(
            c"probability that the calling loop runs more than once, so that a deoptimized function is optimized again",
        ),
    );
}

pub static JIT_TRICKY_MAX_ROUNDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_rounds() {
    JIT_TRICKY_MAX_ROUNDS.p().construct(
        string_view::of(c"generators.JitTricky.max_rounds"),
        2.0,
        2.0,
        8.0,
        string_view::of(c"most runs of a repeated calling loop"),
    );
}

pub static JIT_TRICKY_FINAL_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_final_loop_chance() {
    JIT_TRICKY_FINAL_LOOP_CHANCE.p().construct(
        string_view::of(c"generators.JitTricky.final_loop_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of a last calling loop with other arguments"),
    );
}

pub static JIT_TRICKY_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_guard_chance() {
    JIT_TRICKY_GUARD_CHANCE.p().construct(string_view::of(c"generators.JitTricky.guard_chance"), 0.8, 0.0, 1.0, string_view::of(c"probability that the call in a calling loop is in a try block whose handler ends the loop, so that an exception does not end the program"));
}

/// Fuzzilli's JITTrickyFunction template. A function gets the iteration count
/// of a calling loop as its first parameter, and it runs some code only in
/// some iterations. The function gets feedback without that code, and the
/// loop requests its optimization. Then the gated code runs in optimized code.
/// A repeated loop can optimize the function again after a deopt.
pub unsafe fn gen_jit_tricky(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let iterations = JIT_TRICKY_ITERATIONS.p().as_int();
    let max_statements = JIT_TRICKY_MAX_STATEMENTS.p().as_int();
    let statements = move || 1i32.wrapping_add(r.small_count(max_statements.wrapping_sub(1), 0.5));
    // `if (gate) { ... }`: code that runs in one iteration of `counter`
    // (often a late one) or in every m-th iteration.
    let gated = {
        let iterations = iterations.p();
        move |at: Ptr<GenContext>, counter: string_view| -> Ptr<Statement> {
            let test: Ptr<Expression> = if r.chance(JIT_TRICKY_ONE_ITERATION_CHANCE.p().call()) {
                let late = JIT_TRICKY_LATE_ITERATIONS.p().as_int().min(*iterations);
                let k: isize = if r.chance(JIT_TRICKY_LATE_CHANCE.p().call()) {
                    r.range((*iterations).wrapping_sub(late) as isize, (*iterations).wrapping_sub(1) as isize)
                } else {
                    r.range(0, (*iterations).wrapping_sub(1) as isize)
                };
                binary(t, BinaryOp::StrictEq, id(t, counter).cast(), num(t, k as f64).cast()).cast()
            } else {
                let m = r.range(2, JIT_TRICKY_MAX_MODULUS.p().as_int() as isize);
                binary(
                    t,
                    BinaryOp::StrictEq,
                    binary(t, BinaryOp::Mod, id(t, counter).cast(), num(t, m as f64).cast()).cast(),
                    num(t, 0.0).cast(),
                )
                .cast()
            };
            rt::object!(GenContext, block = at.inner(false, false));
            let bcg = CodeGen::new(block);
            rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, t_2 = bcg.body(block, statements()));
            if_(t, test, ast_builder::block(t, t_2).cast(), Ptr::null()).cast()
        }
    };
    // The function: its parameters are the iteration count and the generated
    // parameters. Its body has generated code, a gated block, more generated
    // code and a return.
    let name = ctx.builder.fresh_name(string_view::of(c"f"));
    rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    nested.declare(counter, js_type::NUMBER, false);
    let params_count = r.range(0, JIT_TRICKY_MAX_PARAMS.p().as_int() as isize) as i32;
    rt::scoped!(vector<u8, allocator<u8>>, param_types = vector::<u8, allocator<u8>>::new());
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = cg.parameters(nested, params_count, string_view::of(c"a"), Ptr::null(), param_types.p())
    );
    params.insert(__wrap_iter::from_ptr(params.begin_mut()), Ptr::to(&mut id(t, counter).cast()));
    let inner = CodeGen::new(nested);
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, body = inner.body(nested, statements()));
    body.push_back_move(gated(nested, counter));
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, rest = inner.body(nested, statements()));
    body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), rest.begin_mut(), rest.end_mut());
    body.push_back_move(return_(t, inner.value(js_type::UNKNOWN, 1)).cast());
    let fn_ = function_decl(
        t,
        name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        false,
    );
    fn_.base_function_data.params.assign_move(params);
    push(out, fn_.cast());
    ctx.declare(name, js_type::FUNCTION, false);
    // The signature: the iteration count, then the generated parameters.
    let signature = ctx.builder.record_info(name).parameters.p();
    signature.assign_initializer_list_initializer_list_3(initializer_list::of(&[js_type::NUMBER]));
    signature.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
        __wrap_iter::from_ptr(signature.end_mut()),
        param_types.begin_mut(),
        param_types.end_mut(),
    );
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, name).cast()]))).0),
            )
            .cast(),
        ),
    );
    // A calling loop over the iteration count j. Its body has an optional
    // gated block, the call f(j, ...) and an optional optimization request in
    // iteration k.
    let param_types = param_types.p();
    let iterations = iterations.p();
    let calling_loop = move |optimize: bool| -> Ptr<Statement> {
        let loop_counter = ctx.builder.fresh_name(string_view::of(c"i"));
        rt::object!(GenContext, loop_ = ctx.inner(true, false));
        loop_.declare(loop_counter, js_type::NUMBER, false);
        let lcg = CodeGen::new(loop_);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            loop_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        if r.chance(JIT_TRICKY_CALLER_GATE_CHANCE.p().call()) {
            loop_body.push_back_move(gated(loop_, loop_counter));
        }
        // Arguments of the parameter types: the same types in each iteration.
        let call: Ptr<CallExpression> = {
            let a = id(t, name).cast::<Expression>();
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = lcg.arguments_for(param_types));
            ast_builder::call(t, a, t_2)
        };
        call.arguments
            .insert(__wrap_iter::from_ptr(call.arguments.begin_mut()), Ptr::to(&mut id(t, loop_counter).cast()));
        if r.chance(JIT_TRICKY_GUARD_CHANCE.p().call()) {
            // A function that throws once usually throws in each iteration, so
            // the handler ends the loop.
            loop_body.push_back_move(
                try_(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[lcg.stmt(call.cast())])))
                            .0,
                    ),
                    ctx.builder.fresh_name(string_view::of(c"e")),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[break_(
                            t,
                            string_view::new(),
                        )
                        .cast()])))
                        .0,
                    ),
                    Ptr::null(),
                )
                .cast(),
            );
        } else {
            loop_body.push_back_move(lcg.stmt(call.cast()));
        }
        if optimize {
            let at =
                r.range(0, JIT_TRICKY_MAX_OPTIMIZE_ITERATION.p().as_int().min((*iterations).wrapping_sub(1)) as isize);
            let tier: Ptr<i8> = if r.chance(JIT_TRICKY_TURBOFAN_CHANCE.p().call()) {
                c"OptimizeFunctionOnNextCall".p()
            } else {
                c"OptimizeMaglevOnNextCall".p()
            };
            loop_body.push_back_move(
                if_(
                    t,
                    binary(t, BinaryOp::StrictEq, id(t, loop_counter).cast(), num(t, at as f64).cast()).cast(),
                    ast_builder::block(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[lcg.stmt(
                                native(
                                    t,
                                    string_view::from_value(tier),
                                    Ptr::to(
                                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(
                                            t, name,
                                        )
                                        .cast()])))
                                        .0,
                                    ),
                                )
                                .cast(),
                            )])))
                            .0,
                        ),
                    )
                    .cast(),
                    Ptr::null(),
                )
                .cast(),
            );
        }
        counted_loop(
            t,
            loop_counter,
            num(t, *iterations as f64).cast(),
            ast_builder::block(t, Ptr::to(&mut rt::scoped(vector::new_move(loop_body.p())).0)).cast(),
        )
        .cast()
    };
    let mut loop_: Ptr<Statement> = calling_loop(r.chance(JIT_TRICKY_OPTIMIZE_CHANCE.p().call()));
    if r.chance(JIT_TRICKY_REPEAT_CHANCE.p().call()) {
        let rounds = r.range(2, JIT_TRICKY_MAX_ROUNDS.p().as_int() as isize) as i32;
        loop_ = counted_loop(
            t,
            ctx.builder.fresh_name(string_view::of(c"i")),
            num(t, rounds as f64).cast(),
            ast_builder::block(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[loop_]))).0),
            )
            .cast(),
        )
        .cast();
    }
    push(out, loop_);
    // A last loop passes other arguments to the optimized function.
    if r.chance(JIT_TRICKY_FINAL_LOOP_CHANCE.p().call()) {
        push(out, calling_loop(false));
    }
    true
}

pub unsafe fn gen_jit_tricky_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_jit_tricky(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static LAZY_DEOPT_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_params() {
    LAZY_DEOPT_MAX_PARAMS.p().construct(
        string_view::of(c"generators.LazyDeopt.max_params"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most parameters after the first parameter of the function"),
    );
}

pub static LAZY_DEOPT_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_statements() {
    LAZY_DEOPT_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.LazyDeopt.max_statements"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"most statements before and after the deoptimization point"),
    );
}

pub static LAZY_DEOPT_TRIGGER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_trigger_max_statements() {
    LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.LazyDeopt.trigger_max_statements"),
        2.0,
        0.0,
        32.0,
        string_view::of(c"most statements in the callback or coercion hook"),
    );
}

pub static LAZY_DEOPT_MAX_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_warmup_calls() {
    LAZY_DEOPT_MAX_WARMUP_CALLS.p().construct(
        string_view::of(c"generators.LazyDeopt.max_warmup_calls"),
        4.0,
        1.0,
        32.0,
        string_view::of(c"most warm-up calls before the optimization request"),
    );
}

pub static LAZY_DEOPT_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_depth() {
    LAZY_DEOPT_MAX_DEPTH.p().construct(
        string_view::of(c"generators.LazyDeopt.max_depth"),
        5.0,
        2.0,
        32.0,
        string_view::of(c"largest depth of the bounded recursion"),
    );
}

pub static LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_deoptimize_function_chance() {
    LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.deoptimize_function_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %DeoptimizeFunction rather than %DeoptimizeNow"),
    );
}

pub static LAZY_DEOPT_GATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_gate_chance() {
    LAZY_DEOPT_GATE_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.gate_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a counter gates the deoptimization until the optimized call"),
    );
}

pub static LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_outline_trigger_chance() {
    LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.outline_trigger_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the callback gets %NeverOptimizeFunction or %DisableEagerInlining"),
    );
}

pub static LAZY_DEOPT_ARRAY_CALLBACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_array_callback_chance() {
    LAZY_DEOPT_ARRAY_CALLBACK_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.array_callback_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an array method calls the callback"),
    );
}

pub static LAZY_DEOPT_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_turbofan_chance() {
    LAZY_DEOPT_TURBOFAN_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub static LAZY_DEOPT_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_guard_chance() {
    LAZY_DEOPT_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.guard_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a top-level call is in a try statement"),
    );
}

pub static LAZY_DEOPT_EXTRA_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_extra_call_chance() {
    LAZY_DEOPT_EXTRA_CALL_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.extra_call_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of one more call after the deoptimization"),
    );
}

pub static LAZY_DEOPT_MAX_ARGUMENT_LISTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_argument_lists() {
    LAZY_DEOPT_MAX_ARGUMENT_LISTS.p().construct(
        string_view::of(c"generators.LazyDeopt.max_argument_lists"),
        2.0,
        1.0,
        8.0,
        string_view::of(c"most different lists of the arguments after the first one among the calls of the function"),
    );
}

pub static LAZY_DEOPT_WARMUP_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_warmup_reuse_chance() {
    LAZY_DEOPT_WARMUP_REUSE_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.warmup_reuse_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a warm-up call after the first one reuses an earlier argument list"),
    );
}

pub static LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_optimized_reuse_chance() {
    LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE.p().construct(
        string_view::of(c"generators.LazyDeopt.optimized_reuse_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a call of the optimized function reuses an earlier argument list"),
    );
}

/// Fuzzilli's IndirectLazyDeoptFuzzer and RecursiveLazyDeoptFuzzer templates.
/// An optimized function is on the call stack when a callback, a coercion
/// hook or a bounded recursive call requests a deoptimization. The function
/// then continues in the interpreter after the call or coercion.
pub unsafe fn gen_lazy_deopt(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let fn_name = ctx.builder.fresh_name(string_view::of(c"f"));
    let warmup: i32 = 1i32.wrapping_add(r.small_count(LAZY_DEOPT_MAX_WARMUP_CALLS.p().as_int().wrapping_sub(1), 0.5));
    let max_statements = LAZY_DEOPT_MAX_STATEMENTS.p().as_int();
    let statements = move || 1i32.wrapping_add(r.small_count(max_statements.wrapping_sub(1), 0.5));
    let deopt_stmt = move || -> Ptr<Statement> {
        if r.chance(LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p().call()) {
            return expr_stmt(
                t,
                native(
                    t,
                    string_view::of(c"DeoptimizeFunction"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()])))
                            .0,
                    ),
                )
                .cast(),
            )
            .cast();
        }
        expr_stmt(
            t,
            native(
                t,
                string_view::of(c"DeoptimizeNow"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
        )
        .cast()
    };
    let mode = GenLazyDeoptMode::from_raw(r.index(3) as u32);
    let gated = r.chance(LAZY_DEOPT_GATE_CHANCE.p().call());
    let mut counter = string_view::new();
    if matches!(mode, GenLazyDeoptMode::Recursive) || gated {
        counter = ctx.builder.fresh_name(string_view::of(c"c"));
        push(out, let_(t, counter, num(t, 0.0).cast()).cast());
        // Mark the counter constant so that generated statements do not change it.
        ctx.declare(counter, js_type::NUMBER, true);
    }
    let gated_deopt = {
        let counter = counter.p();
        move || -> Ptr<Statement> {
            let d: Ptr<Statement> = deopt_stmt();
            if !gated {
                return d;
            }
            let inc = update(t, UpdateOp::Increment, true, id(t, *counter).cast()).cast::<Expression>();
            let test = binary(t, BinaryOp::GreaterThanEq, inc, num(t, warmup.wrapping_add(1) as f64).cast())
                .cast::<Expression>();
            if_(
                t,
                test,
                block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[d]))).0)).cast(),
                Ptr::null(),
            )
            .cast()
        }
    };
    let mut trig_name = string_view::new();
    let mut trig_params_count: i32 = 0;
    let mut obj_name = string_view::new();
    let mut string_coercion = false;
    let mut max_depth: isize = 0;
    if matches!(mode, GenLazyDeoptMode::Callback) {
        // A callback function that requests a deoptimization of the outer frame.
        trig_name = ctx.builder.fresh_name(string_view::of(c"trig"));
        rt::object!(GenContext, trig_ctx = ctx.nested(true, false, false, false));
        trig_params_count = r.range(0, LAZY_DEOPT_MAX_PARAMS.p().as_int() as isize) as i32;
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            trig_params = cg.parameters(trig_ctx, trig_params_count, string_view::of(c"a"), Ptr::null(), Ptr::null())
        );
        let trig_cg = CodeGen::new(trig_ctx);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            trig_body = trig_cg.body(trig_ctx, r.small_count(LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p().as_int(), 0.5))
        );
        trig_body.push_back_move(gated_deopt());
        trig_body.push_back_move(return_(t, trig_cg.value(js_type::UNKNOWN, 1)).cast());
        let trig_fn = function_decl(
            t,
            trig_name,
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(trig_body)).0),
            false,
            false,
        );
        trig_fn.base_function_data.params.assign_move(trig_params);
        push(out, trig_fn.cast());
        ctx.declare(trig_name, js_type::FUNCTION, false);
        if r.chance(LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE.p().call()) {
            push(
                out,
                cg.stmt(
                    native(
                        t,
                        if r.coin() {
                            string_view::of(c"NeverOptimizeFunction")
                        } else {
                            string_view::of(c"DisableEagerInlining")
                        },
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                id(t, trig_name).cast()
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                ),
            );
        } else {
            push(
                out,
                cg.stmt(
                    native(
                        t,
                        string_view::of(c"PrepareFunctionForOptimization"),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                id(t, trig_name).cast()
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                ),
            );
        }
    } else if matches!(mode, GenLazyDeoptMode::Coercion) {
        // An object whose coercion method requests a deoptimization of the caller.
        obj_name = ctx.builder.fresh_name(string_view::of(c"o"));
        push(out, let_(t, obj_name, cg.object_literal(1)).cast());
        ctx.declare(obj_name, js_type::OBJECT, false);
        rt::object!(GenContext, hook_ctx = ctx.nested(true, false, false, false));
        let hook_cg = CodeGen::new(hook_ctx);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            hook_body = hook_cg.body(hook_ctx, r.small_count(LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p().as_int(), 0.5))
        );
        hook_body.push_back_move(gated_deopt());
        let hook_kind = r.index(3);
        string_coercion = hook_kind == 1;
        // Return a primitive value so that the conversion succeeds.
        hook_body.push_back_move(return_(t, if string_coercion { hook_cg.string() } else { hook_cg.number() }).cast());
        let target: Ptr<Expression> = if hook_kind == 0 {
            member(t, id(t, obj_name).cast(), string_view::of(c"valueOf")).cast()
        } else if hook_kind == 1 {
            member(t, id(t, obj_name).cast(), string_view::of(c"toString")).cast()
        } else {
            index(
                t,
                id(t, obj_name).cast(),
                member(t, id(t, string_view::of(c"Symbol")).cast(), string_view::of(c"toPrimitive")).cast(),
            )
            .cast()
        };
        push(
            out,
            cg.stmt(
                assign(
                    t,
                    target,
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(hook_body)).0),
                        false,
                        false,
                    )
                    .cast(),
                    AssignOp::Assign,
                )
                .cast(),
            ),
        );
    } else {
        max_depth = r.range(2, LAZY_DEOPT_MAX_DEPTH.p().as_int() as isize);
    }
    // The target function: code before the trigger, the trigger, code after
    // the trigger, and a return.
    rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
    let mut first_param = ctx.builder.fresh_name(string_view::of(c"a"));
    f_ctx.declare(
        first_param,
        if matches!(mode, GenLazyDeoptMode::Callback) { js_type::FUNCTION } else { js_type::UNKNOWN },
        false,
    );
    let extra_params = r.range(0, LAZY_DEOPT_MAX_PARAMS.p().as_int() as isize) as i32;
    rt::scoped!(vector<u8, allocator<u8>>, param_types = vector::<u8, allocator<u8>>::new());
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = cg.parameters(f_ctx, extra_params, string_view::of(c"a"), Ptr::null(), param_types.p())
    );
    params.insert(__wrap_iter::from_ptr(params.begin_mut()), Ptr::to(&mut id(t, first_param).cast()));
    let f_cg = CodeGen::new(f_ctx);
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, body = f_cg.body(f_ctx, statements()));
    if matches!(mode, GenLazyDeoptMode::Callback) {
        let callee = id(t, *if !gated || r.coin() { first_param.p() } else { trig_name.p() }).cast::<Expression>();
        let call: Ptr<Expression> = if r.chance(LAZY_DEOPT_ARRAY_CALLBACK_CHANCE.p().call()) {
            let method = r.pick_initializer_list(initializer_list::of(&[
                c"map".p(),
                c"forEach".p(),
                c"filter".p(),
                c"some".p(),
                c"every".p(),
                c"find".p(),
                c"findIndex".p(),
                c"flatMap".p(),
            ]));
            let arr = array(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        f_cg.value(js_type::UNKNOWN, 1),
                        f_cg.value(js_type::UNKNOWN, 1),
                    ])))
                    .0,
                ),
            )
            .cast::<Expression>();
            call_method(
                t,
                arr,
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[callee]))).0),
            )
            .cast()
        } else {
            f_cg.call_with_arguments(callee, trig_params_count).cast()
        };
        body.push_back_move(f_cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
    } else if matches!(mode, GenLazyDeoptMode::Coercion) {
        let operand = id(t, first_param).cast::<Expression>();
        let coerced: Ptr<Expression> = if string_coercion {
            rt::temp!(t_3, vector<string_view, allocator<string_view>>);
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            if r.coin() {
                binary(t, BinaryOp::Add, operand, f_cg.string()).cast()
            } else {
                *t_3.p().m() = vector::from_initializer_list(initializer_list::of(&[
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                ]));
                let a = t_3.live();
                *t_2.p().m() = vector::from_initializer_list(initializer_list::of(&[operand]));
                template(t, a, t_2.live()).cast()
            }
        } else {
            match r.index(3) {
                0 => binary(t, CodeGen::random_arithmetic_op(r), operand, f_cg.number()).cast(),
                1 => unary(t, UnaryOp::Plus, operand).cast(),
                _ => binary(t, BinaryOp::Eq, operand, f_cg.integer()).cast(),
            }
        };
        body.push_back_move(f_cg.declare(coerced, js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        // Recurse while counter < max_depth, then deoptimize all active frames.
        let cond =
            binary(t, BinaryOp::LessThan, id(t, counter).cast(), num(t, max_depth as f64).cast()).cast::<Expression>();
        let inc = f_cg.stmt(
            assign(
                t,
                id(t, counter).cast(),
                binary(t, BinaryOp::Add, id(t, counter).cast(), num(t, 1.0).cast()).cast(),
                AssignOp::Assign,
            )
            .cast(),
        );
        let rec_call: Ptr<CallExpression> = {
            let a = id(t, fn_name).cast::<Expression>();
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_3 = f_cg.arguments_for(param_types.p()));
            ast_builder::call(t, a, t_3)
        };
        rec_call.arguments.insert(
            __wrap_iter::from_ptr(rec_call.arguments.begin_mut()),
            Ptr::to(&mut f_cg.value(js_type::UNKNOWN, 1)),
        );
        let rec_stmt = f_cg.declare(rec_call.cast(), js_type::UNKNOWN, string_view::of(c"v"));
        if gated {
            let else_block = block(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(&[
                        deopt_stmt(),
                    ])))
                    .0,
                ),
            )
            .cast::<Statement>();
            body.push_back_move(
                if_(
                    t,
                    cond,
                    block(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[inc, rec_stmt]))).0,
                        ),
                    )
                    .cast(),
                    else_block,
                )
                .cast(),
            );
        } else {
            body.push_back_move(
                if_(
                    t,
                    cond,
                    block(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[inc, rec_stmt]))).0,
                        ),
                    )
                    .cast(),
                    Ptr::null(),
                )
                .cast(),
            );
            body.push_back_move(deopt_stmt());
        }
    }
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, after = f_cg.body(f_ctx, statements()));
    body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), after.begin_mut(), after.end_mut());
    body.push_back_move(return_(t, f_cg.value(js_type::UNKNOWN, 1)).cast());
    maybe_insert_gc_native(ctx, cg, body);
    let fn_ = function_decl(
        t,
        fn_name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        false,
    );
    fn_.base_function_data.params.assign_move(params);
    push(out, fn_.cast());
    ctx.declare(fn_name, js_type::FUNCTION, false);
    // The signature: the trigger (a callback or any value), then the
    // generated parameters.
    let signature = ctx.builder.record_info(fn_name).parameters.p();
    signature.assign_initializer_list_initializer_list_3(initializer_list::<u8>::of(&[
        if matches!(mode, GenLazyDeoptMode::Callback) { js_type::FUNCTION } else { js_type::UNKNOWN },
    ]));
    signature.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
        __wrap_iter::from_ptr(signature.end_mut()),
        param_types.begin_mut(),
        param_types.end_mut(),
    );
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
    let guard = r.chance(LAZY_DEOPT_GUARD_CHANCE.p().call());
    // The arguments after the first one share a few lists, as in JitOptimize,
    // so that the optimized code sees the types of the warm-up.
    rt::object!(
        lists = ArgumentLists::construct(
            cg,
            Ptr::to(
                &mut rt::scoped::<functional::function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>>>(
                    rt::function!({
                        let param_types = param_types.p();
                        move |ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>| {
                            cg.arguments_for(ret, param_types);
                        }
                    })
                )
                .0
            ),
            LAZY_DEOPT_MAX_ARGUMENT_LISTS.p().as_int()
        )
    );
    let mut calls: i32 = 0;
    let counter = counter.p();
    let trig_name = trig_name.p();
    let obj_name = obj_name.p();
    let string_coercion = string_coercion.p();
    let calls = calls.p();
    let emit_call = move |trigger_active: bool| {
        if matches!(mode, GenLazyDeoptMode::Recursive) {
            push(out, cg.stmt(assign(t, id(t, *counter).cast(), num(t, 0.0).cast(), AssignOp::Assign).cast()));
        }
        let first_arg: Ptr<Expression> = if matches!(mode, GenLazyDeoptMode::Callback) {
            rt::temp!(t_2, vector<string_view, allocator<string_view>>);
            if trigger_active || gated {
                id(t, *trig_name).cast()
            } else {
                *t_2.p().m() = vector::new();
                arrow_expr(t, t_2.live(), cg.integer(), false).cast()
            }
        } else if matches!(mode, GenLazyDeoptMode::Coercion) {
            if trigger_active || gated {
                id(t, *obj_name).cast()
            } else if *string_coercion {
                cg.string()
            } else {
                cg.number()
            }
        } else {
            cg.value(js_type::UNKNOWN, 1)
        };
        let reuse_chance: f64 = if *calls == 0 {
            1.0
        } else if trigger_active {
            LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE.p().call()
        } else {
            LAZY_DEOPT_WARMUP_REUSE_CHANCE.p().call()
        };
        *calls.m() = (*calls).wrapping_add(1);
        let call: Ptr<CallExpression> = {
            let a = id(t, fn_name).cast::<Expression>();
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = lists.next(reuse_chance));
            ast_builder::call(t, a, t_2)
        };
        call.arguments.insert_copy(__wrap_iter::from_ptr(call.arguments.begin_mut()), first_arg.p());
        let mut stmt = cg.stmt(call.cast());
        if guard {
            stmt = try_(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[stmt]))).0),
                ctx.builder.fresh_name(string_view::of(c"e")),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast();
        }
        push(out, stmt);
    };
    for _ in 0..warmup {
        emit_call(false);
    }
    let tier: Ptr<i8> = if r.chance(LAZY_DEOPT_TURBOFAN_CHANCE.p().call()) {
        c"OptimizeFunctionOnNextCall".p()
    } else {
        c"OptimizeMaglevOnNextCall".p()
    };
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::from_value(tier),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()]))).0,
                ),
            )
            .cast(),
        ),
    );
    emit_call(true);
    if r.chance(LAZY_DEOPT_EXTRA_CALL_CHANCE.p().call()) {
        emit_call(true);
    }
    true
}

pub unsafe fn gen_lazy_deopt_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_lazy_deopt(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

impl GenLazyDeoptMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Recursive as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GenLazyDeoptMode {
    Callback,
    Coercion,
    Recursive,
}

pub static NATIVE_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_native_call_declare_chance() {
    NATIVE_CALL_DECLARE_CHANCE.p().construct(
        string_view::of(c"generators.NativeCall.declare_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the result of the %Native call is bound to a variable"),
    );
}

pub unsafe fn gen_native_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let n = r.pick(ctx.env.natives());
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    // Some natives need a fixed argument shape, for example an integer offset
    // for %ConstructSlicedString (values_generators.cc).
    let shaped = native_arguments_for(cg, n.name, args.p());
    let mut i: i32 = 0;
    while i < n.args && !shaped {
        let mut arg: Ptr<Expression> = Ptr::null();
        if n.arg_type != js_type::UNKNOWN {
            arg = cg.variable(n.arg_type).cast();
        }
        if arg.is_null() {
            arg = if i == 0 && n.arg_type == js_type::FUNCTION { cg.callable() } else { cg.value(n.arg_type, 1) };
        }
        args.push_back_copy(arg);
        i += 1;
    }
    let call = native(t, n.name, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast::<Expression>();
    if r.chance(NATIVE_CALL_DECLARE_CHANCE.p().call()) {
        push(out, cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        push(out, cg.stmt(call));
    }
    true
}

pub unsafe fn gen_native_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_native_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_gc(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    match r.index(5) {
        0 => {
            push(
                out,
                cg.stmt(
                    call(
                        t,
                        id(t, string_view::of(c"gc")).cast(),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                ),
            );
        }
        1 => {
            push(
                out,
                cg.stmt(
                    call(
                        t,
                        id(t, string_view::of(c"gc")).cast(),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[object(
                                t,
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                                        t,
                                        string_view::of(c"type"),
                                        str_(t, string_view::of(c"minor")).cast(),
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast()])))
                            .0,
                        ),
                    )
                    .cast(),
                ),
            );
        }
        2 => {
            push(
                out,
                cg.stmt(
                    native(
                        t,
                        string_view::of(c"SimulateNewspaceFull"),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                ),
            );
        }
        _ => {
            push(
                out,
                cg.stmt(
                    call(
                        t,
                        id(t, string_view::of(c"gc")).cast(),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[object(
                                t,
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                                        t,
                                        string_view::of(c"execution"),
                                        str_(t, string_view::of(c"async")).cast(),
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast()])))
                            .0,
                        ),
                    )
                    .cast(),
                ),
            );
        }
    }
    true
}

pub unsafe fn gen_gc_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_gc(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- object model games
// ---------------------------------------------------------

pub static PROTOTYPE_SET_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_set_null_chance() {
    PROTOTYPE_SET_NULL_CHANCE.p().construct(
        string_view::of(c"generators.PrototypeSet.null_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the new prototype is null"),
    );
}

pub unsafe fn gen_prototype_set(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let object = cg.object_like();
    let proto: Ptr<Expression> =
        if r.chance(PROTOTYPE_SET_NULL_CHANCE.p().call()) { null(t).cast() } else { cg.object_like() };
    if r.coin() {
        push(
            out,
            cg.stmt(
                call_method(
                    t,
                    id(t, string_view::of(c"Object")).cast(),
                    string_view::of(c"setPrototypeOf"),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[object, proto]))).0),
                )
                .cast(),
            ),
        );
    } else {
        push(
            out,
            cg.stmt(assign(t, member(t, object, string_view::of(c"__proto__")).cast(), proto, AssignOp::Assign).cast()),
        );
    }
    true
}

pub unsafe fn gen_prototype_set_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_prototype_set(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static DEFINE_PROPERTY_STRING_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_define_property_string_key_chance() {
    DEFINE_PROPERTY_STRING_KEY_CHANCE.p().construct(
        string_view::of(c"generators.DefineProperty.string_key_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the defined key is a property name string rather than a computed key"),
    );
}

pub unsafe fn gen_define_property(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let object = cg.object_like();
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, descriptor = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    if r.coin() {
        rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
        let inner = CodeGen::new(nested);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            getter =
                vector::from_initializer_list(initializer_list::of(&[
                    return_(t, inner.value(js_type::UNKNOWN, 1)).cast()
                ]))
        );
        descriptor.push_back_move(
            prop(
                t,
                string_view::of(c"get"),
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(getter.p())).0),
                    false,
                    false,
                )
                .cast(),
            )
            .cast(),
        );
        if r.coin() {
            let p = ctx.builder.fresh_name(string_view::of(c"v"));
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                setter = vector::from_initializer_list(initializer_list::of(&[inner.stmt(
                    assign(
                        t,
                        member(t, this_(t).cast(), string_view::of(c"x")).cast(),
                        id(t, p).cast(),
                        AssignOp::Assign
                    )
                    .cast()
                )]))
            );
            descriptor.push_back_move(
                prop(
                    t,
                    string_view::of(c"set"),
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p]))).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(setter.p())).0),
                        false,
                        false,
                    )
                    .cast(),
                )
                .cast(),
            );
        }
    } else {
        descriptor.push_back_move(prop(t, string_view::of(c"value"), cg.value(js_type::UNKNOWN, 1)).cast());
        if r.coin() {
            descriptor.push_back_move(prop(t, string_view::of(c"writable"), cg.boolean()).cast());
        }
    }
    if r.coin() {
        descriptor.push_back_move(prop(t, string_view::of(c"configurable"), cg.boolean()).cast());
    }
    if r.coin() {
        descriptor.push_back_move(prop(t, string_view::of(c"enumerable"), cg.boolean()).cast());
    }
    let key: Ptr<Expression> = if r.chance(DEFINE_PROPERTY_STRING_KEY_CHANCE.p().call()) {
        str_(t, cg.property_name()).cast()
    } else {
        cg.key()
    };
    push(
        out,
        cg.stmt(
            call_method(
                t,
                id(t, string_view::of(c"Object")).cast(),
                string_view::of(c"defineProperty"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        object,
                        key,
                        ast_builder::object(t, Ptr::to(&mut rt::scoped(vector::new_move(descriptor.p())).0)).cast(),
                    ])))
                    .0,
                ),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_define_property_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_define_property(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_value_of_override(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut object = cg.variable(js_type::OBJECT).cast::<Expression>();
    if object.is_null() {
        object = cg.variable(js_type::ARRAY).cast();
    }
    if object.is_null() {
        object = cg.object_like();
    }
    rt::object!(GenContext, nested = ctx.nested(true, true, false, false));
    let inner = CodeGen::new(nested);
    let fn_ = arrow_expr(
        t,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        inner.value(if r.coin() { js_type::NUMBER } else { js_type::UNKNOWN }, 1),
        false,
    )
    .cast::<Expression>();
    let target: Ptr<Expression> = match r.index(3) {
        0 => member(t, object, string_view::of(c"valueOf")).cast(),
        1 => member(t, object, string_view::of(c"toString")).cast(),
        _ => index(
            t,
            object,
            member(t, id(t, string_view::of(c"Symbol")).cast(), string_view::of(c"toPrimitive")).cast(),
        )
        .cast(),
    };
    push(out, cg.stmt(assign(t, target, fn_, AssignOp::Assign).cast()));
    // Trigger a conversion.
    if r.coin() {
        push(
            out,
            cg.declare(
                binary(t, if r.coin() { BinaryOp::Add } else { BinaryOp::Mul }, object, cg.number()).cast(),
                js_type::UNKNOWN,
                string_view::of(c"v"),
            ),
        );
    }
    true
}

pub unsafe fn gen_value_of_override_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_value_of_override(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ELEMENTS_KIND_MAX_TRANSITIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_elements_kind_max_transitions() {
    ELEMENTS_KIND_MAX_TRANSITIONS.p().construct(
        string_view::of(c"generators.ElementsKind.max_transitions"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most elements-kind transitions applied to the array"),
    );
}

pub unsafe fn gen_elements_kind(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut arr = cg.variable(js_type::ARRAY);
    if arr.is_null() {
        let decl = cg.declare(cg.array_literal(1), js_type::ARRAY, string_view::of(c"arr"));
        push(out, decl);
        arr = id(
            t,
            (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target)
                .cast_mut::<Identifier>()
                .name,
        );
    }
    let n: i32 = 1i32.wrapping_add(r.small_count(ELEMENTS_KIND_MAX_TRANSITIONS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..n {
        let a = id(t, arr.name);
        match r.index(9) {
            0 => {
                push(
                    out,
                    cg.stmt(
                        call_method(
                            t,
                            a.cast(),
                            string_view::of(c"push"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    num(t, 1.5).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
            }
            1 => {
                push(
                    out,
                    cg.stmt(
                        call_method(
                            t,
                            a.cast(),
                            string_view::of(c"push"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    cg.object_like()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
            }
            2 => {
                push(
                    out,
                    cg.stmt(
                        assign(
                            t,
                            index(
                                t,
                                a.cast(),
                                num(
                                    t,
                                    r.pick_initializer_list(initializer_list::<f64>::of(&[
                                        10.0,
                                        100.0,
                                        1000.0,
                                        100000.0,
                                        4294967294.0,
                                    ])),
                                )
                                .cast(),
                            )
                            .cast(),
                            cg.value(js_type::NUMBER, 1),
                            AssignOp::Assign,
                        )
                        .cast(),
                    ),
                );
            }
            3 => {
                push(
                    out,
                    cg.stmt(
                        assign(
                            t,
                            member(t, a.cast(), string_view::of(c"length")).cast(),
                            cg.integer(),
                            AssignOp::Assign,
                        )
                        .cast(),
                    ),
                );
            }
            4 => {
                push(
                    out,
                    cg.stmt(
                        call_method(
                            t,
                            a.cast(),
                            string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                                c"pop".p(),
                                c"shift".p(),
                                c"reverse".p(),
                                c"sort".p(),
                            ]))),
                            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                        )
                        .cast(),
                    ),
                );
            }
            5 => {
                push(
                    out,
                    cg.stmt(
                        assign(
                            t,
                            index(t, a.cast(), num(t, 0.0).cast()).cast(),
                            cg.value(if r.coin() { js_type::STRING } else { js_type::NUMBER }, 1),
                            AssignOp::Assign,
                        )
                        .cast(),
                    ),
                );
            }
            6 => {
                push(out, cg.stmt(unary(t, UnaryOp::Delete, index(t, a.cast(), cg.integer()).cast()).cast()));
            }
            7 => {
                push(
                    out,
                    cg.stmt(
                        call_method(
                            t,
                            a.cast(),
                            string_view::of(c"unshift"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    cg.value(js_type::UNKNOWN, 1)
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    ),
                );
            }
            _ => {
                push(
                    out,
                    cg.stmt(
                        native(
                            t,
                            string_view::of(c"NormalizeElements"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[a.cast()]))).0,
                            ),
                        )
                        .cast(),
                    ),
                );
            }
        }
    }
    true
}

pub unsafe fn gen_elements_kind_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_elements_kind(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_freeze_seal(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let object = cg.object_like();
    push(
        out,
        cg.stmt(
            call_method(
                t,
                id(t, string_view::of(c"Object")).cast(),
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"freeze".p(),
                    c"seal".p(),
                    c"preventExtensions".p(),
                ]))),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[object]))).0),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_freeze_seal_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_freeze_seal(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static PROXY_DECL_MAX_TRAPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proxy_decl_max_traps() {
    PROXY_DECL_MAX_TRAPS.p().construct(
        string_view::of(c"generators.ProxyDecl.max_traps"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most traps in the proxy handler"),
    );
}

pub static PROXY_DECL_TRAP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proxy_decl_trap_max_statements() {
    PROXY_DECL_TRAP_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ProxyDecl.trap_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in a trap body before its return"),
    );
}

pub unsafe fn gen_proxy_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let target = cg.object_like();
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, handler = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    let n: i32 = 1i32.wrapping_add(r.small_count(PROXY_DECL_MAX_TRAPS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..n {
        let trap = r.pick_initializer_list(initializer_list::of(&[
            c"get".p(),
            c"set".p(),
            c"has".p(),
            c"deleteProperty".p(),
            c"ownKeys".p(),
            c"getOwnPropertyDescriptor".p(),
            c"apply".p(),
            c"construct".p(),
            c"getPrototypeOf".p(),
            c"defineProperty".p(),
        ]));
        let p1 = ctx.builder.fresh_name(string_view::of(c"t"));
        let p2 = ctx.builder.fresh_name(string_view::of(c"k"));
        rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
        nested.declare(p1, js_type::OBJECT, false);
        nested.declare(p2, js_type::UNKNOWN, false);
        let inner = CodeGen::new(nested);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = inner.body(nested, r.small_count(PROXY_DECL_TRAP_MAX_STATEMENTS.p().as_int(), 0.5))
        );
        let trap_name = string_view::from_value(trap);
        let result: Ptr<Expression> = if eq(trap_name, string_view::of(c"set"))
            || eq(trap_name, string_view::of(c"has"))
            || eq(trap_name, string_view::of(c"deleteProperty"))
            || eq(trap_name, string_view::of(c"defineProperty"))
        {
            bool_(t, true).cast()
        } else if eq(trap_name, string_view::of(c"ownKeys")) {
            call_method(
                t,
                id(t, string_view::of(c"Reflect")).cast(),
                string_view::of(c"ownKeys"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, p1).cast()]))).0),
            )
            .cast()
        } else if eq(trap_name, string_view::of(c"getOwnPropertyDescriptor")) {
            call_method(
                t,
                id(t, string_view::of(c"Reflect")).cast(),
                string_view::of(c"getOwnPropertyDescriptor"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        id(t, p1).cast(),
                        id(t, p2).cast(),
                    ])))
                    .0,
                ),
            )
            .cast()
        } else if eq(trap_name, string_view::of(c"getPrototypeOf")) {
            call_method(
                t,
                id(t, string_view::of(c"Reflect")).cast(),
                string_view::of(c"getPrototypeOf"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, p1).cast()]))).0),
            )
            .cast()
        } else if eq(trap_name, string_view::of(c"get")) {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            if r.coin() {
                let a = id(t, string_view::of(c"Reflect")).cast::<Expression>();
                let a_2 = string_view::of(c"get");
                *t_2.p().m() =
                    vector::from_initializer_list(initializer_list::of(&[id(t, p1).cast(), id(t, p2).cast()]));
                call_method(t, a, a_2, t_2.live()).cast()
            } else {
                inner.value(js_type::UNKNOWN, 1)
            }
        } else {
            inner.value(js_type::UNKNOWN, 1)
        };
        body.push_back_move(return_(t, result).cast());
        handler.push_back_move(
            method(
                t,
                string_view::from_value(trap),
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p1, p2]))).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                    false,
                    false,
                ),
            )
            .cast(),
        );
    }
    push(
        out,
        cg.declare(
            make(
                t,
                id(t, string_view::of(c"Proxy")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        target,
                        object(t, Ptr::to(&mut rt::scoped(vector::new_move(handler.p())).0)).cast(),
                    ])))
                    .0,
                ),
            )
            .cast(),
            js_type::OBJECT,
            string_view::of(c"proxy"),
        ),
    );
    true
}

pub unsafe fn gen_proxy_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_proxy_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static WITH_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_with_max_statements() {
    WITH_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.With.max_statements"),
        2.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the with body"),
    );
}

pub unsafe fn gen_with(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let w = t.make_with_statement(-1, -1);
    w.m().object = cg.object_like();
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner_body(ctx, cg, false, false, WITH_MAX_STATEMENTS.p().as_int())
    );
    w.m().body = block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast();
    push(out, w.cast());
    true
}

pub unsafe fn gen_with_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_with(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static SHAPE_CHANGE_MAX_CHANGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_max_changes() {
    SHAPE_CHANGE_MAX_CHANGES.p().construct(
        string_view::of(c"generators.ShapeChange.max_changes"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most property additions/deletions on the object"),
    );
}

pub static SHAPE_CHANGE_ADD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_add_chance() {
    SHAPE_CHANGE_ADD_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.add_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a change stores a property rather than deleting one"),
    );
}

pub static SHAPE_CHANGE_HOMOMORPHIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_homomorphic_chance() {
    SHAPE_CHANGE_HOMOMORPHIC_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.homomorphic_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of building an offset-shifted object family and an optimized consumer function"),
    );
}

pub static SHAPE_CHANGE_MIN_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_min_objects() {
    SHAPE_CHANGE_MIN_OBJECTS.p().construct(
        string_view::of(c"generators.ShapeChange.min_objects"),
        5.0,
        2.0,
        16.0,
        string_view::of(c"fewest objects in the offset-shifted object family"),
    );
}

pub static SHAPE_CHANGE_MAX_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_max_objects() {
    SHAPE_CHANGE_MAX_OBJECTS.p().construct(
        string_view::of(c"generators.ShapeChange.max_objects"),
        8.0,
        2.0,
        16.0,
        string_view::of(c"most objects in the offset-shifted object family"),
    );
}

pub static SHAPE_CHANGE_WARMUP_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_warmup_objects() {
    SHAPE_CHANGE_WARMUP_OBJECTS.p().construct(
        string_view::of(c"generators.ShapeChange.warmup_objects"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"number of objects passed to the consumer function before the optimization request"),
    );
}

pub static SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_consumer_max_statements() {
    SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ShapeChange.consumer_max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in the consumer function of the object family"),
    );
}

pub static SHAPE_CHANGE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_turbofan_chance() {
    SHAPE_CHANGE_TURBOFAN_CHANCE.p().construct(string_view::of(c"generators.ShapeChange.turbofan_chance"), 0.6, 0.0, 1.0, string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the consumer function"));
}

pub static SHAPE_CHANGE_PROTO_SEQ_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_chance() {
    SHAPE_CHANGE_PROTO_SEQ_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.proto_seq_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of a sequential prototype property assignment pattern followed by new"),
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_existing_ctor_chance() {
    SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.proto_seq_existing_ctor_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the prototype assignment sequence uses a visible function or class"),
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_min_props() {
    SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS.p().construct(
        string_view::of(c"generators.ShapeChange.proto_seq_min_props"),
        2.0,
        2.0,
        16.0,
        string_view::of(c"fewest properties assigned to the prototype in sequence"),
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_max_props() {
    SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS.p().construct(
        string_view::of(c"generators.ShapeChange.proto_seq_max_props"),
        8.0,
        2.0,
        32.0,
        string_view::of(c"most properties assigned to the prototype in sequence"),
    );
}

pub static SHAPE_CHANGE_SHARED_PREFIX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_chance() {
    SHAPE_CHANGE_SHARED_PREFIX_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.shared_prefix_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(
            c"probability of four sibling objects whose property sequences share a prefix and differ in the last field",
        ),
    );
}

pub static SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_literal_chance() {
    SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.shared_prefix_literal_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability that the siblings are object literals instead of empty objects followed by stores",
        ),
    );
}

pub static SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_rename_chance() {
    SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE.p().construct(string_view::of(c"generators.ShapeChange.shared_prefix_rename_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the last sibling adds another name instead of the same name with a value of another representation"));
}

pub static SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_consumer_chance() {
    SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE.p().construct(
        string_view::of(c"generators.ShapeChange.shared_prefix_consumer_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of a function that loads the last field of each sibling and is then optimized"),
    );
}

/// A value for a field in the representation `rep`: 0 is a small integer, 1
/// a double, 2 a heap object and 3 a string.
pub unsafe fn field_value(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>, rep: i32) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    match rep {
        0 => num(t, r.range(-5, 100) as f64).cast(),
        1 => num(t, r.range(-100, 100) as f64 + 0.5).cast(),
        2 => {
            if r.coin() {
                cg.object_literal(1)
            } else {
                cg.array_literal(1)
            }
        }
        _ => cg.string(),
    }
}

/// Fuzzilli's ObjectHierarchyGenerator (CodeGenerators.swift:3519). Four
/// objects get the property sequences (a), (a, b), (a, b, c) and (a, b, c')
/// or (a, b, d). Thus the last sibling changes the representation of the last
/// field (smi, double, object, string), or adds another name. Their maps
/// make a transition tree with a shared prefix.
pub unsafe fn shared_prefix_family(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    while names.size() < 4 {
        let mut name = cg.property_name();
        if eq(name, string_view::of(c"__proto__"))
            || !is_identifier_name(name)
            || !eq_wrap_iter(find_ptr_wrap_iter_3(names.begin_mut(), names.end_mut(), name.p()), names.end_mut())
        {
            name = ctx.builder.fresh_name(string_view::of(c"p"));
        }
        names.push_back_copy(name);
    }
    // The shared values of the prefix: generated once, used by all siblings.
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        prefix_values = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for _ in 0..2i32 {
        let mut value = cg.value(js_type::UNKNOWN, 1);
        if !value.is::<{ Identifier::KIND as u8 }>() && !value.is::<{ NumericLiteral::KIND as u8 }>() {
            push(out, cg.declare(value, Builder::guess_type(value), string_view::of(c"v")));
            value = id(t, last_declared(ctx)).cast();
        }
        prefix_values.push_back_copy(value);
    }
    let rep = r.index(4) as i32;
    let mut other_rep = r.index(3) as i32;
    if other_rep >= rep {
        other_rep = other_rep.wrapping_add(1);
    }
    let rename = r.chance(SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE.p().call());
    let literals = r.chance(SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE.p().call());
    rt::scoped!(vector<string_view, allocator<string_view>>, objects = vector::<string_view, allocator<string_view>>::new());
    for i in 0..4i32 {
        // Sibling i has i + 1 fields, except the last one, which has 3.
        let fields: i32 = if i < 3 { i + 1 } else { 3 };
        rt::scoped!(VectorStringViewExpression, props = VectorStringViewExpression::new());
        for k in 0..fields {
            let mut name = *names.index_mut(k as usize);
            let mut value: Ptr<Expression> = if k < 2 {
                if (*prefix_values.index_mut(k as usize)).is::<{ Identifier::KIND as u8 }>() {
                    id(t, (*(*prefix_values.index_mut(k as usize))).cast_mut::<Identifier>().name).cast()
                } else {
                    num(t, (*(*prefix_values.index_mut(k as usize))).cast_mut::<NumericLiteral>().value).cast()
                }
            } else if i < 3 {
                field_value(ctx, cg, rep)
            } else if rename {
                name = *names.index_mut(3);
                field_value(ctx, cg, rep)
            } else {
                field_value(ctx, cg, other_rep)
            };
            props.emplace_back_with_2_args::<Ptr<string_view>, Ptr<Ptr<Expression>>, _, _>(name, value);
        }
        let obj = ctx.builder.fresh_name(string_view::of(c"o"));
        if literals {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                nodes = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            let begin = props.begin_mut();
            let end = props.end_mut();
            while !eq_wrap_iter(begin, end) {
                let parts = begin.deref();
                let mut name = parts.first.p();
                let mut value = parts.second.p();
                nodes.push_back_move(prop(t, *name, *value).cast());
                begin.inc();
            }
            push(out, const_(t, obj, object(t, Ptr::to(&mut rt::scoped(vector::new_move(nodes.p())).0)).cast()).cast());
        } else {
            push(
                out,
                const_(
                    t,
                    obj,
                    object(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0)).cast(),
                )
                .cast(),
            );
            let begin = props.begin_mut();
            let end = props.end_mut();
            while !eq_wrap_iter(begin, end) {
                let parts = begin.deref();
                let mut name = parts.first.p();
                let mut value = parts.second.p();
                push(
                    out,
                    cg.stmt(assign(t, member(t, id(t, obj).cast(), *name).cast(), *value, AssignOp::Assign).cast()),
                );
                begin.inc();
            }
        }
        ctx.declare(obj, js_type::OBJECT, true);
        objects.push_back_copy(obj);
    }
    if !r.chance(SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE.p().call()) {
        return;
    }
    // A load of the last field that sees all siblings, then optimized.
    let fn_name = ctx.builder.fresh_name(string_view::of(c"f"));
    let param = ctx.builder.fresh_name(string_view::of(c"o"));
    push(
        out,
        function_decl(
            t,
            fn_name,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                    t,
                    member(t, id(t, param).cast(), *names.index_mut(if rename { 3i32 } else { 2i32 } as usize)).cast(),
                )
                .cast()])))
                .0,
            ),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(fn_name, js_type::FUNCTION, false);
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
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        all = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for obj in rt::values(objects.begin_mut().__i, objects.end_mut().__i) {
        all.push_back_move(id(t, obj).cast());
    }
    let elem = ctx.builder.fresh_name(string_view::of(c"x"));
    push(
        out,
        for_of(
            t,
            VariableKind::Const,
            elem,
            array(t, Ptr::to(&mut rt::scoped(vector::new_copy(all.p())).0)).cast(),
            block(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(
                        call(
                            t,
                            id(t, fn_name).cast(),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    id(t, elem).cast()
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    )])))
                    .0,
                ),
            )
            .cast(),
            false,
        )
        .cast(),
    );
    push(
        out,
        cg.stmt(
            native(
                t,
                if r.chance(SHAPE_CHANGE_TURBOFAN_CHANCE.p().call()) {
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
    push(
        out,
        cg.declare(
            call(
                t,
                id(t, fn_name).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(
                        t,
                        *r.pick_mut(objects.p()),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast(),
            js_type::UNKNOWN,
            string_view::of(c"v"),
        ),
    );
}

pub unsafe fn gen_shape_change(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.chance(SHAPE_CHANGE_SHARED_PREFIX_CHANCE.p().call()) {
        shared_prefix_family(ctx, cg, out);
        return true;
    }
    let safe_prop = move || -> string_view {
        let mut name = cg.property_name();
        if eq(name, string_view::of(c"__proto__")) || !is_identifier_name(name) { string_view::of(c"x") } else { name }
    };
    if r.chance(SHAPE_CHANGE_HOMOMORPHIC_CHANCE.p().call()) {
        // Several objects share one property at different offsets. A consumer
        // function warms up on a subset, optimizes, and then runs on all objects.
        let common: string_view = safe_prop();
        let min_objs = SHAPE_CHANGE_MIN_OBJECTS.p().as_int();
        let max_objs = min_objs.max(SHAPE_CHANGE_MAX_OBJECTS.p().as_int());
        let total = r.range(min_objs as isize, max_objs as isize) as i32;
        let warmup_count = SHAPE_CHANGE_WARMUP_OBJECTS.p().as_int().max(1).min(total.wrapping_sub(1));
        rt::scoped!(vector<string_view, allocator<string_view>>, objs = vector::<string_view, allocator<string_view>>::new());
        objs.reserve(total as usize);
        for _ in 0..total {
            let prefix = ctx.builder.fresh_name(string_view::of(c"p"));
            let obj = ctx.builder.fresh_name(string_view::of(c"o"));
            push(
                out,
                let_(
                    t,
                    obj,
                    ast_builder::object(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                                t,
                                prefix,
                                cg.value(js_type::UNKNOWN, 1),
                            )
                            .cast()])))
                            .0,
                        ),
                    )
                    .cast(),
                )
                .cast(),
            );
            ctx.declare(obj, js_type::OBJECT, false);
            push(
                out,
                cg.stmt(
                    assign(
                        t,
                        member(t, id(t, obj).cast(), common).cast(),
                        cg.value(js_type::UNKNOWN, 1),
                        AssignOp::Assign,
                    )
                    .cast(),
                ),
            );
            let suffix = ctx.builder.fresh_name(string_view::of(c"q"));
            push(
                out,
                cg.stmt(
                    assign(
                        t,
                        member(t, id(t, obj).cast(), suffix).cast(),
                        cg.value(js_type::UNKNOWN, 1),
                        AssignOp::Assign,
                    )
                    .cast(),
                ),
            );
            objs.push_back_copy(obj);
        }
        let fn_name = ctx.builder.fresh_name(string_view::of(c"f"));
        let param = ctx.builder.fresh_name(string_view::of(c"o"));
        rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
        f_ctx.declare(param, js_type::OBJECT, false);
        let f_cg = CodeGen::new(f_ctx);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        body.push_back_move(f_cg.declare(
            member(t, id(t, param).cast(), common).cast(),
            js_type::UNKNOWN,
            string_view::of(c"v"),
        ));
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            extra = f_cg.body(f_ctx, r.small_count(SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS.p().as_int(), 0.5))
        );
        body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), extra.begin_mut(), extra.end_mut());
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
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::of(c"PrepareFunctionForOptimization"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()])))
                            .0,
                    ),
                )
                .cast(),
            ),
        );
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            warmup_elems = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            all_elems = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        for i in 0..total {
            if i < warmup_count {
                warmup_elems.push_back_move(id(t, *objs.index_mut(i as usize)).cast());
            }
            all_elems.push_back_move(id(t, *objs.index_mut(i as usize)).cast());
        }
        let elem1 = ctx.builder.fresh_name(string_view::of(c"x"));
        push(
            out,
            for_of(
                t,
                VariableKind::Const,
                elem1,
                array(t, Ptr::to(&mut rt::scoped(vector::new_move(warmup_elems.p())).0)).cast(),
                block(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(
                            call(
                                t,
                                id(t, fn_name).cast(),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(
                                        t, elem1,
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast(),
                        )])))
                        .0,
                    ),
                )
                .cast(),
                false,
            )
            .cast(),
        );
        let tier: Ptr<i8> = if r.chance(SHAPE_CHANGE_TURBOFAN_CHANCE.p().call()) {
            c"OptimizeFunctionOnNextCall".p()
        } else {
            c"OptimizeMaglevOnNextCall".p()
        };
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::from_value(tier),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_name).cast()])))
                            .0,
                    ),
                )
                .cast(),
            ),
        );
        let elem2 = ctx.builder.fresh_name(string_view::of(c"x"));
        push(
            out,
            for_of(
                t,
                VariableKind::Const,
                elem2,
                array(t, Ptr::to(&mut rt::scoped(vector::new_move(all_elems.p())).0)).cast(),
                block(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(
                            call(
                                t,
                                id(t, fn_name).cast(),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(
                                        t, elem2,
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast(),
                        )])))
                        .0,
                    ),
                )
                .cast(),
                false,
            )
            .cast(),
        );
        return true;
    }
    if r.chance(SHAPE_CHANGE_PROTO_SEQ_CHANCE.p().call()) {
        // Fuzzilli's ProtoAssignSeqOptFuzzer template. A sequence of stores on
        // C.prototype followed by new C(...) exercises set_prototype_properties.
        let mut ctor: Ptr<Identifier> = Ptr::null();
        if r.chance(SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE.p().call()) {
            ctor = cg.variable(if r.coin() { js_type::CLASS } else { js_type::FUNCTION });
        }
        let ctor_name: string_view;
        if !ctor.is_null() {
            ctor_name = ctor.name;
        } else {
            ctor_name = ctx.builder.fresh_name(string_view::of(c"C"));
            let param = ctx.builder.fresh_name(string_view::of(c"a"));
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                cbody = vector::from_initializer_list(initializer_list::of(&[expr_stmt(
                    t,
                    assign(t, member(t, this_(t).cast(), safe_prop()).cast(), id(t, param).cast(), AssignOp::Assign)
                        .cast()
                )
                .cast()]))
            );
            push(
                out,
                function_decl(
                    t,
                    ctor_name,
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(cbody.p())).0),
                    false,
                    false,
                )
                .cast(),
            );
            ctx.declare(ctor_name, js_type::CLASS, false);
        }
        let min_props = SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS.p().as_int();
        let max_props = min_props.max(SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS.p().as_int());
        let count = r.range(min_props as isize, max_props as isize) as i32;
        for _ in 0..count {
            let proto = member(t, id(t, ctor_name).cast(), string_view::of(c"prototype")).cast::<Expression>();
            push(
                out,
                cg.stmt(
                    assign(t, member(t, proto, safe_prop()).cast(), cg.value(js_type::UNKNOWN, 1), AssignOp::Assign)
                        .cast(),
                ),
            );
        }
        {
            let a = id(t, ctor_name).cast::<Expression>();
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = cg.arguments_i32(0, 2));
            cg.declare_maybe_guarded(out, make(t, a, t_2).cast(), js_type::OBJECT, string_view::of(c"o"), 1.0);
        }
        return true;
    }
    let mut object = cg.variable(js_type::OBJECT);
    if object.is_null() {
        let decl = cg.declare(cg.object_literal(1), js_type::OBJECT, string_view::of(c"obj"));
        push(out, decl);
        object = id(
            t,
            (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target)
                .cast_mut::<Identifier>()
                .name,
        );
    }
    let n: i32 = 1i32.wrapping_add(r.small_count(SHAPE_CHANGE_MAX_CHANGES.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..n {
        let o = id(t, object.name);
        if r.chance(SHAPE_CHANGE_ADD_CHANCE.p().call()) {
            let mut name = cg.property_name();
            if eq(name, string_view::of(c"__proto__")) {
                name = string_view::of(c"x");
            }
            push(
                out,
                cg.stmt(
                    assign(t, cg.property_with_name(o.cast(), name), cg.value(js_type::UNKNOWN, 1), AssignOp::Assign)
                        .cast(),
                ),
            );
        } else {
            push(out, cg.stmt(unary(t, UnaryOp::Delete, cg.property(o.cast())).cast()));
        }
    }
    true
}

pub unsafe fn gen_shape_change_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_shape_change(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ITERATION_ARRAY_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iteration_array_type_chance() {
    ITERATION_ARRAY_TYPE_CHANCE.p().construct(
        string_view::of(c"generators.Iteration.array_type_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(c"probability that the result variable is declared as an array rather than an object"),
    );
}

pub unsafe fn gen_iteration(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let source = cg.object_like();
    let v: Ptr<Expression> = match r.index(4) {
        0 => call_method(
            t,
            id(t, string_view::of(c"Array")).cast(),
            string_view::of(c"from"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[source]))).0),
        )
        .cast(),
        1 => array(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(t, source).cast()]))).0,
            ),
        )
        .cast(),
        2 => object(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(t, source)
                    .base
                    .base
                    .p()])))
                .0,
            ),
        )
        .cast(),
        _ => call_method(
            t,
            id(t, string_view::of(c"Object")).cast(),
            string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                c"keys".p(),
                c"values".p(),
                c"entries".p(),
                c"getOwnPropertyNames".p(),
            ]))),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[source]))).0),
        )
        .cast(),
    };
    push(
        out,
        cg.declare(
            v,
            if r.chance(ITERATION_ARRAY_TYPE_CHANCE.p().call()) { js_type::ARRAY } else { js_type::OBJECT },
            string_view::of(c"arr"),
        ),
    );
    true
}

pub unsafe fn gen_iteration_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_iteration(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- discovered APIs and builtin plumbing
// -----------------------------------------

/// "Intl.NumberFormat" -> Intl.NumberFormat (a member chain on identifiers).
pub unsafe fn path_expression(t: Ptr<Tree>, path: string_view) -> Ptr<Expression> {
    let mut dot = path.find_i8(b'.' as i8, 0);
    let mut e = id(t, path.substr_i8(0, dot)).cast::<Expression>();
    while dot != usize::MAX {
        let next = path.find_i8(b'.' as i8, dot.wrapping_add(1));
        let part = path.substr_i8(
            dot.wrapping_add(1),
            if next == usize::MAX { usize::MAX } else { next.wrapping_sub(dot).wrapping_sub(1) },
        );
        e = if is_identifier_name(part) { member(t, e, part).cast() } else { index(t, e, str_(t, part).cast()).cast() };
        dot = next;
    }
    e
}

pub unsafe fn member_of(t: Ptr<Tree>, object: Ptr<Expression>, name: string_view) -> Ptr<Expression> {
    if is_identifier_name(name) {
        return member(t, object, name).cast();
    }
    index(t, object, str_(t, name).cast()).cast()
}

pub static DISCOVERED_API_STATIC_NEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_static_new_chance() {
    DISCOVERED_API_STATIC_NEW_CHANCE.p().construct(string_view::of(c"generators.DiscoveredApi.static_new_chance"), 0.9, 0.0, 1.0, string_view::of(c"probability that a static which the target also reported as a constructor (Intl.Locale, Temporal.PlainDate) is called with new"));
}

/// Arguments for a discovered callable: typed if the model knows its
/// signature (Environment::discovered_signature), else 0 to `arity` values.
pub unsafe fn discovered_arguments(
    ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    path: string_view,
    member: string_view,
    prototype: bool,
    arity: i32,
) {
    let f = ctx.env.discovered_signature(path, member, prototype);
    if !f.is_null() {
        cg.arguments(ret, f);
        return;
    }
    cg.arguments_i32(ret, 0, arity);
}

/// The type of `new Path(...)` in the model, or `fallback`.
pub unsafe fn discovered_instance_type(ctx: Ptr<GenContext>, path: string_view, fallback: JsType) -> JsType {
    let g = ctx.env.global(path);
    if !g.is_null() && g.constructible { g.instance_type } else { fallback }
}

/// A call of the static `m` of `api`. A static that is a constructor of its
/// own gets `new`. `*type` receives the result type that the model knows.
pub unsafe fn discovered_static_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    api: Ptr<DiscoveredApi>,
    m: Ptr<DiscoveredMember>,
    type_: Ptr<JsType>,
) -> Ptr<Expression> {
    let t = self::t(ctx);
    let callee = member_of(t, path_expression(t, api.path), m.name);
    if m.constructor && ctx.rng().chance(DISCOVERED_API_STATIC_NEW_CHANCE.p().call()) {
        let mut path = rt::room!(string);
        {
            rt::scoped!(string, t_2 = string::with_string_view(api.path, rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = add_string(t_2.p(), c".".p()));
            rt::scoped!(string, t_3 = string::with_string_view(m.name, rt::zeroed!(allocator<i8>)));
            add_string_string(path.p(), t_4, t_3.p());
        }
        let _path = rt::guard(path.p());
        if !type_.is_null() {
            *type_.m() = discovered_instance_type(ctx, path.to_basic_string_view(), js_type::OBJECT);
        }
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_4 = discovered_arguments(ctx, cg, path.to_basic_string_view(), string_view::new(), false, m.arity)
        );
        return make(t, callee, t_4).cast();
    }
    let f = ctx.env.discovered_signature(api.path, m.name, false);
    if !type_.is_null() {
        *type_.m() = if !f.is_null() { f.result } else { js_type::UNKNOWN };
    }
    rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
    if !f.is_null() {
        cg.arguments(t_2.p(), f);
    } else {
        cg.arguments_i32(t_2.p(), 0, m.arity);
    }
    call(t, callee, t_2.live()).cast()
}

/// A value produced by something the target reported about itself: an
/// instance of a discovered class, or the result of a discovered function or
/// namespace static. nullptr if nothing was discovered. Such values are the
/// embedder's own object kinds (API objects, interceptors, access-checked
/// objects, ...), which plain generation never produces. `*source` receives
/// the API the value came from.
pub unsafe fn discovered_value(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    source: Ptr<Ptr<DiscoveredApi>>,
) -> Ptr<Expression> {
    let apis = ctx.env.discovered();
    if apis.empty() {
        return Ptr::null();
    }
    let r = ctx.rng();
    let t = self::t(ctx);
    // Draw by surface: a namespace counts once per static it offers, a
    // function or constructor once, so every producer the target reported
    // is equally likely regardless of how the embedder grouped them.
    let mut total: usize = 0;
    for a in rt::each(apis.begin().__i, apis.end().__i) {
        total = total.wrapping_add(if matches!(a.kind, DiscoveredApiKind::Namespace) { a.statics.size() } else { 1 });
    }
    if total == 0 {
        return Ptr::null();
    }
    let mut pick = r.index(total);
    let mut found: Ptr<DiscoveredApi> = Ptr::null();
    for a in rt::each(apis.begin().__i, apis.end().__i) {
        let weight: usize = if matches!(a.kind, DiscoveredApiKind::Namespace) { a.statics.size() } else { 1 };
        if pick < weight {
            found = a;
            break;
        }
        pick = pick.wrapping_sub(weight);
    }
    if found.is_null() {
        // not reachable: the weights sum to `total`
        return Ptr::null();
    }
    let api = found;
    if !source.is_null() {
        *source.m() = api;
    }
    match api.kind {
        DiscoveredApiKind::Constructor => {
            let a = path_expression(t, api.path);
            rt::object!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                t_2 = discovered_arguments(ctx, cg, api.path, string_view::new(), false, api.arity)
            );
            make(t, a, t_2).cast()
        }
        DiscoveredApiKind::Function => {
            let a = path_expression(t, api.path);
            rt::object!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                t_2 = discovered_arguments(ctx, cg, api.path, string_view::new(), false, api.arity)
            );
            call(t, a, t_2).cast()
        }
        DiscoveredApiKind::Namespace => {
            if api.statics.empty() {
                return Ptr::null();
            }
            let m = r.pick(api.statics.p());
            discovered_static_call(ctx, cg, api, m, Ptr::null())
        }
    }
}

/// A discovered function or namespace static called with `value` as its
/// first argument (the rest random): hands an object the program built back
/// to the embedder's API. With `preferred` (the API the value came from) the
/// function is taken from that API first: the functions of one namespace
/// usually operate on each other's objects. nullptr if there is no such
/// function.
pub unsafe fn discovered_call_on(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    value: Ptr<Expression>,
    preferred: Ptr<DiscoveredApi>,
) -> Ptr<Expression> {
    let apis = ctx.env.discovered();
    if apis.empty() {
        return Ptr::null();
    }
    let r = ctx.rng();
    let t = self::t(ctx);
    for attempt in 0..8i32 {
        let api: Ptr<DiscoveredApi> =
            if !preferred.is_null() && attempt < 4 { preferred } else { apis.index(r.index(apis.size())) };
        let mut callee: Ptr<Expression> = Ptr::null();
        let mut arity: i32 = 0;
        if matches!(api.kind, DiscoveredApiKind::Function) && (api.statics.empty() || r.coin()) {
            callee = path_expression(t, api.path);
            arity = api.arity;
        } else if !api.statics.empty() {
            let m = r.pick(api.statics.p());
            callee = member_of(t, path_expression(t, api.path), m.name);
            arity = m.arity;
        }
        if callee.is_null() || arity < 1 {
            continue;
        }
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, args = cg.arguments_i32(0, arity - 1));
        args.insert_copy(__wrap_iter::from_ptr(args.begin_mut()), value.p());
        return call(t, callee, Ptr::to(&mut rt::scoped(vector::new_move(args)).0)).cast();
    }
    Ptr::null()
}

/// Signatures are unknown, so most calls are guarded; the unguarded
/// minority keeps exceptions (and their handlers) in the picture.
pub static DISCOVERED_API_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_guard_chance() {
    DISCOVERED_API_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.DiscoveredApi.guard_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability that a discovered-API construction, call or getter load is wrapped in a try/catch",
        ),
    );
}

pub static DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_constructor_static_chance() {
    DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE.p().construct(
        string_view::of(c"generators.DiscoveredApi.constructor_static_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(
            c"probability of calling a static of a discovered constructor instead of constructing an instance",
        ),
    );
}

pub static DISCOVERED_API_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_method_chance() {
    DISCOVERED_API_METHOD_CHANCE.p().construct(
        string_view::of(c"generators.DiscoveredApi.method_chance"),
        0.85,
        0.0,
        1.0,
        string_view::of(c"probability of calling a prototype method on the new instance rather than loading a getter"),
    );
}

pub static DISCOVERED_API_FUNCTION_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_function_static_chance() {
    DISCOVERED_API_FUNCTION_STATIC_CHANCE.p().construct(
        string_view::of(c"generators.DiscoveredApi.function_static_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of calling a static of a discovered function instead of the function itself"),
    );
}

pub static DISCOVERED_API_NAMESPACE_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_namespace_static_chance() {
    DISCOVERED_API_NAMESPACE_STATIC_CHANCE.p().construct(
        string_view::of(c"generators.DiscoveredApi.namespace_static_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability of calling a static of a discovered namespace rather than loading one of its getters",
        ),
    );
}

/// Uses something the target itself reported to exist (see
/// Environment::introspection_script): constructs a discovered class and calls
/// one of its prototype methods or loads a getter, calls a static method of a
/// namespace/class, or calls a discovered function. Where the typed model
/// knows the signature of the callable, the arguments follow it, and the
/// result gets the model's type (Fuzzilli: ApiConstructorCallGenerator,
/// ApiMethodCallGenerator and ApiFunctionCallGenerator,
/// CodeGenerators.swift:3599-3634). Otherwise the arguments follow the arity,
/// and the Explore mutator takes it from there.
pub unsafe fn gen_discovered_api(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let apis = ctx.env.discovered();
    if apis.empty() {
        return false;
    }
    let r = ctx.rng();
    let t = self::t(ctx);
    let api = apis.index(r.index(apis.size()));
    let call_static = move |m: Ptr<DiscoveredMember>| {
        let mut type_ = js_type::UNKNOWN;
        let call = discovered_static_call(ctx, cg, api, m, type_.p());
        cg.declare_maybe_guarded(out, call, type_, string_view::of(c"r"), DISCOVERED_API_GUARD_CHANCE.p().call());
    };
    match api.kind {
        DiscoveredApiKind::Constructor => {
            let model = ctx.env.global(api.path);
            let no_new = !model.is_null() && !model.constructible;
            if !api.statics.empty() && (no_new || r.chance(DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE.p().call())) {
                // `new` throws for some constructors that the model knows (BigInt,
                // Symbol, Iterator): call a static of them instead.
                call_static(r.pick(api.statics.p()));
                return true;
            }
            let value: Ptr<Expression> = {
                let a = path_expression(t, api.path);
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    t_2 = discovered_arguments(ctx, cg, api.path, string_view::new(), false, api.arity)
                );
                make(t, a, t_2).cast()
            };
            cg.declare_maybe_guarded(
                out,
                value,
                discovered_instance_type(ctx, api.path, js_type::OBJECT),
                string_view::of(c"o"),
                DISCOVERED_API_GUARD_CHANCE.p().call(),
            );
            let name = last_declared(ctx);
            if !api.methods.empty() && r.chance(DISCOVERED_API_METHOD_CHANCE.p().call()) {
                let m = r.pick(api.methods.p());
                let f = ctx.env.discovered_signature(api.path, m.name, true);
                rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                cg.declare_maybe_guarded(
                    out,
                    ast_builder::call(t, member_of(t, id(t, name).cast(), m.name), {
                        if !f.is_null() {
                            cg.arguments(t_2.p(), f);
                        } else {
                            cg.arguments_i32(t_2.p(), 0, m.arity);
                        }
                        t_2.live()
                    })
                    .cast(),
                    if !f.is_null() { f.result } else { js_type::UNKNOWN },
                    string_view::of(c"r"),
                    DISCOVERED_API_GUARD_CHANCE.p().call(),
                );
            } else if !api.getters.empty() {
                cg.declare_maybe_guarded(
                    out,
                    member_of(t, id(t, name).cast(), r.pick(api.getters.p()).name),
                    js_type::UNKNOWN,
                    string_view::of(c"r"),
                    DISCOVERED_API_GUARD_CHANCE.p().call(),
                );
            }
            true
        }
        DiscoveredApiKind::Function => {
            if !api.statics.empty() && r.chance(DISCOVERED_API_FUNCTION_STATIC_CHANCE.p().call()) {
                call_static(r.pick(api.statics.p()));
                return true;
            }
            let f = ctx.env.discovered_signature(api.path, string_view::new(), false);
            {
                rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                cg.declare_maybe_guarded(
                    out,
                    ast_builder::call(t, path_expression(t, api.path), {
                        if !f.is_null() {
                            cg.arguments(t_2.p(), f);
                        } else {
                            cg.arguments_i32(t_2.p(), 0, api.arity);
                        }
                        t_2.live()
                    })
                    .cast(),
                    if !f.is_null() { f.result } else { js_type::UNKNOWN },
                    string_view::of(c"r"),
                    DISCOVERED_API_GUARD_CHANCE.p().call(),
                );
            }
            true
        }
        DiscoveredApiKind::Namespace => {
            if !api.statics.empty()
                && (api.getters.empty() || r.chance(DISCOVERED_API_NAMESPACE_STATIC_CHANCE.p().call()))
            {
                call_static(r.pick(api.statics.p()));
                return true;
            }
            if api.getters.empty() {
                return false;
            }
            cg.declare_maybe_guarded(
                out,
                member_of(t, path_expression(t, api.path), r.pick(api.getters.p()).name),
                js_type::UNKNOWN,
                string_view::of(c"r"),
                DISCOVERED_API_GUARD_CHANCE.p().call(),
            );
            true
        }
    }
}

pub unsafe fn gen_discovered_api_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_discovered_api(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_object_receiver_chance() {
    PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p().construct(
        string_view::of(c"generators.PrototypeMethodCall.object_receiver_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the foreign receiver is an object-like value rather than any value"),
    );
}

pub static PROTOTYPE_METHOD_CALL_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_call_chance() {
    PROTOTYPE_METHOD_CALL_CALL_CHANCE.p().construct(
        string_view::of(c"generators.PrototypeMethodCall.call_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability of invoking the method with .call rather than .apply"),
    );
}

pub static PROTOTYPE_METHOD_CALL_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_guard_chance() {
    PROTOTYPE_METHOD_CALL_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.PrototypeMethodCall.guard_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the invocation is wrapped in a try/catch"),
    );
}

/// A builtin prototype method applied to an unrelated receiver:
/// `Array.prototype.map.call(obj, f)`, `String.prototype.at.call(123, 0)`.
pub unsafe fn gen_prototype_method_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let e = GEN_PROTOTYPE_METHOD_CALL_ENTRIES
        .p()
        .cast::<GenPrototypeMethodCallEntry>()
        .add(r.index(rt::len(GEN_PROTOTYPE_METHOD_CALL_ENTRIES.p())));
    let bt = ctx.env.for_type(e.type_);
    if bt.is_null() || bt.methods.empty() {
        return false;
    }
    let m = r.pick(bt.methods.p());
    let method = member(
        t,
        member(t, id(t, string_view::from_value(e.ctor)).cast(), string_view::of(c"prototype")).cast(),
        m.name,
    )
    .cast::<Expression>();
    let receiver: Ptr<Expression> = if r.chance(PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p().call()) {
        cg.object_like()
    } else {
        cg.value(js_type::UNKNOWN, 1)
    };
    rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, args = cg.arguments(m));
    let call: Ptr<Expression> = if r.chance(PROTOTYPE_METHOD_CALL_CALL_CHANCE.p().call()) {
        args.insert_copy(__wrap_iter::from_ptr(args.begin_mut()), receiver.p());
        call_method(t, method, string_view::of(c"call"), Ptr::to(&mut rt::scoped(vector::new_move(args)).0)).cast()
    } else {
        call_method(
            t,
            method,
            string_view::of(c"apply"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    receiver,
                    array(t, Ptr::to(&mut rt::scoped(vector::new_move(args)).0)).cast(),
                ])))
                .0,
            ),
        )
        .cast()
    };
    cg.declare_maybe_guarded(out, call, m.result, string_view::of(c"r"), PROTOTYPE_METHOD_CALL_GUARD_CHANCE.p().call());
    true
}

pub unsafe fn gen_prototype_method_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_prototype_method_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenPrototypeMethodCallEntry {
    pub ctor: Ptr<i8>,
    pub type_: JsType,
}

pub static GEN_PROTOTYPE_METHOD_CALL_ENTRIES: rt::Const<[GenPrototypeMethodCallEntry; 11]> = rt::Const::new([
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Array".as_ptr()), type_: js_type::ARRAY },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"String".as_ptr()), type_: js_type::STRING },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Object".as_ptr()), type_: js_type::OBJECT },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Function".as_ptr()), type_: js_type::FUNCTION },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Map".as_ptr()), type_: js_type::MAP },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Set".as_ptr()), type_: js_type::SET },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Promise".as_ptr()), type_: js_type::PROMISE },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"RegExp".as_ptr()), type_: js_type::REGEXP },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Date".as_ptr()), type_: js_type::DATE },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Number".as_ptr()), type_: js_type::NUMBER },
    GenPrototypeMethodCallEntry { ctor: Ptr::new(c"Uint8Array".as_ptr()), type_: js_type::TYPED_ARRAY },
]);

pub static UNBOUND_METHOD_CALL_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_max_args() {
    UNBOUND_METHOD_CALL_MAX_ARGS.p().construct(
        string_view::of(c"generators.UnboundMethodCall.max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments when the method is a generic name rather than a known builtin"),
    );
}

pub static UNBOUND_METHOD_CALL_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_builtin_chance() {
    UNBOUND_METHOD_CALL_BUILTIN_CHANCE.p().construct(
        string_view::of(c"generators.UnboundMethodCall.builtin_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability of taking a builtin method of the object's type rather than a generic method name",
        ),
    );
}

pub static UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_method_guard_chance() {
    UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.UnboundMethodCall.method_guard_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the method load is wrapped in a try/catch"),
    );
}

pub static UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_object_receiver_chance() {
    UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p().construct(
        string_view::of(c"generators.UnboundMethodCall.object_receiver_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the new receiver is an object-like value rather than any value"),
    );
}

pub static UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_call_guard_chance() {
    UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.UnboundMethodCall.call_guard_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the call/apply/bind invocation is wrapped in a try/catch"),
    );
}

/// A method taken off its object and invoked with another `this`, or bound:
/// `const m = obj.method; m.call(other, ...)`, `obj.method.bind(other)(...)`.
pub unsafe fn gen_unbound_method_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let object = cg.variable(js_type::UNKNOWN);
    if object.is_null() {
        return false;
    }
    let mut type_ = js_type::UNKNOWN;
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if eq(v.name, object.name) {
            type_ = v.type_;
            break;
        }
    }
    let bt = ctx.env.for_type(type_);
    let mut min_args: i32 = 0;
    let mut max_args = UNBOUND_METHOD_CALL_MAX_ARGS.p().as_int();
    let method_name: string_view;
    if !bt.is_null() && !bt.methods.empty() && r.chance(UNBOUND_METHOD_CALL_BUILTIN_CHANCE.p().call()) {
        let m = r.pick(bt.methods.p());
        method_name = m.name;
        min_args = m.min_args;
        max_args = m.max_args;
    } else {
        method_name = string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
            c"toString".p(),
            c"valueOf".p(),
            c"call".p(),
            c"apply".p(),
            c"bind".p(),
            c"constructor".p(),
            c"hasOwnProperty".p(),
            c"toLocaleString".p(),
        ])));
    }
    cg.declare_maybe_guarded(
        out,
        member_of(t, id(t, object.name).cast(), method_name),
        js_type::FUNCTION,
        string_view::of(c"m"),
        UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE.p().call(),
    );
    let m = last_declared(ctx);
    let receiver: Ptr<Expression> = if r.chance(UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p().call()) {
        cg.object_like()
    } else {
        cg.value(js_type::UNKNOWN, 1)
    };
    rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, args = cg.arguments_i32(min_args, max_args));
    let call: Ptr<Expression> = match r.index(3) {
        0 => {
            args.insert_copy(__wrap_iter::from_ptr(args.begin_mut()), receiver.p());
            call_method(
                t,
                id(t, m).cast(),
                string_view::of(c"call"),
                Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
            )
            .cast()
        }
        1 => call_method(
            t,
            id(t, m).cast(),
            string_view::of(c"apply"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    receiver,
                    array(t, Ptr::to(&mut rt::scoped(vector::new_move(args)).0)).cast(),
                ])))
                .0,
            ),
        )
        .cast(),
        _ => ast_builder::call(
            t,
            call_method(
                t,
                id(t, m).cast(),
                string_view::of(c"bind"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[receiver]))).0),
            )
            .cast(),
            Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
        )
        .cast(),
    };
    cg.declare_maybe_guarded(
        out,
        call,
        js_type::UNKNOWN,
        string_view::of(c"r"),
        UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE.p().call(),
    );
    true
}

pub unsafe fn gen_unbound_method_call_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_unbound_method_call(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static BUILTIN_OVERWRITE_PROTOTYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_prototype_chance() {
    BUILTIN_OVERWRITE_PROTOTYPE_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinOverwrite.prototype_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of overwriting a prototype method rather than a static method of a namespace"),
    );
}

pub static BUILTIN_OVERWRITE_SYMBOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_symbol_chance() {
    BUILTIN_OVERWRITE_SYMBOL_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinOverwrite.symbol_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(
            c"probability that the overwritten prototype member is a well-known symbol hook rather than a named method",
        ),
    );
}

pub static BUILTIN_OVERWRITE_CALLABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_callable_chance() {
    BUILTIN_OVERWRITE_CALLABLE_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinOverwrite.callable_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the replacement is an existing callable rather than a fresh function"),
    );
}

pub static BUILTIN_OVERWRITE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_element_chance() {
    BUILTIN_OVERWRITE_ELEMENT_CHANCE.p().construct(string_view::of(c"generators.BuiltinOverwrite.element_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability of an element store at a small index of Array.prototype or Object.prototype instead, which the holes of arrays then read"));
}

pub static BUILTIN_OVERWRITE_MAX_INDEX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_max_index() {
    BUILTIN_OVERWRITE_MAX_INDEX.p().construct(
        string_view::of(c"generators.BuiltinOverwrite.max_index"),
        8.0,
        0.0,
        1024.0,
        string_view::of(c"largest index of such an element store"),
    );
}

/// Replaces a builtin (prototype) method or a well-known symbol hook by a
/// function of our own: `Array.prototype.join = function(...) {...}`,
/// `Object.prototype[Symbol.toPrimitive] = ...`, `Math.max = ...`.
/// Sometimes it stores an element on a prototype instead:
/// `Array.prototype[1] = v`.
pub unsafe fn gen_builtin_overwrite(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.chance(BUILTIN_OVERWRITE_ELEMENT_CHANCE.p().call()) {
        // A hole of an array, or a missing element of an object, now finds this
        // value on the prototype chain.
        let proto = member(
            t,
            id(t, if r.coin() { string_view::of(c"Array") } else { string_view::of(c"Object") }).cast(),
            string_view::of(c"prototype"),
        )
        .cast::<Expression>();
        let index = num(t, r.range(0, BUILTIN_OVERWRITE_MAX_INDEX.p().as_int() as isize) as f64).cast::<Expression>();
        push(
            out,
            cg.stmt(
                assign(t, ast_builder::index(t, proto, index).cast(), cg.value(js_type::UNKNOWN, 1), AssignOp::Assign)
                    .cast(),
            ),
        );
        return true;
    }
    let target: Ptr<Expression> = if r.chance(BUILTIN_OVERWRITE_PROTOTYPE_CHANCE.p().call()) {
        let e = GEN_BUILTIN_OVERWRITE_ENTRIES
            .p()
            .cast::<GenBuiltinOverwriteEntry>()
            .add(r.index(rt::len(GEN_BUILTIN_OVERWRITE_ENTRIES.p())));
        let bt = ctx.env.for_type(e.type_);
        if bt.is_null() || bt.methods.empty() {
            return false;
        }
        let proto = member(t, id(t, string_view::from_value(e.ctor)).cast(), string_view::of(c"prototype"))
            .cast::<Expression>();
        if r.chance(BUILTIN_OVERWRITE_SYMBOL_CHANCE.p().call()) {
            ast_builder::index(
                t,
                proto,
                member(
                    t,
                    id(t, string_view::of(c"Symbol")).cast(),
                    string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"iterator".p(),
                        c"toPrimitive".p(),
                        c"hasInstance".p(),
                        c"species".p(),
                        c"toStringTag".p(),
                        c"isConcatSpreadable".p(),
                        c"match".p(),
                        c"replace".p(),
                        c"split".p(),
                    ]))),
                )
                .cast(),
            )
            .cast()
        } else {
            member(t, proto, r.pick(bt.methods.p()).name).cast()
        }
    } else {
        rt::scoped!(
            vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
            namespaces = vector::<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>::new()
        );
        let range = ctx.env.globals();
        for g in rt::each(range.begin().__i, range.end().__i) {
            if !g.static_methods.empty() {
                namespaces.push_back_move(g);
            }
        }
        if namespaces.empty() {
            return false;
        }
        let g = *r.pick_mut(namespaces.p());
        member(t, cg.global_path(g.name), r.pick(g.static_methods.p()).name).cast()
    };
    let replacement: Ptr<Expression> = if r.chance(BUILTIN_OVERWRITE_CALLABLE_CHANCE.p().call()) {
        cg.callable()
    } else {
        cg.function_value(ctx.depth.wrapping_add(1), Ptr::null())
    };
    push(out, cg.stmt(assign(t, target, replacement, AssignOp::Assign).cast()));
    true
}

pub unsafe fn gen_builtin_overwrite_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_builtin_overwrite(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenBuiltinOverwriteEntry {
    pub ctor: Ptr<i8>,
    pub type_: JsType,
}

pub static GEN_BUILTIN_OVERWRITE_ENTRIES: rt::Const<[GenBuiltinOverwriteEntry; 8]> = rt::Const::new([
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"Array".as_ptr()), type_: js_type::ARRAY },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"String".as_ptr()), type_: js_type::STRING },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"Object".as_ptr()), type_: js_type::OBJECT },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"Function".as_ptr()), type_: js_type::FUNCTION },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"Number".as_ptr()), type_: js_type::NUMBER },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"RegExp".as_ptr()), type_: js_type::REGEXP },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"Promise".as_ptr()), type_: js_type::PROMISE },
    GenBuiltinOverwriteEntry { ctor: Ptr::new(c"Map".as_ptr()), type_: js_type::MAP },
]);

pub static CONSTRUCTOR_FUNCTION_MIN_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_min_params() {
    CONSTRUCTOR_FUNCTION_MIN_PARAMS.p().construct(
        string_view::of(c"generators.ConstructorFunction.min_params"),
        1.0,
        1.0,
        16.0,
        string_view::of(
            c"fewest parameters of the constructor function (the first one is passed to the new.target fallback)",
        ),
    );
}

pub static CONSTRUCTOR_FUNCTION_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_max_params() {
    CONSTRUCTOR_FUNCTION_MAX_PARAMS.p().construct(
        string_view::of(c"generators.ConstructorFunction.max_params"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most parameters of the constructor function"),
    );
}

pub static CONSTRUCTOR_FUNCTION_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_max_fields() {
    CONSTRUCTOR_FUNCTION_MAX_FIELDS.p().construct(
        string_view::of(c"generators.ConstructorFunction.max_fields"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most this.x = ... initializations in the constructor body"),
    );
}

pub static CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_param_field_chance() {
    CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE.p().construct(
        string_view::of(c"generators.ConstructorFunction.param_field_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(
            c"probability that a field is initialized from the matching parameter rather than a fresh value",
        ),
    );
}

pub static CONSTRUCTOR_FUNCTION_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_length_chance() {
    CONSTRUCTOR_FUNCTION_LENGTH_CHANCE.p().construct(
        string_view::of(c"generators.ConstructorFunction.length_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of an extra this.length = <integer> initialization"),
    );
}

pub static CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_prototype_method_chance() {
    CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE.p().construct(
        string_view::of(c"generators.ConstructorFunction.prototype_method_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of adding a method to C.prototype"),
    );
}

/// A constructor function in the old style, with `new.target`, `this.x =`
/// initialization, default and rest parameters, then instantiated.
pub unsafe fn gen_constructor_function(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"C"));
    rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
    let np = r.range(
        CONSTRUCTOR_FUNCTION_MIN_PARAMS.p().as_int() as isize,
        CONSTRUCTOR_FUNCTION_MAX_PARAMS.p().as_int() as isize,
    ) as i32;
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(vector<u8, allocator<u8>>, types = vector::<u8, allocator<u8>>::new());
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        param_nodes = cg.parameters(nested, np, string_view::of(c"a"), params.p(), types.p())
    );
    let inner = CodeGen::new(nested);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    // if (!new.target) { throw ... } / return new C(...)
    body.push_back_move(
        if_(
            t,
            unary(t, UnaryOp::Not, new_target(t).cast()).cast(),
            block(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                        t,
                        make(
                            t,
                            id(t, name).cast(),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(
                                    t,
                                    *params.index_mut(0),
                                )
                                .cast()])))
                                .0,
                            ),
                        )
                        .cast(),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast(),
            Ptr::null(),
        )
        .cast(),
    );
    let fields: i32 =
        1i32.wrapping_add(r.small_count(CONSTRUCTOR_FUNCTION_MAX_FIELDS.p().as_int().wrapping_sub(1), 0.5));
    for i in 0..fields {
        let value: Ptr<Expression> = if i < np && r.chance(CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE.p().call()) {
            id(t, *params.index_mut(i as usize)).cast()
        } else {
            inner.value(js_type::UNKNOWN, 1)
        };
        body.push_back_move(
            expr_stmt(
                t,
                assign(
                    t,
                    member(t, this_(t).cast(), *ctx.env.property_names().index(r.index(12))).cast(),
                    value,
                    AssignOp::Assign,
                )
                .cast(),
            )
            .cast(),
        );
    }
    if r.chance(CONSTRUCTOR_FUNCTION_LENGTH_CHANCE.p().call()) {
        body.push_back_move(
            expr_stmt(
                t,
                assign(
                    t,
                    member(t, this_(t).cast(), string_view::of(c"length")).cast(),
                    inner.integer(),
                    AssignOp::Assign,
                )
                .cast(),
            )
            .cast(),
        );
    }
    let decl = function_decl(
        t,
        name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
        false,
        false,
    );
    decl.base_function_data.params.assign_move(param_nodes);
    push(out, decl.cast());
    ctx.declare(name, js_type::CLASS, false);
    ctx.builder.record_info(name).parameters.assign_value_vector_2(types.p());
    if r.chance(CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE.p().call()) {
        // A prototype method that uses this.
        rt::object!(GenContext, method_ctx = ctx.nested(true, false, false, false));
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            mbody = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        mbody.push_back_move(
            return_(t, member(t, this_(t).cast(), *ctx.env.property_names().index(r.index(12))).cast()).cast(),
        );
        push(
            out,
            cg.stmt(
                assign(
                    t,
                    member(
                        t,
                        member(t, id(t, name).cast(), string_view::of(c"prototype")).cast(),
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"get".p(),
                            c"valueOf".p(),
                            c"toString".p(),
                            c"m".p(),
                            c"f".p(),
                        ]))),
                    )
                    .cast(),
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(mbody.p())).0),
                        false,
                        false,
                    )
                    .cast(),
                    AssignOp::Assign,
                )
                .cast(),
            ),
        );
    }
    // Arguments of the parameter types (Fuzzilli's ObjectConstructorGenerator
    // and ConstructorCallGenerator, CodeGenerators.swift:666 and :2341).
    {
        let a = id(t, name).cast::<Expression>();
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = cg.arguments_for(types.p()));
        push(out, cg.declare(make(t, a, t_2).cast(), js_type::OBJECT, string_view::of(c"o")));
    }
    true
}

pub unsafe fn gen_constructor_function_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_constructor_function(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- async / generators
// ---------------------------------------------------------

pub unsafe fn gen_await(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let value: Ptr<Expression> = match r.index(4) {
        0 => cg.value(js_type::PROMISE, 1),
        1 => call_method(
            t,
            id(t, string_view::of(c"Promise")).cast(),
            if r.coin() { string_view::of(c"resolve") } else { string_view::of(c"reject") },
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.value(js_type::UNKNOWN, 1)])))
                    .0,
            ),
        )
        .cast(),
        _ => cg.value(js_type::UNKNOWN, 1),
    };
    let a = await_(t, value).cast::<Expression>();
    if r.coin() {
        push(out, cg.declare(a, js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        push(out, cg.stmt(a));
    }
    true
}

pub unsafe fn gen_await_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_await(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static YIELD_DELEGATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_yield_delegate_chance() {
    YIELD_DELEGATE_CHANCE.p().construct(
        string_view::of(c"generators.Yield.delegate_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of yield* over an array"),
    );
}

pub static YIELD_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_yield_value_chance() {
    YIELD_VALUE_CHANCE.p().construct(
        string_view::of(c"generators.Yield.value_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a plain yield has a value"),
    );
}

pub unsafe fn gen_yield(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let y: Ptr<Expression> = if r.chance(YIELD_DELEGATE_CHANCE.p().call()) {
        // Any iterable kind, as in Fuzzilli's YieldEachGenerator
        // (CodeGenerators.swift:2443).
        yield_(t, any_iterable(cg), /* delegate= */ true).cast()
    } else {
        yield_(
            t,
            if r.chance(YIELD_VALUE_CHANCE.p().call()) { cg.value(js_type::UNKNOWN, 1) } else { Ptr::null() },
            false,
        )
        .cast()
    };
    if r.coin() {
        push(out, cg.declare(y, js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        push(out, cg.stmt(y));
    }
    true
}

pub unsafe fn gen_yield_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_yield(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ASYNC_IIFE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_async_iife_max_statements() {
    ASYNC_IIFE_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.AsyncIife.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the async IIFE body"),
    );
}

pub unsafe fn gen_async_iife(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(GenContext, nested = ctx.nested(true, true, true, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(
            nested,
            1i32.wrapping_add(r.small_count(ASYNC_IIFE_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
        )
    );
    // Make sure there is an await in there.
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        await_stmt = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    gen_await(nested, inner.p(), await_stmt.p());
    body.insert_copy_with_last(
        __wrap_iter::from_ptr(body.begin_mut().add(r.index(body.size().wrapping_add(1)) as isize)),
        await_stmt.begin_mut(),
        await_stmt.end_mut(),
    );
    let fn_ = arrow(
        t,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        /* is_async= */ true,
    )
    .cast::<Expression>();
    let call = ast_builder::call(
        t,
        fn_,
        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
    )
    .cast::<Expression>();
    if r.coin() {
        push(out, cg.declare(call, js_type::PROMISE, string_view::of(c"p")));
    } else {
        push(out, cg.stmt(call));
    }
    true
}

pub unsafe fn gen_async_iife_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_async_iife(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static GENERATOR_ITERATE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_statements() {
    GENERATOR_ITERATE_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.GeneratorIterate.max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in the generator body besides the yields"),
    );
}

pub static GENERATOR_ITERATE_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_yields() {
    GENERATOR_ITERATE_MAX_YIELDS.p().construct(
        string_view::of(c"generators.GeneratorIterate.max_yields"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most yields in the generator body"),
    );
}

pub static GENERATOR_ITERATE_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_loop_max_statements() {
    GENERATOR_ITERATE_LOOP_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.GeneratorIterate.loop_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the for-of body that consumes the generator"),
    );
}

pub static GENERATOR_ITERATE_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_steps() {
    GENERATOR_ITERATE_MAX_STEPS.p().construct(
        string_view::of(c"generators.GeneratorIterate.max_steps"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most manual next(), return() and throw() steps when the generator is not consumed by a loop"),
    );
}

pub static GENERATOR_ITERATE_NEXT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_next_chance() {
    GENERATOR_ITERATE_NEXT_CHANCE.p().construct(
        string_view::of(c"generators.GeneratorIterate.next_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that a manual step is it.next() rather than it.return()"),
    );
}

pub static GENERATOR_ITERATE_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_throw_chance() {
    GENERATOR_ITERATE_THROW_CHANCE.p().construct(
        string_view::of(c"generators.GeneratorIterate.throw_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a manual step is it.throw(v) in a try statement"),
    );
}

pub static GENERATOR_ITERATE_MIN_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_min_params() {
    GENERATOR_ITERATE_MIN_PARAMS.p().construct(
        string_view::of(c"generators.GeneratorIterate.min_params"),
        1.0,
        0.0,
        16.0,
        string_view::of(c"fewest parameters of the generator function"),
    );
}

pub static GENERATOR_ITERATE_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_params() {
    GENERATOR_ITERATE_MAX_PARAMS.p().construct(
        string_view::of(c"generators.GeneratorIterate.max_params"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of the generator function"),
    );
}

pub static GENERATOR_ITERATE_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_optimize_chance() {
    GENERATOR_ITERATE_OPTIMIZE_CHANCE.p().construct(
        string_view::of(c"generators.GeneratorIterate.optimize_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the generator function runs in a warm-up loop, is optimized and runs again"),
    );
}

pub static GENERATOR_ITERATE_MAX_WARMUPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_warmups() {
    GENERATOR_ITERATE_MAX_WARMUPS.p().construct(
        string_view::of(c"generators.GeneratorIterate.max_warmups"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most iterations of the warm-up loop"),
    );
}

pub static GENERATOR_ITERATE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_turbofan_chance() {
    GENERATOR_ITERATE_TURBOFAN_CHANCE.p().construct(
        string_view::of(c"generators.GeneratorIterate.turbofan_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub unsafe fn gen_generator_iterate(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    // A generator function with parameters and yields, then runs of it.
    let name = ctx.builder.fresh_name(string_view::of(c"gen"));
    rt::object!(GenContext, nested = ctx.nested(true, false, false, true));
    let np = r
        .range(GENERATOR_ITERATE_MIN_PARAMS.p().as_int() as isize, GENERATOR_ITERATE_MAX_PARAMS.p().as_int() as isize)
        as i32;
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = cg.parameters(nested, np, string_view::of(c"a"), Ptr::null(), Ptr::null())
    );
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(GENERATOR_ITERATE_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    let yields: i32 = 1i32.wrapping_add(r.small_count(GENERATOR_ITERATE_MAX_YIELDS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..yields {
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            y = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        gen_yield(nested, inner.p(), y.p());
        body.insert_copy_with_last(
            __wrap_iter::from_ptr(body.begin_mut().add(r.index(body.size().wrapping_add(1)) as isize)),
            y.begin_mut(),
            y.end_mut(),
        );
    }
    let fn_ = function_decl(
        t,
        name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        true,
    );
    fn_.base_function_data.params.assign_move(params);
    push(out, fn_.cast());
    ctx.declare(name, js_type::FUNCTION, false);
    // One run of the generator at `at`: a for-of loop over g(...), or manual
    // steps of it = g(...).
    let loop_ = r.coin();
    let run = move |at: Ptr<GenContext>, into: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>| {
        let acg = CodeGen::new(at);
        let call = acg.call_with_arguments(id(t, name).cast(), np.wrapping_add(1)).cast::<Expression>();
        if loop_ {
            let e = ctx.builder.fresh_name(string_view::of(c"e"));
            rt::object!(GenContext, loop_ctx = at.inner(true, false));
            loop_ctx.declare(e, js_type::UNKNOWN, false);
            let lcg = CodeGen::new(loop_ctx);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                lbody = lcg.body(
                    loop_ctx,
                    1i32.wrapping_add(
                        r.small_count(GENERATOR_ITERATE_LOOP_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)
                    )
                )
            );
            into.push_back_move(
                for_of(
                    t,
                    VariableKind::Const,
                    e,
                    call,
                    block(t, Ptr::to(&mut rt::scoped(vector::new_move(lbody)).0)).cast(),
                    false,
                )
                .cast(),
            );
            return;
        }
        into.push_back_move(acg.declare(call, js_type::OBJECT, string_view::of(c"it")));
        let it_name = last_declared(at);
        let steps: i32 =
            1i32.wrapping_add(r.small_count(GENERATOR_ITERATE_MAX_STEPS.p().as_int().wrapping_sub(1), 0.5));
        for _ in 0..steps {
            if r.chance(GENERATOR_ITERATE_THROW_CHANCE.p().call()) {
                // The generator gets the exception at its yield, and it can catch
                // it there. Otherwise the try statement here catches it.
                into.push_back_move(
                    try_(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[acg.stmt(
                                call_method(
                                    t,
                                    id(t, it_name).cast(),
                                    string_view::of(c"throw"),
                                    Ptr::to(
                                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                            acg.value(js_type::UNKNOWN, 1)
                                        ])))
                                        .0,
                                    ),
                                )
                                .cast(),
                            )])))
                            .0,
                        ),
                        ctx.builder.fresh_name(string_view::of(c"e")),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                        Ptr::null(),
                    )
                    .cast(),
                );
                continue;
            }
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            if r.coin() {
                args.push_back_move(acg.value(js_type::UNKNOWN, 1));
            }
            let step: Ptr<i8> =
                if r.chance(GENERATOR_ITERATE_NEXT_CHANCE.p().call()) { c"next".p() } else { c"return".p() };
            into.push_back_move(
                acg.declare(
                    call_method(
                        t,
                        id(t, it_name).cast(),
                        string_view::from_value(step),
                        Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
                    )
                    .cast(),
                    js_type::OBJECT,
                    string_view::of(c"v"),
                ),
            );
        }
    };
    if !r.chance(GENERATOR_ITERATE_OPTIMIZE_CHANCE.p().call()) {
        run(ctx, out);
        return true;
    }
    // Warm-up runs, then a run of the optimized code. The optimized code of a
    // generator function runs when next() resumes the generator.
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, name).cast()]))).0),
            )
            .cast(),
        ),
    );
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    rt::object!(GenContext, warmup = ctx.inner(true, false));
    warmup.declare(counter, js_type::NUMBER, false);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        warmup_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    run(warmup, warmup_body.p());
    let warmups: i32 =
        1i32.wrapping_add(r.small_count(GENERATOR_ITERATE_MAX_WARMUPS.p().as_int().wrapping_sub(1), 0.5));
    push(
        out,
        counted_loop(
            t,
            counter,
            num(t, warmups as f64).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::new_move(warmup_body.p())).0)).cast(),
        )
        .cast(),
    );
    push(
        out,
        cg.stmt(
            native(
                t,
                if r.chance(GENERATOR_ITERATE_TURBOFAN_CHANCE.p().call()) {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, name).cast()]))).0),
            )
            .cast(),
        ),
    );
    run(ctx, out);
    true
}

pub unsafe fn gen_generator_iterate_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_generator_iterate(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static PROMISE_THEN_RESOLVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_resolve_chance() {
    PROMISE_THEN_RESOLVE_CHANCE.p().construct(
        string_view::of(c"generators.PromiseThen.resolve_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability of Promise.resolve rather than Promise.reject when no promise variable is visible",
        ),
    );
}

pub static PROMISE_THEN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_max_statements() {
    PROMISE_THEN_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.PromiseThen.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the fulfillment callback before its return"),
    );
}

pub static PROMISE_THEN_THEN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_then_chance() {
    PROMISE_THEN_THEN_CHANCE.p().construct(
        string_view::of(c"generators.PromiseThen.then_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of .then rather than .finally"),
    );
}

pub unsafe fn gen_promise_then(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let p = cg.variable(js_type::PROMISE);
    let promise: Ptr<Expression> = if !p.is_null() {
        p.cast()
    } else {
        call_method(
            t,
            id(t, string_view::of(c"Promise")).cast(),
            if r.chance(PROMISE_THEN_RESOLVE_CHANCE.p().call()) {
                string_view::of(c"resolve")
            } else {
                string_view::of(c"reject")
            },
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.value(js_type::UNKNOWN, 1)])))
                    .0,
            ),
        )
        .cast()
    };
    let p = ctx.builder.fresh_name(string_view::of(c"v"));
    rt::object!(GenContext, nested = ctx.nested(true, true, false, false));
    nested.declare(p, js_type::UNKNOWN, false);
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(
            nested,
            1i32.wrapping_add(r.small_count(PROMISE_THEN_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
        )
    );
    body.push_back_move(return_(t, inner.value(js_type::UNKNOWN, 1)).cast());
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::from_initializer_list(initializer_list::of(&[arrow(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            false
        )
        .cast()]))
    );
    if r.coin() {
        let e = ctx.builder.fresh_name(string_view::of(c"e"));
        args.push_back_move(
            arrow_expr(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
                id(t, e).cast(),
                false,
            )
            .cast(),
        );
    }
    let call = call_method(
        t,
        promise,
        if r.chance(PROMISE_THEN_THEN_CHANCE.p().call()) {
            string_view::of(c"then")
        } else {
            string_view::of(c"finally")
        },
        Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
    )
    .cast::<Expression>();
    if r.coin() {
        push(out, cg.declare(call, js_type::PROMISE, string_view::of(c"p")));
    } else {
        push(out, cg.stmt(call));
    }
    true
}

pub unsafe fn gen_promise_then_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_promise_then(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_string_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let s = cg.value(js_type::STRING, 1);
    let v: Ptr<Expression> = match r.index(6) {
        0 => binary(t, BinaryOp::Add, s, cg.value(js_type::UNKNOWN, 1)).cast(),
        1 => call_method(
            t,
            s,
            string_view::of(c"repeat"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.integer()]))).0),
        )
        .cast(),
        2 => index(t, s, cg.integer()).cast(),
        3 => native(
            t,
            string_view::from_value(
                r.pick_initializer_list(initializer_list::of(&[c"InternalizeString".p(), c"FlattenString".p()])),
            ),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[s]))).0),
        )
        .cast(),
        4 => call_method(
            t,
            s,
            string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                c"charCodeAt".p(),
                c"codePointAt".p(),
                c"at".p(),
                c"slice".p(),
                c"indexOf".p(),
                c"split".p(),
            ]))),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.value(js_type::UNKNOWN, 1)])))
                    .0,
            ),
        )
        .cast(),
        _ => {
            let target_str: Ptr<Expression> = if r.coin() { s } else { str_(t, string_view::of(c"áḅc̄")).cast() };
            call_method(
                t,
                target_str,
                string_view::of(c"normalize"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[str_(
                        t,
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"NFC".p(),
                            c"NFD".p(),
                            c"NFKC".p(),
                            c"NFKD".p(),
                        ]))),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast()
        }
    };
    push(out, cg.declare(v, js_type::UNKNOWN, string_view::of(c"s")));
    true
}

pub unsafe fn gen_string_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_string_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static INTL_OPS_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_intl_ops_max_calls() {
    INTL_OPS_MAX_CALLS.p().construct(
        string_view::of(c"generators.IntlOps.max_calls"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most method calls on the Intl object after its construction"),
    );
}

pub static INTL_OPS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_intl_ops_guard_chance() {
    INTL_OPS_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.IntlOps.guard_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a call is wrapped in try/catch (values from the program can make it throw)"),
    );
}

/// One Intl service: a constructor, consistent options and its methods. The
/// locales and options are valid, so that ICU's locale and formatting code
/// runs instead of the argument checks.
pub unsafe fn gen_intl_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let str_ = move |s: string_view| ast_builder::str_(t, s).cast::<Expression>();
    let locale = move || -> Ptr<Expression> {
        let pick = move || {
            str_(string_view::from_value(
                *GEN_INTL_OPS_LOCALES.p().cast::<Ptr<i8>>().add(r.index(rt::len(GEN_INTL_OPS_LOCALES.p()))),
            ))
        };
        match r.index(5) {
            0 => undefined(t).cast(),
            1 => array(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                        pick(),
                        pick(),
                    ])))
                    .0,
                ),
            )
            .cast(),
            _ => pick(),
        }
    };
    let option = move |props: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
                       key: string_view,
                       values: initializer_list<Ptr<i8>>| {
        props.push_back_move(
            prop(t, key, str_(string_view::from_value(*values.begin().add(r.index(values.size()))))).cast(),
        );
    };
    let number = move || if r.coin() { cg.value(js_type::NUMBER, 1) } else { cg.number() };
    let string = move || if r.coin() { cg.value(js_type::STRING, 1) } else { cg.string() };
    let date = move || {
        make(
            t,
            id(t, string_view::of(c"Date")).cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                    if r.coin() { number() } else { num(t, 1.7e12 + r.range(0, 1000000) as f64).cast() },
                ])))
                .0,
            ),
        )
        .cast::<Expression>()
    };
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    rt::scoped!(VectorStringViewI32, methods = VectorStringViewI32::new()); // name, kind of argument
    let ctor: string_view;
    match r.index(10) {
        0 => {
            ctor = string_view::of(c"NumberFormat");
            let style = r.pick_initializer_list(initializer_list::of(&[
                c"decimal".p(),
                c"percent".p(),
                c"currency".p(),
                c"unit".p(),
            ]));
            props.push_back_move(prop(t, string_view::of(c"style"), str_(string_view::from_value(style))).cast());
            if eq(string_view::from_value(style), string_view::of(c"currency")) {
                option(
                    props.p(),
                    string_view::of(c"currency"),
                    initializer_list::of(&[c"EUR".p(), c"JPY".p(), c"USD".p(), c"BHD".p(), c"CHF".p()]),
                );
                option(
                    props.p(),
                    string_view::of(c"currencyDisplay"),
                    initializer_list::of(&[c"symbol".p(), c"code".p(), c"name".p(), c"narrowSymbol".p()]),
                );
            }
            if eq(string_view::from_value(style), string_view::of(c"unit")) {
                option(
                    props.p(),
                    string_view::of(c"unit"),
                    initializer_list::of(&[
                        c"kilometer-per-hour".p(),
                        c"liter".p(),
                        c"byte".p(),
                        c"percent".p(),
                        c"celsius".p(),
                    ]),
                );
                option(
                    props.p(),
                    string_view::of(c"unitDisplay"),
                    initializer_list::of(&[c"short".p(), c"long".p(), c"narrow".p()]),
                );
            }
            if r.coin() {
                option(
                    props.p(),
                    string_view::of(c"notation"),
                    initializer_list::of(&[c"standard".p(), c"scientific".p(), c"engineering".p(), c"compact".p()]),
                );
            }
            if r.coin() {
                option(
                    props.p(),
                    string_view::of(c"signDisplay"),
                    initializer_list::of(&[
                        c"auto".p(),
                        c"always".p(),
                        c"exceptZero".p(),
                        c"negative".p(),
                        c"never".p(),
                    ]),
                );
            }
            if r.coin() {
                option(
                    props.p(),
                    string_view::of(c"roundingMode"),
                    initializer_list::of(&[
                        c"ceil".p(),
                        c"floor".p(),
                        c"halfEven".p(),
                        c"halfExpand".p(),
                        c"trunc".p(),
                    ]),
                );
                props.push_back_move(
                    prop(t, string_view::of(c"maximumFractionDigits"), num(t, r.index(6) as f64).cast()).cast(),
                );
            }
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<7>(Ptr::new(rt::literal(b"format\0")), NUMBER_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<14>(Ptr::new(rt::literal(b"formatToParts\0")), NUMBER_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<12>(Ptr::new(rt::literal(b"formatRange\0")), TWO_NUMBERS),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        1 => {
            ctor = string_view::of(c"DateTimeFormat");
            if r.coin() {
                option(
                    props.p(),
                    string_view::of(c"dateStyle"),
                    initializer_list::of(&[c"full".p(), c"long".p(), c"medium".p(), c"short".p()]),
                );
                option(
                    props.p(),
                    string_view::of(c"timeStyle"),
                    initializer_list::of(&[c"full".p(), c"long".p(), c"medium".p(), c"short".p()]),
                );
            } else {
                option(
                    props.p(),
                    string_view::of(c"weekday"),
                    initializer_list::of(&[c"long".p(), c"short".p(), c"narrow".p()]),
                );
                option(props.p(), string_view::of(c"hour"), initializer_list::of(&[c"numeric".p(), c"2-digit".p()]));
                option(
                    props.p(),
                    string_view::of(c"era"),
                    initializer_list::of(&[c"long".p(), c"short".p(), c"narrow".p()]),
                );
                if r.coin() {
                    props.push_back_move(
                        prop(
                            t,
                            string_view::of(c"fractionalSecondDigits"),
                            num(t, 1usize.wrapping_add(r.index(3)) as f64).cast(),
                        )
                        .cast(),
                    );
                }
            }
            option(
                props.p(),
                string_view::of(c"timeZone"),
                initializer_list::of(&[
                    c"UTC".p(),
                    c"Asia/Kolkata".p(),
                    c"America/New_York".p(),
                    c"Europe/Berlin".p(),
                    c"Pacific/Chatham".p(),
                ]),
            );
            if r.coin() {
                option(
                    props.p(),
                    string_view::of(c"calendar"),
                    initializer_list::of(&[
                        c"gregory".p(),
                        c"islamic".p(),
                        c"hebrew".p(),
                        c"japanese".p(),
                        c"chinese".p(),
                        c"ethiopic".p(),
                    ]),
                );
            }
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<7>(Ptr::new(rt::literal(b"format\0")), DATE_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<14>(Ptr::new(rt::literal(b"formatToParts\0")), DATE_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<12>(Ptr::new(rt::literal(b"formatRange\0")), TWO_DATES),
                pair::with_u1_i8_gen_intl_ops_enum::<19>(Ptr::new(rt::literal(b"formatRangeToParts\0")), TWO_DATES),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        2 => {
            ctor = string_view::of(c"Collator");
            option(
                props.p(),
                string_view::of(c"sensitivity"),
                initializer_list::of(&[c"base".p(), c"accent".p(), c"case".p(), c"variant".p()]),
            );
            if r.coin() {
                props.push_back_move(prop(t, string_view::of(c"numeric"), bool_(t, r.coin()).cast()).cast());
                option(
                    props.p(),
                    string_view::of(c"caseFirst"),
                    initializer_list::of(&[c"upper".p(), c"lower".p(), c"false".p()]),
                );
            }
            option(props.p(), string_view::of(c"usage"), initializer_list::of(&[c"sort".p(), c"search".p()]));
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<8>(Ptr::new(rt::literal(b"compare\0")), TWO_STRINGS),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        3 => {
            ctor = string_view::of(c"PluralRules");
            option(props.p(), string_view::of(c"type"), initializer_list::of(&[c"cardinal".p(), c"ordinal".p()]));
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<7>(Ptr::new(rt::literal(b"select\0")), NUMBER_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<12>(Ptr::new(rt::literal(b"selectRange\0")), TWO_NUMBERS),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        4 => {
            ctor = string_view::of(c"RelativeTimeFormat");
            option(props.p(), string_view::of(c"numeric"), initializer_list::of(&[c"always".p(), c"auto".p()]));
            option(
                props.p(),
                string_view::of(c"style"),
                initializer_list::of(&[c"long".p(), c"short".p(), c"narrow".p()]),
            );
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<7>(Ptr::new(rt::literal(b"format\0")), UNIT),
                pair::with_u1_i8_gen_intl_ops_enum::<14>(Ptr::new(rt::literal(b"formatToParts\0")), UNIT),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        5 => {
            ctor = string_view::of(c"ListFormat");
            option(
                props.p(),
                string_view::of(c"type"),
                initializer_list::of(&[c"conjunction".p(), c"disjunction".p(), c"unit".p()]),
            );
            option(
                props.p(),
                string_view::of(c"style"),
                initializer_list::of(&[c"long".p(), c"short".p(), c"narrow".p()]),
            );
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<7>(Ptr::new(rt::literal(b"format\0")), STRING_LIST),
                pair::with_u1_i8_gen_intl_ops_enum::<14>(Ptr::new(rt::literal(b"formatToParts\0")), STRING_LIST),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        6 => {
            ctor = string_view::of(c"DisplayNames");
            option(
                props.p(),
                string_view::of(c"type"),
                initializer_list::of(&[
                    c"region".p(),
                    c"language".p(),
                    c"script".p(),
                    c"currency".p(),
                    c"calendar".p(),
                    c"dateTimeField".p(),
                ]),
            );
            option(props.p(), string_view::of(c"fallback"), initializer_list::of(&[c"code".p(), c"none".p()]));
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<3>(Ptr::new(rt::literal(b"of\0")), STRING_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        7 => {
            ctor = string_view::of(c"Segmenter");
            option(
                props.p(),
                string_view::of(c"granularity"),
                initializer_list::of(&[c"grapheme".p(), c"word".p(), c"sentence".p()]),
            );
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<8>(Ptr::new(rt::literal(b"segment\0")), STRING_ARG),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        8 => {
            ctor = string_view::of(c"DurationFormat");
            option(
                props.p(),
                string_view::of(c"style"),
                initializer_list::of(&[c"long".p(), c"short".p(), c"narrow".p(), c"digital".p()]),
            );
            methods.assign_initializer_list_string_view(initializer_list::of(&[
                pair::with_u1_i8_gen_intl_ops_enum::<7>(Ptr::new(rt::literal(b"format\0")), NONE),
                pair::with_u1_i8_gen_intl_ops_enum::<14>(Ptr::new(rt::literal(b"formatToParts\0")), NONE),
                pair::with_u1_i8_gen_intl_ops_enum::<16>(Ptr::new(rt::literal(b"resolvedOptions\0")), NONE),
            ]));
        }
        _ => {
            // Primitive methods that take locales and options.
            let v: Ptr<Expression> = match r.index(4) {
                0 => call_method(
                    t,
                    number(),
                    string_view::of(c"toLocaleString"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                            locale(),
                        ])))
                        .0,
                    ),
                )
                .cast(),
                1 => call_method(
                    t,
                    date(),
                    string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"toLocaleDateString".p(),
                        c"toLocaleTimeString".p(),
                    ]))),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                            locale(),
                        ])))
                        .0,
                    ),
                )
                .cast(),
                2 => call_method(
                    t,
                    string(),
                    string_view::of(c"localeCompare"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                            string(),
                            locale(),
                        ])))
                        .0,
                    ),
                )
                .cast(),
                _ => call_method(
                    t,
                    string(),
                    string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"toLocaleUpperCase".p(),
                        c"toLocaleLowerCase".p(),
                    ]))),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                            locale(),
                        ])))
                        .0,
                    ),
                )
                .cast(),
            };
            cg.declare_maybe_guarded(
                out,
                v,
                js_type::UNKNOWN,
                string_view::of(c"loc"),
                INTL_OPS_GUARD_CHANCE.p().call(),
            );
            return true;
        }
    }
    // const f = new Intl.X(locales, {...});
    let construct = make(
        t,
        member(t, id(t, string_view::of(c"Intl")).cast(), ctor).cast(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                locale(),
                object(t, Ptr::to(&mut rt::scoped(vector::new_move(props.p())).0)).cast(),
            ])))
            .0,
        ),
    )
    .cast::<Expression>();
    let decl = cg.declare(construct, js_type::OBJECT, string_view::of(c"intl"));
    push(out, decl);
    let name =
        (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target).cast_mut::<Identifier>().name;
    let calls: i32 = 1i32.wrapping_add(r.index(INTL_OPS_MAX_CALLS.p().as_int() as usize) as i32);
    for _ in 0..calls {
        let method = methods.index_mut(r.index(methods.size()));
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        match method.second as GenIntlOpsEnum {
            NUMBER_ARG => {
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[if r.chance(0.2) {
                    cg.bigint()
                } else {
                    number()
                }]));
            }
            STRING_ARG => {
                let mut t_2 = rt::room!([Ptr<i8>; 7]);
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[if r.chance(0.5) {
                    str_(string_view::from_value(r.pick_initializer_list(initializer_list::<Ptr<i8>>::of({
                        t_2 = [
                            c"US".p(),
                            c"de".p(),
                            c"Latn".p(),
                            c"EUR".p(),
                            c"gregory".p(),
                            c"era".p(),
                            c"áb😀c d.".p(),
                        ];
                        t_2.p().raw()
                    }))))
                } else {
                    string()
                }]));
            }
            DATE_ARG => {
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[date()]));
            }
            TWO_NUMBERS => {
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[number(), number()]));
            }
            TWO_DATES => {
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[date(), date()]));
            }
            TWO_STRINGS => {
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[string(), string()]));
            }
            STRING_LIST => {
                args.assign_initializer_list(initializer_list::of(&[array(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                            string(),
                            string(),
                            str_(string_view::of(c"x")),
                        ])))
                        .0,
                    ),
                )
                .cast()]));
            }
            UNIT => {
                args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                    number(),
                    str_(string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"second".p(),
                        c"minutes".p(),
                        c"day".p(),
                        c"quarter".p(),
                        c"years".p(),
                    ])))),
                ]));
            }
            _ => {
                if eq(ctor, string_view::of(c"DurationFormat"))
                    && !eq(method.first, string_view::of(c"resolvedOptions"))
                {
                    args.assign_initializer_list(initializer_list::of(&[object(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                prop(t, string_view::of(c"hours"), num(t, r.index(30) as f64).cast()).cast(),
                                prop(t, string_view::of(c"minutes"), number()).cast(),
                            ])))
                            .0,
                        ),
                    )
                    .cast()]));
                }
            }
        }
        let mut call =
            call_method(t, id(t, name).cast(), method.first, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0))
                .cast::<Expression>();
        if eq(method.first, string_view::of(c"segment")) && r.coin() {
            call = array(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(t, call).cast()]))).0,
                ),
            )
            .cast(); // iterate the segments
        }
        cg.declare_maybe_guarded(out, call, js_type::UNKNOWN, string_view::of(c"r"), INTL_OPS_GUARD_CHANCE.p().call());
    }
    true
}

pub unsafe fn gen_intl_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_intl_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static GEN_INTL_OPS_LOCALES: rt::Const<[Ptr<i8>; 22]> = rt::Const::new([
    Ptr::new(c"en".as_ptr()),
    Ptr::new(c"en-US".as_ptr()),
    Ptr::new(c"de-DE".as_ptr()),
    Ptr::new(c"fr-CA".as_ptr()),
    Ptr::new(c"ja-JP".as_ptr()),
    Ptr::new(c"zh-Hant-TW".as_ptr()),
    Ptr::new(c"ar-EG".as_ptr()),
    Ptr::new(c"he-IL".as_ptr()),
    Ptr::new(c"th-TH-u-nu-thai".as_ptr()),
    Ptr::new(c"hi-IN".as_ptr()),
    Ptr::new(c"ru".as_ptr()),
    Ptr::new(c"tr".as_ptr()),
    Ptr::new(c"und".as_ptr()),
    Ptr::new(c"en-u-ca-buddhist".as_ptr()),
    Ptr::new(c"de-u-co-phonebk".as_ptr()),
    Ptr::new(c"es-419".as_ptr()),
    Ptr::new(c"sr-Latn-RS".as_ptr()),
    Ptr::new(c"pt-BR".as_ptr()),
    Ptr::new(c"ko-KR".as_ptr()),
    Ptr::new(c"fa-IR-u-nu-arabext".as_ptr()),
    Ptr::new(c"ja-JP-u-ca-japanese".as_ptr()),
    Ptr::new(c"en-GB-u-hc-h23".as_ptr()),
]);

pub type GenIntlOpsEnum = u32;
pub const NUMBER_ARG: GenIntlOpsEnum = 0;
pub const STRING_ARG: GenIntlOpsEnum = 1;
pub const DATE_ARG: GenIntlOpsEnum = 2;
pub const TWO_NUMBERS: GenIntlOpsEnum = 3;
pub const TWO_DATES: GenIntlOpsEnum = 4;
pub const TWO_STRINGS: GenIntlOpsEnum = 5;
pub const STRING_LIST: GenIntlOpsEnum = 6;
pub const NONE: GenIntlOpsEnum = 7;
pub const UNIT: GenIntlOpsEnum = 8;

pub static TYPED_ARRAY_OPS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_array_ops_max_args() {
    TYPED_ARRAY_OPS_MAX_ARGS.p().construct(
        string_view::of(c"generators.TypedArrayOps.max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to a typed array method"),
    );
}

pub unsafe fn gen_typed_array_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut ta = cg.variable(js_type::TYPED_ARRAY);
    if ta.is_null() {
        let ctor = cg.construct(js_type::TYPED_ARRAY);
        if ctor.is_null() {
            return false;
        }
        let decl = cg.declare(ctor, js_type::TYPED_ARRAY, string_view::of(c"ta"));
        push(out, decl);
        ta = id(
            t,
            (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target)
                .cast_mut::<Identifier>()
                .name,
        );
    }
    let a = id(t, ta.name);
    rt::scoped!(
        vector<Ptr<i8>, allocator<Ptr<i8>>>,
        all_kinds = vector::from_initializer_list(initializer_list::of(&[
            c"Uint8Array".p(),
            c"Uint8ClampedArray".p(),
            c"Int8Array".p(),
            c"Uint16Array".p(),
            c"Int16Array".p(),
            c"Uint32Array".p(),
            c"Int32Array".p(),
            c"Float32Array".p(),
            c"Float64Array".p(),
            c"BigInt64Array".p(),
            c"BigUint64Array".p()
        ]))
    );
    if !cg.env().global(string_view::of(c"Float16Array")).is_null() {
        all_kinds.push_back_move(c"Float16Array".p());
    }
    let random_kind = *r.pick_mut(all_kinds.p());
    match r.index(8) {
        0 => {
            push(
                out,
                cg.stmt(
                    assign(t, index(t, a.cast(), cg.integer()).cast(), cg.value(js_type::NUMBER, 1), AssignOp::Assign)
                        .cast(),
                ),
            );
        }
        1 => {
            push(out, cg.declare(index(t, a.cast(), cg.integer()).cast(), js_type::NUMBER, string_view::of(c"v")));
        }
        2 => {
            push(
                out,
                cg.stmt(
                    native(
                        t,
                        string_view::of(c"ArrayBufferDetach"),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[member(
                                t,
                                a.cast(),
                                string_view::of(c"buffer"),
                            )
                            .cast()])))
                            .0,
                        ),
                    )
                    .cast(),
                ),
            );
        }
        3 => {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            push(
                out,
                cg.declare(
                    call_method(
                        t,
                        a.cast(),
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"fill".p(),
                            c"map".p(),
                            c"sort".p(),
                        ]))),
                        {
                            cg.arguments_i32(t_2.p(), 0, TYPED_ARRAY_OPS_MAX_ARGS.p().as_int());
                            t_2.live()
                        },
                    )
                    .cast(),
                    js_type::UNKNOWN,
                    string_view::of(c"v"),
                ),
            );
        }
        4 => {
            // original new from buffer, modified to use all kinds
            push(
                out,
                cg.declare(
                    make(
                        t,
                        id(t, string_view::from_value(random_kind)).cast(),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[member(
                                t,
                                a.cast(),
                                string_view::of(c"buffer"),
                            )
                            .cast()])))
                            .0,
                        ),
                    )
                    .cast(),
                    js_type::TYPED_ARRAY,
                    string_view::of(c"ta"),
                ),
            );
        }
        5 => {
            // set with another typed array or plain array
            let source: Ptr<Expression> =
                if r.coin() { cg.value(js_type::ARRAY, 1) } else { cg.value(js_type::TYPED_ARRAY, 1) };
            push(
                out,
                cg.stmt(
                    call_method(
                        t,
                        a.cast(),
                        string_view::of(c"set"),
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[source]))).0),
                    )
                    .cast(),
                ),
            );
        }
        6 => {
            // constructors from another typed array, from, of, subarray, slice across
            // element kinds
            let op = r.pick_initializer_list(initializer_list::of(&[
                c"from".p(),
                c"of".p(),
                c"subarray".p(),
                c"slice".p(),
                c"constructor".p(),
            ]));
            if eq(string_view::from_value(op), string_view::of(c"constructor")) {
                push(
                    out,
                    cg.declare(
                        make(
                            t,
                            id(t, string_view::from_value(random_kind)).cast(),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[a.cast()]))).0,
                            ),
                        )
                        .cast(),
                        js_type::TYPED_ARRAY,
                        string_view::of(c"ta"),
                    ),
                );
            } else if eq(string_view::from_value(op), string_view::of(c"from"))
                || eq(string_view::from_value(op), string_view::of(c"of"))
            {
                let arg: Ptr<Expression> = if eq(string_view::from_value(op), string_view::of(c"from")) {
                    a.cast()
                } else {
                    spread(t, a.cast()).cast()
                };
                push(
                    out,
                    cg.declare(
                        call_method(
                            t,
                            id(t, string_view::from_value(random_kind)).cast(),
                            string_view::from_value(op),
                            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arg]))).0),
                        )
                        .cast(),
                        js_type::TYPED_ARRAY,
                        string_view::of(c"ta"),
                    ),
                );
            } else {
                // subarray, slice
                push(
                    out,
                    cg.declare(
                        call_method(
                            t,
                            a.cast(),
                            string_view::from_value(op),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    cg.integer(),
                                    cg.integer(),
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                        js_type::UNKNOWN,
                        string_view::of(c"v"),
                    ),
                );
            }
        }
        _ => {
            push(
                out,
                cg.declare(
                    member(
                        t,
                        a.cast(),
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"length".p(),
                            c"byteLength".p(),
                            c"byteOffset".p(),
                            c"buffer".p(),
                        ]))),
                    )
                    .cast(),
                    js_type::UNKNOWN,
                    string_view::of(c"v"),
                ),
            );
        }
    }
    true
}

pub unsafe fn gen_typed_array_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_typed_array_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static FROZEN_ARRAY_OPS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_frozen_array_ops_max_args() {
    FROZEN_ARRAY_OPS_MAX_ARGS.p().construct(
        string_view::of(c"generators.FrozenArrayOps.max_args"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to a frozen array method"),
    );
}

pub unsafe fn gen_frozen_array_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let arr = cg.array_literal(1);
    let sealed_or_frozen = call_method(
        t,
        id(t, string_view::of(c"Object")).cast(),
        if r.coin() { string_view::of(c"freeze") } else { string_view::of(c"seal") },
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arr]))).0),
    )
    .cast::<Expression>();
    let decl = cg.declare(sealed_or_frozen, js_type::ARRAY, string_view::of(c"farr"));
    push(out, decl);
    let a = id(
        t,
        (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target).cast_mut::<Identifier>().name,
    );
    match r.index(3) {
        0 => {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            push(
                out,
                cg.declare(
                    call_method(
                        t,
                        a.cast(),
                        string_view::from_value(
                            r.pick_initializer_list(initializer_list::of(&[c"includes".p(), c"indexOf".p()])),
                        ),
                        {
                            cg.arguments_i32(t_2.p(), 1, 2);
                            t_2.live()
                        },
                    )
                    .cast(),
                    js_type::UNKNOWN,
                    string_view::of(c"v"),
                ),
            );
        }
        1 => {
            let a_2 = string_view::of(c"concat");
            rt::object!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                t_2 = cg.arguments_i32(1, FROZEN_ARRAY_OPS_MAX_ARGS.p().as_int())
            );
            push(out, cg.declare(call_method(t, a.cast(), a_2, t_2).cast(), js_type::UNKNOWN, string_view::of(c"v")));
        }
        _ => {
            let obj = object(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        prop_expression(
                            t,
                            member(t, id(t, string_view::of(c"Symbol")).cast(), string_view::of(c"isConcatSpreadable"))
                                .cast(),
                            bool_(t, r.coin()).cast(),
                            true,
                        )
                        .cast(),
                        prop(t, string_view::of(c"length"), cg.integer()).cast(),
                        prop(t, string_view::of(c"0"), cg.value(js_type::UNKNOWN, 1)).cast(),
                    ])))
                    .0,
                ),
            )
            .cast::<Expression>();
            push(
                out,
                cg.declare(
                    call_method(
                        t,
                        a.cast(),
                        string_view::of(c"concat"),
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[obj]))).0),
                    )
                    .cast(),
                    js_type::UNKNOWN,
                    string_view::of(c"v"),
                ),
            );
        }
    }
    true
}

pub unsafe fn gen_frozen_array_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_frozen_array_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static TEMPORAL_OPS_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_temporal_ops_max_calls() {
    TEMPORAL_OPS_MAX_CALLS.p().construct(
        string_view::of(c"generators.TemporalOps.max_calls"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most method calls on the Temporal object after its construction"),
    );
}

pub static TEMPORAL_OPS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_temporal_ops_guard_chance() {
    TEMPORAL_OPS_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.TemporalOps.guard_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a call is wrapped in try/catch (values from the program can make it throw)"),
    );
}

pub unsafe fn gen_temporal_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let create_temporal = move |ctor: Ptr<i8>| -> Ptr<Expression> {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        if eq(string_view::from_value(ctor), string_view::of(c"PlainDate")) {
            args.assign_initializer_list(initializer_list::of(&[
                num(t, 2023.0).cast(),
                num(t, r.range(1, 13) as f64).cast(),
                num(t, r.range(1, 29) as f64).cast(),
            ]));
        } else if eq(string_view::from_value(ctor), string_view::of(c"PlainTime")) {
            args.assign_initializer_list(initializer_list::of(&[
                num(t, r.range(0, 24) as f64).cast(),
                num(t, r.range(0, 60) as f64).cast(),
                num(t, r.range(0, 60) as f64).cast(),
            ]));
        } else if eq(string_view::from_value(ctor), string_view::of(c"PlainDateTime")) {
            args.assign_initializer_list(initializer_list::of(&[
                num(t, 2023.0).cast(),
                num(t, r.range(1, 13) as f64).cast(),
                num(t, r.range(1, 29) as f64).cast(),
                num(t, r.range(0, 24) as f64).cast(),
            ]));
        } else if eq(string_view::from_value(ctor), string_view::of(c"ZonedDateTime")) {
            args.assign_initializer_list(initializer_list::of(&[
                bigint(t, string_view::of(c"123456789")).cast(),
                str_(t, string_view::of(c"UTC")).cast(),
            ]));
        } else if eq(string_view::from_value(ctor), string_view::of(c"Instant")) {
            args.assign_initializer_list(initializer_list::of(&[bigint(t, string_view::of(c"123456789")).cast()]));
        } else if eq(string_view::from_value(ctor), string_view::of(c"Duration")) {
            args.assign_initializer_list(initializer_list::of(&[
                num(t, r.range(0, 11) as f64).cast(),
                num(t, r.range(0, 11) as f64).cast(),
            ]));
        }
        make(
            t,
            member(t, id(t, string_view::of(c"Temporal")).cast(), string_view::from_value(ctor)).cast(),
            Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
        )
        .cast()
    };
    let mut ctors: [Ptr<i8>; 6] = [
        c"PlainDate".p(),
        c"PlainTime".p(),
        c"PlainDateTime".p(),
        c"ZonedDateTime".p(),
        c"Instant".p(),
        c"Duration".p(),
    ];
    let ctor = *ctors.p().cast::<Ptr<i8>>().add(r.index(rt::len(ctors.p())));
    let construct: Ptr<Expression> = create_temporal(ctor);
    let decl = cg.declare(construct, js_type::OBJECT, string_view::of(c"temp"));
    push(out, decl);
    let a = id(
        t,
        (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target).cast_mut::<Identifier>().name,
    );
    let calls: i32 = 1i32.wrapping_add(r.index(TEMPORAL_OPS_MAX_CALLS.p().as_int() as usize) as i32);
    for _ in 0..calls {
        rt::scoped!(
            vector<Ptr<i8>, allocator<Ptr<i8>>>,
            all_methods = vector::from_initializer_list(initializer_list::of(&[
                c"add".p(),
                c"subtract".p(),
                c"with".p(),
                c"round".p(),
                c"compare".p(),
                c"toString".p()
            ]))
        );
        if !eq(string_view::from_value(ctor), string_view::of(c"Duration")) {
            all_methods.push_back_move(c"since".p());
            all_methods.push_back_move(c"until".p());
        }
        let method = *r.pick_mut(all_methods.p());
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        if eq(string_view::from_value(method), string_view::of(c"compare")) {
            args.assign_initializer_list(initializer_list::of(&[a.cast(), create_temporal(ctor)]));
            let call = call_method(
                t,
                member(t, id(t, string_view::of(c"Temporal")).cast(), string_view::from_value(ctor)).cast(),
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast::<Expression>();
            cg.declare_maybe_guarded(
                out,
                call,
                js_type::NUMBER,
                string_view::of(c"r"),
                TEMPORAL_OPS_GUARD_CHANCE.p().call(),
            );
        } else if eq(string_view::from_value(method), string_view::of(c"toString")) {
            if r.coin() {
                args.assign_initializer_list(initializer_list::of(&[object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"fractionalSecondDigits"),
                            str_(t, string_view::of(c"auto")).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast()]));
            }
            let call = call_method(
                t,
                a.cast(),
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast::<Expression>();
            cg.declare_maybe_guarded(
                out,
                call,
                js_type::STRING,
                string_view::of(c"r"),
                TEMPORAL_OPS_GUARD_CHANCE.p().call(),
            );
        } else if eq(string_view::from_value(method), string_view::of(c"with")) {
            if eq(string_view::from_value(ctor), string_view::of(c"PlainDate"))
                || eq(string_view::from_value(ctor), string_view::of(c"PlainDateTime"))
                || eq(string_view::from_value(ctor), string_view::of(c"ZonedDateTime"))
            {
                args.assign_initializer_list(initializer_list::of(&[object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"year"),
                            num(t, 2024.0).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast()]));
            } else if eq(string_view::from_value(ctor), string_view::of(c"PlainTime")) {
                args.assign_initializer_list(initializer_list::of(&[object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"hour"),
                            num(t, 12.0).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast()]));
            } else if eq(string_view::from_value(ctor), string_view::of(c"Duration")) {
                args.assign_initializer_list(initializer_list::of(&[object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"hours"),
                            num(t, 5.0).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast()]));
            } else {
                args.assign_initializer_list(initializer_list::of(&[a.cast()]));
            }
            let call = call_method(
                t,
                a.cast(),
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast::<Expression>();
            cg.declare_maybe_guarded(
                out,
                call,
                js_type::UNKNOWN,
                string_view::of(c"r"),
                TEMPORAL_OPS_GUARD_CHANCE.p().call(),
            );
        } else if eq(string_view::from_value(method), string_view::of(c"add"))
            || eq(string_view::from_value(method), string_view::of(c"subtract"))
        {
            args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[create_temporal(c"Duration".p())]));
            let call = call_method(
                t,
                a.cast(),
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast::<Expression>();
            cg.declare_maybe_guarded(
                out,
                call,
                js_type::UNKNOWN,
                string_view::of(c"r"),
                TEMPORAL_OPS_GUARD_CHANCE.p().call(),
            );
        } else if eq(string_view::from_value(method), string_view::of(c"since"))
            || eq(string_view::from_value(method), string_view::of(c"until"))
        {
            args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[create_temporal(ctor)]));
            let call = call_method(
                t,
                a.cast(),
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast::<Expression>();
            cg.declare_maybe_guarded(
                out,
                call,
                js_type::UNKNOWN,
                string_view::of(c"r"),
                TEMPORAL_OPS_GUARD_CHANCE.p().call(),
            );
        } else {
            // round
            if eq(string_view::from_value(ctor), string_view::of(c"PlainDate")) {
                args.assign_initializer_list(initializer_list::of(&[object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"smallestUnit"),
                            str_(t, string_view::of(c"day")).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast()]));
            } else {
                args.assign_initializer_list(initializer_list::of(&[object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"smallestUnit"),
                            str_(t, string_view::of(c"second")).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast()]));
            }
            let call = call_method(
                t,
                a.cast(),
                string_view::from_value(method),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast::<Expression>();
            cg.declare_maybe_guarded(
                out,
                call,
                js_type::UNKNOWN,
                string_view::of(c"r"),
                TEMPORAL_OPS_GUARD_CHANCE.p().call(),
            );
        }
    }
    true
}

pub unsafe fn gen_temporal_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_temporal_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static MAP_SET_OPS_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_set_ops_max_ops() {
    MAP_SET_OPS_MAX_OPS.p().construct(
        string_view::of(c"generators.MapSetOps.max_ops"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most set/get/has/delete operations on the map or set"),
    );
}

pub unsafe fn gen_map_set_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let map = r.coin();
    let mut m = cg.variable(if map { js_type::MAP } else { js_type::SET });
    if m.is_null() {
        let decl = cg.declare(
            make(
                t,
                id(t, if map { string_view::of(c"Map") } else { string_view::of(c"Set") }).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            if map { js_type::MAP } else { js_type::SET },
            if map { string_view::of(c"map") } else { string_view::of(c"set") },
        );
        push(out, decl);
        m = id(
            t,
            (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target)
                .cast_mut::<Identifier>()
                .name,
        );
    }
    let n: i32 = 1i32.wrapping_add(r.small_count(MAP_SET_OPS_MAX_OPS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..n {
        let o = id(t, m.name);
        if map {
            match r.index(4) {
                0 => {
                    push(
                        out,
                        cg.stmt(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"set"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1),
                                        cg.value(js_type::UNKNOWN, 1),
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                        ),
                    );
                }
                1 => {
                    push(
                        out,
                        cg.declare(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"get"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1)
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                            js_type::UNKNOWN,
                            string_view::of(c"v"),
                        ),
                    );
                }
                2 => {
                    push(
                        out,
                        cg.stmt(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"delete"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1)
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                        ),
                    );
                }
                _ => {
                    push(
                        out,
                        cg.declare(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"has"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1)
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                            js_type::BOOLEAN,
                            string_view::of(c"b"),
                        ),
                    );
                }
            }
        } else {
            match r.index(3) {
                0 => {
                    push(
                        out,
                        cg.stmt(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"add"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1)
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                        ),
                    );
                }
                1 => {
                    push(
                        out,
                        cg.stmt(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"delete"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1)
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                        ),
                    );
                }
                _ => {
                    push(
                        out,
                        cg.declare(
                            call_method(
                                t,
                                o.cast(),
                                string_view::of(c"has"),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        cg.value(js_type::UNKNOWN, 1)
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                            js_type::BOOLEAN,
                            string_view::of(c"b"),
                        ),
                    );
                }
            }
        }
    }
    true
}

pub unsafe fn gen_map_set_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_map_set_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_arguments_use(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let v: Ptr<Expression> = match r.index(3) {
        0 => member(t, id(t, string_view::of(c"arguments")).cast(), string_view::of(c"length")).cast(),
        1 => index(t, id(t, string_view::of(c"arguments")).cast(), cg.integer()).cast(),
        _ => array(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(
                    t,
                    id(t, string_view::of(c"arguments")).cast(),
                )
                .cast()])))
                .0,
            ),
        )
        .cast(),
    };
    push(out, cg.declare(v, js_type::UNKNOWN, string_view::of(c"v")));
    true
}

pub unsafe fn gen_arguments_use_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_arguments_use(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_this_use(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.coin() {
        push(out, cg.declare(cg.property(this_(t).cast()), js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        let mut name = cg.property_name();
        if eq(name, string_view::of(c"__proto__")) {
            name = string_view::of(c"x");
        }
        push(
            out,
            cg.stmt(
                assign(
                    t,
                    cg.property_with_name(this_(t).cast(), name),
                    cg.value(js_type::UNKNOWN, 1),
                    AssignOp::Assign,
                )
                .cast(),
            ),
        );
    }
    true
}

pub unsafe fn gen_this_use_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_this_use(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static EVAL_EXPLICIT_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_explicit_strict_chance() {
    EVAL_EXPLICIT_STRICT_CHANCE.p().construct(
        string_view::of(c"generators.Eval.explicit_strict_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"chance to explicitly prepend 'use strict' to the eval snippet"),
    );
}

pub unsafe fn gen_eval(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    // Indirect and direct eval of small snippets.
    rt::scoped!(
        vector<Ptr<i8>, allocator<Ptr<i8>>>,
        snippets = vector::from_initializer_list(initializer_list::of(&[
            c"1+1".p(),
            c"this".p(),
            c"typeof x".p(),
            c"[]".p(),
            c"({})".p(),
            c"new Array(3)".p(),
            c"undefined".p()
        ]))
    );
    if !ctx.syntax.strict {
        snippets.push_back_move(c"var a=1; a;".p());
        snippets.push_back_move(c"function f(){return 2;} f();".p());
    }
    let snippet = *r.pick_mut(snippets.p());
    let mut callee = id(t, string_view::of(c"eval")).cast::<Expression>();
    if r.coin() {
        callee = seq(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(t, 0.0).cast(), callee]))).0,
            ),
        )
        .cast(); // indirect
    }
    let mut arg = str_(t, string_view::from_value(snippet)).cast::<Expression>();
    let mut use_strict = r.chance(EVAL_EXPLICIT_STRICT_CHANCE.p().call());
    // if we added sloppy mode snippets, make sure we don't accidentally
    // strict-ify them
    if eq(string_view::from_value(snippet), string_view::of(c"var a=1; a;"))
        || eq(string_view::from_value(snippet), string_view::of(c"function f(){return 2;} f();"))
    {
        use_strict = false;
    }
    if use_strict {
        arg = binary(t, BinaryOp::Add, str_(t, string_view::of(c"'use strict'; ")).cast(), arg).cast();
    }
    push(
        out,
        cg.declare(
            call(t, callee, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arg]))).0))
                .cast(),
            js_type::UNKNOWN,
            string_view::of(c"v"),
        ),
    );
    true
}

pub unsafe fn gen_eval_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_eval(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static CLOSURE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_closure_max_statements() {
    CLOSURE_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.Closure.max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in the arrow body before the update of the captured variable"),
    );
}

pub static CLOSURE_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_closure_max_calls() {
    CLOSURE_MAX_CALLS.p().construct(
        string_view::of(c"generators.Closure.max_calls"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most calls of the closure after it is declared"),
    );
}

pub unsafe fn gen_closure(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    // let v = 0; const f = () => v++; f(); f();
    let decl = cg.declare(cg.value(js_type::NUMBER, 1), js_type::NUMBER, string_view::of(c"v"));
    push(out, decl);
    let captured =
        (*(*(*decl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target).cast_mut::<Identifier>().name;
    (*decl).cast_mut::<VariableDeclaration>().m().declaration_kind = VariableKind::Let;
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if eq(v.name, captured) {
            v.m().is_constant = false;
        }
    }
    rt::object!(GenContext, nested = ctx.nested(true, true, false, false));
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(CLOSURE_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    body.push_back_move(
        inner.stmt(
            assign(t, id(t, captured).cast(), inner.value(js_type::NUMBER, 1), CodeGen::random_compound_assign_op(r))
                .cast(),
        ),
    );
    body.push_back_move(return_(t, id(t, captured).cast()).cast());
    let fdecl = cg.declare(
        arrow(
            t,
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            false,
        )
        .cast(),
        js_type::FUNCTION,
        string_view::of(c"f"),
    );
    push(out, fdecl);
    let f =
        (*(*(*fdecl).cast_mut::<VariableDeclaration>().declarations.index_mut(0)).target).cast_mut::<Identifier>().name;
    let calls: i32 = 1i32.wrapping_add(r.small_count(CLOSURE_MAX_CALLS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..calls {
        push(
            out,
            cg.stmt(
                call(
                    t,
                    id(t, f).cast(),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast(),
            ),
        );
    }
    true
}

pub unsafe fn gen_closure_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_closure(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- stress patterns
// ------------------------------------------------------------------
//
// Each generator below builds a situation that V8 regressions keep coming
// back to; all are parameterized over the visible values and random counts,
// none reproduces a particular test.

pub static RECURSION_UNBOUNDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_unbounded_chance() {
    RECURSION_UNBOUNDED_CHANCE.p().construct(
        string_view::of(c"generators.Recursion.unbounded_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the recursion has no depth guard and ends in a caught stack overflow"),
    );
}

pub static RECURSION_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_max_depth() {
    RECURSION_MAX_DEPTH.p().construct(
        string_view::of(c"generators.Recursion.max_depth"),
        5e03,
        1.0,
        1e05,
        string_view::of(c"largest depth guard of a bounded recursion"),
    );
}

pub static RECURSION_CONSTRUCTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_constructor_chance() {
    RECURSION_CONSTRUCTOR_CHANCE.p().construct(
        string_view::of(c"generators.Recursion.constructor_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(
            c"probability that the recursive function is a constructor recursing through new this.constructor()",
        ),
    );
}

pub static RECURSION_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_max_statements() {
    RECURSION_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.Recursion.max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most generated statements executed at every level of the recursion"),
    );
}

/// A function that calls itself under try/catch, until a depth guard or until
/// the stack overflows (the range_error is then caught at every level on the
/// way out). Whatever the body does at each level is interrupted at some
/// depth and resumed while unwinding: literals, property definitions and map
/// transitions left half-done there are a classic source of stale state.
pub unsafe fn gen_recursion(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"rec"));
    let depth = ctx.builder.fresh_name(string_view::of(c"d"));
    let unbounded = r.chance(RECURSION_UNBOUNDED_CHANCE.p().call());
    let as_ctor = r.chance(RECURSION_CONSTRUCTOR_CHANCE.p().call());
    rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
    nested.declare(depth, js_type::NUMBER, false);
    let inner = CodeGen::new(nested);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if as_ctor {
        // if (!new.target) return new rec(d);
        body.push_back_move(
            if_(
                t,
                unary(t, UnaryOp::Not, new_target(t).cast()).cast(),
                block(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                            t,
                            make(
                                t,
                                id(t, name).cast(),
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(
                                        t, depth,
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast(),
                Ptr::null(),
            )
            .cast(),
        );
    }
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        level_ = inner.body(nested, r.small_count(RECURSION_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), level_.begin_mut(), level_.end_mut());
    // The recursive call: through the name, or through this.constructor for
    // constructors (which also exercises the prototype chain lookup).
    let callee: Ptr<Expression> = if as_ctor && r.coin() {
        member(t, this_(t).cast(), string_view::of(c"constructor")).cast()
    } else {
        id(t, name).cast()
    };
    let next = binary(t, BinaryOp::Add, id(t, depth).cast(), num(t, 1.0).cast()).cast::<Expression>();
    let call: Ptr<Expression> = if as_ctor {
        make(t, callee, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[next]))).0)).cast()
    } else {
        ast_builder::call(
            t,
            callee,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[next]))).0),
        )
        .cast()
    };
    let guarded = try_(
        t,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(t, call).cast()]))).0),
        ctx.builder.fresh_name(string_view::of(c"e")),
        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
        Ptr::null(),
    )
    .cast::<Statement>();
    if unbounded {
        body.push_back_copy(guarded);
    } else {
        let limit = r.range(1, RECURSION_MAX_DEPTH.p().as_int() as isize) as f64;
        body.push_back_move(
            if_(
                t,
                binary(t, BinaryOp::LessThan, id(t, depth).cast(), num(t, limit).cast()).cast(),
                guarded,
                Ptr::null(),
            )
            .cast(),
        );
    }
    // Statements the body may contain can run after the recursion returns
    // too: a second generated statement after the call keeps the unwinding
    // path busy.
    if r.coin() {
        rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, after = inner.body(nested, 1));
        body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), after.begin_mut(), after.end_mut());
    }
    push(
        out,
        function_decl(
            t,
            name,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[depth]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(name, if as_ctor { js_type::CLASS } else { js_type::FUNCTION }, false);
    // Start it. The top-level call is guarded too: the overflow may happen
    // before the first level installed its handler.
    let start: Ptr<Expression> = if as_ctor {
        make(
            t,
            id(t, name).cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(t, 0.0).cast()]))).0),
        )
        .cast()
    } else {
        ast_builder::call(
            t,
            id(t, name).cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(t, 0.0).cast()]))).0),
        )
        .cast()
    };
    push(
        out,
        try_(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(t, start).cast()]))).0,
            ),
            ctx.builder.fresh_name(string_view::of(c"e")),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_recursion_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_recursion(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static WRAPPER_CHAIN_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrapper_chain_max_length() {
    WRAPPER_CHAIN_MAX_LENGTH.p().construct(
        string_view::of(c"generators.WrapperChain.max_length"),
        5e04,
        1.0,
        1e06,
        string_view::of(c"longest chain built (the length is drawn from a heavy-tailed list capped here)"),
    );
}

pub static WRAPPER_CHAIN_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrapper_chain_optimize_chance() {
    WRAPPER_CHAIN_OPTIMIZE_CHANCE.p().construct(
        string_view::of(c"generators.WrapperChain.optimize_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the consumer of the chain is a function that gets JIT-optimized"),
    );
}

/// A value wrapped around itself N times in a loop (a bound function bound
/// again, an object whose prototype is the previous one, an array or object
/// nested in a new one, a proxy around a proxy, a string appended to), then
/// consumed by an operation that walks the whole chain. Anything that recurses
/// over such a chain (instanceof, call reduction in the optimizing compilers,
/// prototype walks, JSON, string flattening) meets its depth limits here.
pub unsafe fn gen_wrapper_chain(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let w = ctx.builder.fresh_name(string_view::of(c"w"));
    let i = ctx.builder.fresh_name(string_view::of(c"i"));
    let kind = GenWrapperChainKind::from_raw(r.index(6) as u32);
    let seed: Ptr<Expression>;
    let wrap: Ptr<Expression>;
    match kind {
        GenWrapperChainKind::Bind => {
            seed = cg.callable();
            let mut t_2 = rt::room!([Ptr<Expression>; 1]);
            wrap = call_method(
                t,
                id(t, w).cast(),
                string_view::of(c"bind"),
                Ptr::to(
                    &mut rt::scoped(if r.coin() {
                        vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                    } else {
                        t_2 = [cg.value(js_type::UNKNOWN, 1)];
                        vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_2.p().raw()))
                    })
                    .0,
                ),
            )
            .cast();
        }
        GenWrapperChainKind::Proto => {
            seed = cg.object_like();
            wrap = call_method(
                t,
                id(t, string_view::of(c"Object")).cast(),
                string_view::of(c"create"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, w).cast()]))).0),
            )
            .cast();
        }
        GenWrapperChainKind::Array => {
            seed = cg.array_literal(1);
            wrap = array(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, w).cast()]))).0),
            )
            .cast();
        }
        GenWrapperChainKind::Object => {
            let key = cg.property_name();
            seed = cg.object_literal(1);
            wrap = object(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        (if is_identifier_name(key) {
                            prop(t, key, id(t, w).cast())
                        } else {
                            prop_expression(t, str_(t, key).cast(), id(t, w).cast(), /* computed= */ true)
                        })
                        .cast(),
                    ])))
                    .0,
                ),
            )
            .cast();
        }
        GenWrapperChainKind::Proxy => {
            seed = cg.object_like();
            wrap = make(
                t,
                id(t, string_view::of(c"Proxy")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        id(t, w).cast(),
                        object(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0)).cast(),
                    ])))
                    .0,
                ),
            )
            .cast();
        }
        GenWrapperChainKind::String => {
            seed = cg.string();
            wrap = binary(t, BinaryOp::Add, id(t, w).cast(), cg.string()).cast();
        }
    }
    let length = *min(
        GEN_WRAPPER_CHAIN_LENGTHS.p().cast::<f64>().add(r.index(rt::len(GEN_WRAPPER_CHAIN_LENGTHS.p()))),
        Ptr::to(&mut (WRAPPER_CHAIN_MAX_LENGTH.p().as_int() as f64)),
    );
    push(out, let_(t, w, seed).cast());
    ctx.declare(
        w,
        if matches!(kind, GenWrapperChainKind::Bind) {
            js_type::FUNCTION
        } else if matches!(kind, GenWrapperChainKind::String) {
            js_type::STRING
        } else {
            js_type::OBJECT
        },
        false,
    );
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, length).cast(),
            block(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(
                        t,
                        assign(t, id(t, w).cast(), wrap, AssignOp::Assign).cast(),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast(),
        )
        .cast(),
    );
    // A consumer that has to walk the chain.
    let use_: Ptr<Expression> = match kind {
        GenWrapperChainKind::Bind => match r.index(3) {
            0 => binary(t, BinaryOp::Instanceof, cg.value(js_type::OBJECT, 1), id(t, w).cast()).cast(),
            1 => call(
                t,
                id(t, w).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            _ => make(
                t,
                id(t, w).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
        },
        GenWrapperChainKind::Proto | GenWrapperChainKind::Proxy => match r.index(3) {
            0 => cg.property(id(t, w).cast()),
            1 => binary(t, BinaryOp::In, str_(t, cg.property_name()).cast(), id(t, w).cast()).cast(),
            _ => call_method(
                t,
                id(t, string_view::of(c"JSON")).cast(),
                string_view::of(c"stringify"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, w).cast()]))).0),
            )
            .cast(),
        },
        GenWrapperChainKind::Array | GenWrapperChainKind::Object => {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            rt::temp!(t_3, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            if r.coin() {
                let a = id(t, string_view::of(c"JSON")).cast::<Expression>();
                let a_2 = string_view::of(c"stringify");
                *t_2.p().m() = vector::from_initializer_list(initializer_list::of(&[id(t, w).cast()]));
                call_method(t, a, a_2, t_2.live()).cast()
            } else {
                let a = id(t, string_view::of(c"String")).cast::<Expression>();
                *t_3.p().m() = vector::from_initializer_list(initializer_list::of(&[id(t, w).cast()]));
                call(t, a, t_3.live()).cast()
            }
        }
        GenWrapperChainKind::String => {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            if r.coin() {
                let a = id(t, w).cast::<Expression>();
                let a_2 = string_view::of(c"indexOf");
                *t_2.p().m() = vector::from_initializer_list(initializer_list::of(&[cg.string()]));
                call_method(t, a, a_2, t_2.live()).cast()
            } else {
                member(t, id(t, w).cast(), string_view::of(c"length")).cast()
            }
        }
    };
    let guarded_use = try_(
        t,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(t, use_).cast()]))).0),
        ctx.builder.fresh_name(string_view::of(c"e")),
        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
        Ptr::null(),
    )
    .cast::<Statement>();
    if !r.chance(WRAPPER_CHAIN_OPTIMIZE_CHANCE.p().call()) {
        push(out, guarded_use);
        return true;
    }
    // The consumer inside a function the optimizing compiler gets to see
    // (the chain is a constant to it).
    let f = ctx.builder.fresh_name(string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            f,
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[guarded_use]))).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(f, js_type::FUNCTION, false);
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, f).cast()]))).0),
            )
            .cast(),
        ),
    );
    push(
        out,
        cg.stmt(
            call(
                t,
                id(t, f).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
        ),
    );
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"OptimizeFunctionOnNextCall"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, f).cast()]))).0),
            )
            .cast(),
        ),
    );
    push(
        out,
        cg.stmt(
            call(
                t,
                id(t, f).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_wrapper_chain_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_wrapper_chain(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

impl GenWrapperChainKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::String as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GenWrapperChainKind {
    Bind,
    Proto,
    Array,
    Object,
    Proxy,
    String,
}

pub static GEN_WRAPPER_CHAIN_LENGTHS: rt::Const<[f64; 8]> =
    rt::Const::new([1e01, 1e02, 1e03, 1e03, 5e03, 1e04, 2e04, 5e04]);

pub static MANY_PROPERTIES_MAX_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_many_properties_max_count() {
    MANY_PROPERTIES_MAX_COUNT.p().construct(string_view::of(c"generators.ManyProperties.max_count"), 2e03, 1.0, 1e05, string_view::of(c"most properties added (counts are drawn around V8's limits: 1020 descriptors, 1024 fast properties, the dictionary-mode and large-object thresholds)"));
}

/// A loop that gives an object N distinct property names, with N drawn around
/// the points where V8 changes representation (1020 descriptors, 1024 fast
/// properties, dictionary mode beyond, literal boilerplates with ever new
/// names). The name is built from the loop counter, so every iteration brings
/// a name the object has not seen.
pub unsafe fn gen_many_properties(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let o = ctx.builder.fresh_name(string_view::of(c"obj"));
    let i = ctx.builder.fresh_name(string_view::of(c"i"));
    let count = *min(
        GEN_MANY_PROPERTIES_COUNTS.p().cast::<f64>().add(r.index(rt::len(GEN_MANY_PROPERTIES_COUNTS.p()))),
        Ptr::to(&mut (MANY_PROPERTIES_MAX_COUNT.p().as_int() as f64)),
    );
    // "p" + i
    let name = binary(t, BinaryOp::Add, str_(t, cg.property_name()).cast(), id(t, i).cast()).cast::<Expression>();
    let value: Ptr<Expression> = if r.coin() { id(t, i).cast() } else { cg.value(js_type::UNKNOWN, 1) };
    let step: Ptr<Statement> = match r.index(3) {
        0 => {
            // obj["p" + i] = v
            expr_stmt(t, assign(t, index(t, id(t, o).cast(), name).cast(), value, AssignOp::Assign).cast()).cast()
        }
        1 => {
            // Object.defineProperty(obj, "p" + i, {value: v,
            // configurable/enumerable/writable at random})
            expr_stmt(
                t,
                call_method(
                    t,
                    id(t, string_view::of(c"Object")).cast(),
                    string_view::of(c"defineProperty"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            id(t, o).cast(),
                            name,
                            object(
                                t,
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                        prop(t, string_view::of(c"value"), value).cast(),
                                        prop(t, string_view::of(c"configurable"), bool_(t, r.coin()).cast()).cast(),
                                        prop(t, string_view::of(c"enumerable"), bool_(t, r.coin()).cast()).cast(),
                                        prop(t, string_view::of(c"writable"), bool_(t, r.coin()).cast()).cast(),
                                    ])))
                                    .0,
                                ),
                            )
                            .cast(),
                        ])))
                        .0,
                    ),
                )
                .cast(),
            )
            .cast()
        }
        _ => {
            // eval("({" + ("p" + i) + ": 1})"): a literal with a name the parser has
            // never seen
            let text = binary(
                t,
                BinaryOp::Add,
                binary(t, BinaryOp::Add, str_(t, string_view::of(c"({")).cast(), name).cast(),
                str_(t, string_view::of(c": 1})")).cast(),
            )
            .cast::<Expression>();
            expr_stmt(
                t,
                assign(
                    t,
                    id(t, o).cast(),
                    call(
                        t,
                        id(t, string_view::of(c"eval")).cast(),
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[text]))).0),
                    )
                    .cast(),
                    AssignOp::Assign,
                )
                .cast(),
            )
            .cast()
        }
    };
    push(out, let_(t, o, cg.object_like()).cast());
    ctx.declare(o, js_type::OBJECT, false);
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, count).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[step]))).0)).cast(),
        )
        .cast(),
    );
    // Then use the result: a new literal (fresh boilerplate next to the full
    // caches), a property count or a key walk.
    match r.index(3) {
        0 => {
            push(out, cg.declare(cg.object_literal(1), js_type::OBJECT, string_view::of(c"obj")));
        }
        1 => {
            push(
                out,
                cg.declare(
                    member(
                        t,
                        call_method(
                            t,
                            id(t, string_view::of(c"Object")).cast(),
                            string_view::of(c"keys"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(
                                    &[id(t, o).cast()],
                                )))
                                .0,
                            ),
                        )
                        .cast(),
                        string_view::of(c"length"),
                    )
                    .cast(),
                    js_type::NUMBER,
                    string_view::of(c"v"),
                ),
            );
        }
        _ => {
            push(
                out,
                cg.stmt(
                    assign(t, cg.property(id(t, o).cast()), cg.value(js_type::UNKNOWN, 1), AssignOp::Assign).cast(),
                ),
            );
        }
    }
    true
}

pub unsafe fn gen_many_properties_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_many_properties(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static GEN_MANY_PROPERTIES_COUNTS: rt::Const<[f64; 13]> =
    rt::Const::new([8.0, 32.0, 127.0, 128.0, 129.0, 1e03, 1019.0, 1.02e03, 1021.0, 1024.0, 1025.0, 1.1e03, 2e03]);

pub static RETURN_OVERRIDE_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_max_members() {
    RETURN_OVERRIDE_MAX_MEMBERS.p().construct(
        string_view::of(c"generators.ReturnOverride.max_members"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most fields and methods the derived class installs on the receiver"),
    );
}

pub static RETURN_OVERRIDE_PRIVATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_private_chance() {
    RETURN_OVERRIDE_PRIVATE_CHANCE.p().construct(
        string_view::of(c"generators.ReturnOverride.private_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a member is a private (#name) field or method rather than a public field"),
    );
}

pub static RETURN_OVERRIDE_MAX_RECEIVERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_max_receivers() {
    RETURN_OVERRIDE_MAX_RECEIVERS.p().construct(
        string_view::of(c"generators.ReturnOverride.max_receivers"),
        4.0,
        1.0,
        32.0,
        string_view::of(c"most receivers the class is applied to"),
    );
}

pub static RETURN_OVERRIDE_REPEAT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_repeat() {
    RETURN_OVERRIDE_REPEAT.p().construct(
        string_view::of(c"generators.ReturnOverride.repeat"),
        2e01,
        1.0,
        1e03,
        string_view::of(c"iterations of the loop that applies the class and its accessors to the receivers"),
    );
}

pub static RETURN_OVERRIDE_DISCOVERED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_discovered_chance() {
    RETURN_OVERRIDE_DISCOVERED_CHANCE.p().construct(string_view::of(c"generators.ReturnOverride.discovered_chance"), 0.35, 0.0, 1.0, string_view::of(c"probability that a receiver is an object produced by the target's own API (DiscoveredValue) rather than one of the generic kinds"));
}

/// A derived class whose base constructor returns its argument, so that the
/// derived class's fields and private members are installed on that argument
/// (a function, an array, a proxy, an API object, ...). Static methods give
/// the program access to the private members afterwards.
pub unsafe fn gen_return_override(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let base = ctx.builder.fresh_name(string_view::of(c"B"));
    let cls = ctx.builder.fresh_name(string_view::of(c"D"));
    let arg = ctx.builder.fresh_name(string_view::of(c"o"));
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        base_body = vector::from_initializer_list(initializer_list::of(&[return_(t, id(t, arg).cast()).cast()]))
    );
    let base_ctor = class_method(
        t,
        string_view::of(c"constructor"),
        function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arg]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(base_body.p())).0),
            false,
            false,
        ),
        MethodKind::Constructor,
        false,
    );
    push(
        out,
        class_decl(
            t,
            base,
            Ptr::null(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[base_ctor.cast()]))).0),
        )
        .cast(),
    );
    ctx.declare(base, js_type::CLASS, false);
    rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
    nested.m().syntax.strict = true;
    nested.m().syntax.in_method = true;
    let inner = CodeGen::new(nested);
    // A field initializer has no `arguments`.
    rt::object!(GenContext, field_ctx = class_field_context(ctx));
    let field_cg = CodeGen::new(field_ctx);
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    rt::scoped!(vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>, accessors = vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::new());
    let param = ctx.builder.fresh_name(string_view::of(c"o"));
    let vparam = ctx.builder.fresh_name(string_view::of(c"v"));
    let n: i32 = 1i32.wrapping_add(r.small_count(RETURN_OVERRIDE_MAX_MEMBERS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..n {
        let pname = ctx.builder.fresh_name(string_view::of(c"p"));
        if !r.chance(RETURN_OVERRIDE_PRIVATE_CHANCE.p().call()) {
            members.push_back_move(class_field(t, pname, field_cg.value(js_type::UNKNOWN, 1), false).cast());
            continue;
        }
        if r.chance(0.25) {
            // #m() { return v; }  static call(o) { return o.#m(); }
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                mbody = vector::from_initializer_list(initializer_list::of(&[return_(
                    t,
                    inner.value(js_type::UNKNOWN, 1)
                )
                .cast()]))
            );
            members.push_back_move(
                class_method_expression(
                    t,
                    private_id(t, pname).cast(),
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(mbody.p())).0),
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    false,
                )
                .cast(),
            );
            let call = ctx.builder.fresh_name(string_view::of(c"call"));
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                cbody = vector::from_initializer_list(initializer_list::of(&[return_(
                    t,
                    ast_builder::call(
                        t,
                        private_member(t, id(t, param).cast(), pname).cast(),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0)
                    )
                    .cast()
                )
                .cast()]))
            );
            members.push_back_move(
                class_method(
                    t,
                    call,
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(cbody.p())).0),
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    true,
                )
                .cast(),
            );
            accessors.push_back(Ptr::to(&mut GenReturnOverrideAccessor { name: call, arity: 1 }));
            continue;
        }
        // #p = v;  static get(o) { return o.#p; }  static set(o, v) { o.#p = v; }
        members.push_back_move(
            class_field_expression(t, private_id(t, pname).cast(), field_cg.value(js_type::UNKNOWN, 1), false).cast(),
        );
        let get = ctx.builder.fresh_name(string_view::of(c"get"));
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            gbody = vector::from_initializer_list(initializer_list::of(&[return_(
                t,
                private_member(t, id(t, param).cast(), pname).cast()
            )
            .cast()]))
        );
        members.push_back_move(
            class_method(
                t,
                get,
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(gbody.p())).0),
                    false,
                    false,
                ),
                MethodKind::Method,
                true,
            )
            .cast(),
        );
        accessors.push_back(Ptr::to(&mut GenReturnOverrideAccessor { name: get, arity: 1 }));
        let set = ctx.builder.fresh_name(string_view::of(c"set"));
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            sbody = vector::from_initializer_list(initializer_list::of(&[expr_stmt(
                t,
                assign(t, private_member(t, id(t, param).cast(), pname).cast(), id(t, vparam).cast(), AssignOp::Assign)
                    .cast()
            )
            .cast()]))
        );
        members.push_back_move(
            class_method(
                t,
                set,
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param, vparam]))).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(sbody.p())).0),
                    false,
                    false,
                ),
                MethodKind::Method,
                true,
            )
            .cast(),
        );
        accessors.push_back(Ptr::to(&mut GenReturnOverrideAccessor { name: set, arity: 2 }));
    }
    push(out, class_decl(t, cls, id(t, base).cast(), Ptr::to(&mut rt::scoped(vector::new_move(members.p())).0)).cast());
    ctx.declare(cls, js_type::CLASS, false);
    rt::scoped!(vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>, receivers = vector::<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>::new());
    let nr: i32 = 1i32.wrapping_add(r.small_count(RETURN_OVERRIDE_MAX_RECEIVERS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..nr {
        let mut source: Ptr<DiscoveredApi> = Ptr::null();
        // Objects of the embedder's own kinds first (discovered_value), then
        // the generic kinds; case 5 is discovered_value too, for sessions
        // without introspection it falls through to a plain object.
        let kind: i32 = if r.chance(RETURN_OVERRIDE_DISCOVERED_CHANCE.p().call()) { 5 } else { r.index(10) as i32 };
        let mut receiver: Ptr<Expression>;
        match kind {
            0 => {
                receiver = cg.variable(js_type::UNKNOWN).cast();
            }
            1 => {
                receiver = cg.callable();
            }
            2 => {
                receiver = make(
                    t,
                    id(t, string_view::of(c"Proxy")).cast(),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            cg.object_like(),
                            object(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0))
                                .cast(),
                        ])))
                        .0,
                    ),
                )
                .cast();
            }
            3 => {
                receiver = cg.construct(js_type::UNKNOWN);
            }
            4 => {
                receiver = id(t, string_view::of(c"globalThis")).cast();
            }
            5 => {
                // An object of the embedder's own kinds (see discovered_value).
                receiver = discovered_value(ctx, cg, source.p());
                if receiver.is_null() {
                    receiver = cg.object_like();
                }
            }
            6 => {
                // A function that already carries own properties:
                // Object.assign(f, {p: v}).
                receiver = call_method(
                    t,
                    id(t, string_view::of(c"Object")).cast(),
                    string_view::of(c"assign"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            cg.callable(),
                            object(
                                t,
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                                        t,
                                        *ctx.env.property_names().index(r.index(12)),
                                        cg.value(js_type::UNKNOWN, 1),
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast(),
                        ])))
                        .0,
                    ),
                )
                .cast();
            }
            7 => {
                // A function made by the Function constructor, sloppy or strict:
                // new Function("'use strict'") has a map of its own.
                receiver = make(
                    t,
                    id(t, string_view::of(c"Function")).cast(),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[str_(
                            t,
                            if r.coin() {
                                string_view::of(c"'use strict'")
                            } else {
                                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
                            },
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast();
            }
            8 => {
                // The same, constructed with a foreign new.target (a visible
                // class, or a builtin): its prototype is taken from there, so
                // the function gets a map of yet another shape.
                let mut new_target = cg.variable(js_type::CLASS).cast::<Expression>();
                if new_target.is_null() {
                    new_target = id(
                        t,
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"Object".p(),
                            c"Array".p(),
                            c"Proxy".p(),
                            c"Map".p(),
                            c"Error".p(),
                            c"Promise".p(),
                        ]))),
                    )
                    .cast();
                }
                receiver = call_method(
                    t,
                    id(t, string_view::of(c"Reflect")).cast(),
                    string_view::of(c"construct"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            id(t, string_view::of(c"Function")).cast(),
                            array(
                                t,
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[str_(
                                        t,
                                        if r.coin() {
                                            string_view::of(c"'use strict'")
                                        } else {
                                            string_view {
                                                __data: Ptr::new(rt::EMPTY.as_ptr()),
                                                __size: 0,
                                                _of: PhantomData,
                                            }
                                        },
                                    )
                                    .cast()])))
                                    .0,
                                ),
                            )
                            .cast(),
                            new_target,
                        ])))
                        .0,
                    ),
                )
                .cast();
            }
            _ => {
                receiver = cg.object_like();
            }
        }
        if !receiver.is_null() {
            receivers.push_back_move(GenReturnOverrideReceiver { value: receiver, source });
        }
    }
    // for (let i = 0; i < repeat; i++) { try { new D(r); D.get(r); D.set(r, v); }
    // catch (e) {} ... }
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        loop_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    let guarded = move |e: Ptr<Expression>| {
        try_(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(t, e).cast()]))).0),
            ctx.builder.fresh_name(string_view::of(c"e")),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
    };
    let accessors = accessors.p();
    let accessor_calls = move |rv: string_view, steps: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>| {
        for a in rt::each(accessors.begin_mut().__i, accessors.end_mut().__i) {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::from_initializer_list(initializer_list::of(&[id(t, rv).cast()]))
            );
            if a.arity > 1 {
                args.push_back_move(cg.value(js_type::UNKNOWN, 1));
            }
            steps.push_back_move(
                guarded(
                    call_method(t, id(t, cls).cast(), a.name, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0))
                        .cast(),
                )
                .cast(),
            );
        }
    };
    for receiver in rt::each(receivers.begin_mut().__i, receivers.end_mut().__i) {
        let rv = ctx.builder.fresh_name(string_view::of(c"r"));
        loop_body.push_back_move(let_(t, rv, Ptr::null()).cast());
        loop_body.push_back_move(guarded(assign(t, id(t, rv).cast(), receiver.value, AssignOp::Assign).cast()).cast());
        loop_body.push_back_move(
            guarded(
                make(
                    t,
                    id(t, cls).cast(),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, rv).cast()]))).0,
                    ),
                )
                .cast(),
            )
            .cast(),
        );
        accessor_calls(rv, loop_body.p());
        // Hand the object to the embedder in between (an API that changes
        // its state, say) and read the members back afterwards; twice, so
        // that a state can be left and entered again.
        let rounds = r.index(3) as i32;
        for _ in 0..rounds {
            let embedder = discovered_call_on(ctx, cg, id(t, rv).cast(), receiver.source);
            if embedder.is_null() {
                break;
            }
            loop_body.push_back_move(guarded(embedder).cast());
            accessor_calls(rv, loop_body.p());
        }
    }
    let i = ctx.builder.fresh_name(string_view::of(c"i"));
    let repeat = r.range(1, RETURN_OVERRIDE_REPEAT.p().as_int() as isize) as f64;
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, repeat).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::new_move(loop_body.p())).0)).cast(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_return_override_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_return_override(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverrideAccessor {
    pub name: string_view,
    pub arity: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverrideReceiver {
    pub value: Ptr<Expression>,
    /// the API it came from, if any
    pub source: Ptr<DiscoveredApi>,
}

// --- General Code Patterns
// ------------------------------------------------------

pub static ARROW_STORE_GC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arrow_store_gc_chance() {
    ARROW_STORE_GC_CHANCE.p().construct(
        string_view::of(c"generators.ArrowStore.gc_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to do GC"),
    );
}

pub static ARROW_STORE_ARGUMENTS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arrow_store_arguments_chance() {
    ARROW_STORE_ARGUMENTS_CHANCE.p().construct(
        string_view::of(c"generators.ArrowStore.arguments_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"chance to reference arguments"),
    );
}

pub unsafe fn gen_arrow_store(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let r = ctx.rng();
    rt::object!(GenContext, f_ctx = ctx.nested(true, false, false, false));
    let f_cg = CodeGen::new(f_ctx);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        f_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    let num_locals = r.range(1, 4) as i32;
    f_body.reserve(num_locals as usize);
    for _ in 0..num_locals {
        f_body.push_back_move(f_cg.declare(f_cg.value(js_type::UNKNOWN, 0), js_type::UNKNOWN, string_view::of(c"v")));
    }
    let arrow_body = f_cg.expression(2);
    let arrow = ast_builder::arrow(
        t,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(t, arrow_body).cast()]))).0,
        ),
        false,
    )
    .cast::<Expression>();
    let arrow_name = f_ctx.builder.fresh_name(string_view::of(c"arrow"));
    f_body.push_back_move(let_(t, arrow_name, arrow).cast());
    let result_name = f_ctx.builder.fresh_name(string_view::of(c"res"));
    let mut call_arrow = call(
        t,
        id(t, arrow_name).cast(),
        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
    )
    .cast::<Expression>();
    if r.chance(0.5) {
        let wrap_name = f_ctx.builder.fresh_name(string_view::of(c"wrap"));
        let p = f_ctx.builder.fresh_name(string_view::of(c"p"));
        let mut call_stmt = return_(
            t,
            call(
                t,
                id(t, p).cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
        )
        .cast::<Statement>();
        if r.chance(0.5) {
            call_stmt = try_(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call_stmt]))).0),
                string_view::of(c"e"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast();
        }
        f_body.push_back_move(
            function_decl(
                t,
                wrap_name,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p]))).0),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call_stmt]))).0),
                false,
                false,
            )
            .cast(),
        );
        call_arrow = call(
            t,
            id(t, wrap_name).cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, arrow_name).cast()]))).0,
            ),
        )
        .cast();
    }
    f_body.push_back_move(let_(t, result_name, call_arrow).cast());
    f_ctx.declare(result_name, js_type::UNKNOWN, false);
    let num_ops = r.range(1, 4) as i32;
    for _ in 0..num_ops {
        if r.chance(0.3) {
            f_body.push_back_move(
                f_cg.stmt(
                    binary(t, CodeGen::random_binary_op(r), id(t, result_name).cast(), f_cg.value(js_type::UNKNOWN, 0))
                        .cast(),
                ),
            );
        } else if r.chance(0.5) {
            f_body.push_back_move(
                f_cg.stmt(assign(t, f_cg.target(), id(t, result_name).cast(), AssignOp::Assign).cast()),
            );
        } else {
            f_body.push_back_move(f_cg.stmt(f_cg.call_with_arguments(id(t, result_name).cast(), 2).cast()));
        }
    }
    f_body.push_back_move(return_(t, f_cg.value(js_type::UNKNOWN, 0)).cast());
    let f_name = ctx.builder.fresh_name(string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            f_name,
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(f_body.p())).0),
            false,
            false,
        )
        .cast(),
    );
    let call_f = cg.stmt(
        call(
            t,
            id(t, f_name).cast(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast(),
    );
    if r.chance(0.5) {
        push(
            out,
            counted_loop(t, ctx.builder.fresh_name(string_view::of(c"i")), num(t, loop_count(r)).cast(), call_f).cast(),
        );
    } else {
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::of(c"PrepareFunctionForOptimization"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, f_name).cast()]))).0,
                    ),
                )
                .cast(),
            ),
        );
        push(out, call_f);
        push(
            out,
            cg.stmt(
                native(
                    t,
                    string_view::of(c"OptimizeFunctionOnNextCall"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, f_name).cast()]))).0,
                    ),
                )
                .cast(),
            ),
        );
        push(out, call_f);
    }
    true
}

pub unsafe fn gen_arrow_store_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_arrow_store(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static DYNAMIC_FUNCTION_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_strict_chance() {
    DYNAMIC_FUNCTION_STRICT_CHANCE.p().construct(
        string_view::of(c"generators.DynamicFunctionTransition.strict_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to emit strict mode"),
    );
}

pub static DYNAMIC_FUNCTION_REFLECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_reflect_chance() {
    DYNAMIC_FUNCTION_REFLECT_CHANCE.p().construct(
        string_view::of(c"generators.DynamicFunctionTransition.reflect_construct_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that Reflect.construct makes the function"),
    );
}

pub static DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_new_target_value_chance() {
    DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE.p().construct(
        string_view::of(c"generators.DynamicFunctionTransition.new_target_value_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that Reflect.construct gets a value of the program as new.target rather than Proxy",
        ),
    );
}

pub static DYNAMIC_FUNCTION_NEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_new_chance() {
    DYNAMIC_FUNCTION_NEW_CHANCE.p().construct(
        string_view::of(c"generators.DynamicFunctionTransition.new_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of new Function(...) rather than Function(...)"),
    );
}

pub static DYNAMIC_FUNCTION_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_class_chance() {
    DYNAMIC_FUNCTION_CLASS_CHANCE.p().construct(string_view::of(c"generators.DynamicFunctionTransition.class_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability of a derived class whose base constructor returns the function, rather than stores to the function"));
}

pub static DYNAMIC_FUNCTION_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_max_fields() {
    DYNAMIC_FUNCTION_MAX_FIELDS.p().construct(
        string_view::of(c"generators.DynamicFunctionTransition.max_fields"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most fields of the derived class"),
    );
}

pub static DYNAMIC_FUNCTION_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_max_stores() {
    DYNAMIC_FUNCTION_MAX_STORES.p().construct(
        string_view::of(c"generators.DynamicFunctionTransition.max_stores"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most property stores to the function"),
    );
}

pub unsafe fn gen_dynamic_function_transition(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let r = ctx.rng();
    let mut body = cg.string();
    if r.chance(DYNAMIC_FUNCTION_STRICT_CHANCE.p().call()) {
        body = binary(t, BinaryOp::Add, str_(t, string_view::of(c"'use strict'; ")).cast(), body).cast();
    }
    let func_ctor: Ptr<Expression> = if r.chance(DYNAMIC_FUNCTION_REFLECT_CHANCE.p().call()) {
        call_method(
            t,
            id(t, string_view::of(c"Reflect")).cast(),
            string_view::of(c"construct"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    id(t, string_view::of(c"Function")).cast(),
                    array(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[body]))).0))
                        .cast(),
                    if r.chance(DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE.p().call()) {
                        cg.value(js_type::UNKNOWN, 0)
                    } else {
                        id(t, string_view::of(c"Proxy")).cast()
                    },
                ])))
                .0,
            ),
        )
        .cast()
    } else if r.chance(DYNAMIC_FUNCTION_NEW_CHANCE.p().call()) {
        make(
            t,
            id(t, string_view::of(c"Function")).cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[body]))).0),
        )
        .cast()
    } else {
        call(
            t,
            id(t, string_view::of(c"Function")).cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[body]))).0),
        )
        .cast()
    };
    let fn_name = ctx.builder.fresh_name(string_view::of(c"dynFn"));
    push(out, let_(t, fn_name, func_ctor).cast());
    ctx.declare(fn_name, js_type::FUNCTION, false);
    if r.chance(DYNAMIC_FUNCTION_CLASS_CHANCE.p().call()) {
        let base_name = ctx.builder.fresh_name(string_view::of(c"Base"));
        let o_param = ctx.builder.fresh_name(string_view::of(c"o"));
        let base_ctor = function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[o_param]))).0),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                    t,
                    id(t, fn_name).cast(),
                )
                .cast()])))
                .0,
            ),
            false,
            false,
        );
        let base_ctor_method =
            class_method(t, string_view::of(c"constructor"), base_ctor, MethodKind::Constructor, false).cast::<Node>();
        push(
            out,
            class_decl(
                t,
                base_name,
                Ptr::null(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[base_ctor_method]))).0),
            )
            .cast(),
        );
        let def_name = ctx.builder.fresh_name(string_view::of(c"Derived"));
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            class_members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let num_fields = r.range(0, DYNAMIC_FUNCTION_MAX_FIELDS.p().as_int() as isize) as i32;
        // A field initializer is strict code without `arguments`.
        rt::object!(GenContext, field_ctx = class_field_context(ctx));
        let fcg = CodeGen::new(field_ctx);
        for _ in 0..num_fields {
            // A class field named "constructor" is a syntax_error.
            let mut field = cg.property_name();
            if eq(field, string_view::of(c"constructor")) {
                field = ctx.builder.fresh_name(string_view::of(c"f"));
            }
            class_members.push_back_move(
                class_field_expression(t, str_(t, field).cast(), fcg.value(js_type::UNKNOWN, 0), false).cast(),
            );
        }
        push(
            out,
            class_decl(
                t,
                def_name,
                id(t, base_name).cast(),
                Ptr::to(&mut rt::scoped(vector::new_move(class_members.p())).0),
            )
            .cast(),
        );
        let create_derived = cg.stmt(
            make(
                t,
                id(t, def_name).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        cg.value(js_type::UNKNOWN, 0)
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
                ctx.builder.fresh_name(string_view::of(c"i")),
                num(t, loop_count(r)).cast(),
                create_derived,
            )
            .cast(),
        );
    } else {
        let num_props = r.range(1, DYNAMIC_FUNCTION_MAX_STORES.p().as_int() as isize) as i32;
        for _ in 0..num_props {
            push(
                out,
                cg.stmt(
                    assign(t, cg.property(id(t, fn_name).cast()), cg.value(js_type::UNKNOWN, 0), AssignOp::Assign)
                        .cast(),
                ),
            );
        }
        let call_fn = cg.stmt(cg.call_with_arguments(id(t, fn_name).cast(), 2).cast());
        push(
            out,
            counted_loop(t, ctx.builder.fresh_name(string_view::of(c"i")), num(t, loop_count(r)).cast(), call_fn)
                .cast(),
        );
    }
    true
}

pub unsafe fn gen_dynamic_function_transition_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_dynamic_function_transition(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static CROSS_CONTEXT_PRIVATE_STORE_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_cross_context_private_store_loop_chance() {
    CROSS_CONTEXT_PRIVATE_STORE_LOOP_CHANCE.p().construct(
        string_view::of(c"generators.CrossContextPrivateStore.loop_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"chance to wrap in a loop"),
    );
}

pub static CROSS_CONTEXT_PRIVATE_STORE_ACCESS_CHECKED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_cross_context_private_store_access_checked_chance() {
    CROSS_CONTEXT_PRIVATE_STORE_ACCESS_CHECKED_CHANCE.p().construct(
        string_view::of(c"generators.CrossContextPrivateStore.access_checked_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"chance to use access-checked receiver"),
    );
}

pub unsafe fn gen_cross_context_private_store(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let r = ctx.rng();
    let cls_name = ctx.builder.fresh_name(string_view::of(c"PrivClass"));
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    let num_fields = r.range(1, 4) as i32;
    rt::scoped!(vector<string_view, allocator<string_view>>, private_names = vector::<string_view, allocator<string_view>>::new());
    // Class bodies are strict, and field initializers have no `arguments`.
    rt::object!(GenContext, field_ctx = class_field_context(ctx));
    let fcg = CodeGen::new(field_ctx);
    rt::object!(GenContext, method_ctx = class_method_context(ctx));
    let mcg = CodeGen::new(method_ctx);
    for _ in 0..num_fields {
        let p_name = ctx.builder.fresh_name(string_view::of(c"p"));
        private_names.push_back_copy(p_name);
        members.push_back_move(
            class_field_expression(t, private_id(t, p_name).cast(), fcg.value(js_type::UNKNOWN, 0), false).cast(),
        );
    }
    let num_methods = r.range(1, 3) as i32;
    rt::scoped!(vector<string_view, allocator<string_view>>, method_names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..num_methods {
        let m_name = ctx.builder.fresh_name(string_view::of(c"m"));
        method_names.push_back_copy(m_name);
        let obj_param = ctx.builder.fresh_name(string_view::of(c"o"));
        let val_param = ctx.builder.fresh_name(string_view::of(c"v"));
        let p_name = *r.pick_mut(private_names.p());
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let target_obj: Ptr<Expression> = if r.chance(0.5) { id(t, obj_param).cast() } else { this_(t).cast() };
        if r.chance(0.5) {
            let assign = expr_stmt(
                t,
                ast_builder::assign(
                    t,
                    private_member(t, target_obj, p_name).cast(),
                    id(t, val_param).cast(),
                    AssignOp::Assign,
                )
                .cast(),
            )
            .cast::<Statement>();
            if r.chance(0.5) {
                body.push_back_move(
                    try_(
                        t,
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[assign]))).0),
                        string_view::of(c"e"),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                        Ptr::null(),
                    )
                    .cast(),
                );
            } else {
                body.push_back_copy(assign);
            }
        } else {
            let ret_ = return_(t, private_member(t, target_obj, p_name).cast()).cast::<Statement>();
            if r.chance(0.5) {
                body.push_back_move(
                    try_(
                        t,
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[ret_]))).0),
                        string_view::of(c"e"),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                                t,
                                mcg.value(js_type::UNKNOWN, 0),
                            )
                            .cast()])))
                            .0,
                        ),
                        Ptr::null(),
                    )
                    .cast(),
                );
            } else {
                body.push_back_copy(ret_);
            }
        }
        members.push_back_move(
            class_method(
                t,
                m_name,
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[obj_param, val_param]))).0,
                    ),
                    Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                    false,
                    false,
                ),
                MethodKind::Method,
                r.chance(0.5),
            )
            .cast(),
        );
    }
    let mut base_expr: Ptr<Expression> = Ptr::null();
    if r.chance(0.5) {
        let base_name = ctx.builder.fresh_name(string_view::of(c"Base"));
        let base_o = ctx.builder.fresh_name(string_view::of(c"o"));
        let base_ctor = function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[base_o]))).0),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[(if r.chance(0.5) {
                    return_(t, id(t, base_o).cast())
                } else {
                    return_(t, mcg.object_literal(0))
                })
                .cast()])))
                .0,
            ),
            false,
            false,
        );
        let base_ctor_method =
            class_method(t, string_view::of(c"constructor"), base_ctor, MethodKind::Constructor, false).cast::<Node>();
        push(
            out,
            class_decl(
                t,
                base_name,
                Ptr::null(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[base_ctor_method]))).0),
            )
            .cast(),
        );
        base_expr = id(t, base_name).cast();
    }
    push(out, class_decl(t, cls_name, base_expr, Ptr::to(&mut rt::scoped(vector::new_move(members.p())).0)).cast());
    ctx.declare(cls_name, js_type::CLASS, false);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        loop_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    let rec_name = ctx.builder.fresh_name(string_view::of(c"rec"));
    let rec_type = r.range(0, 8) as i32;
    let mut receiver: Ptr<Expression>;
    if rec_type == 0 {
        receiver = call_method(
            t,
            member(t, id(t, string_view::of(c"d8")).cast(), string_view::of(c"test")).cast(),
            string_view::of(c"createAccessCheckedObject"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[bool_(t, r.chance(0.5)).cast()])))
                    .0,
            ),
        )
        .cast();
    } else if rec_type == 1 {
        receiver = make(
            t,
            id(t, string_view::of(c"Proxy")).cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    cg.object_literal(0),
                    cg.object_literal(0),
                ])))
                .0,
            ),
        )
        .cast();
    } else if rec_type == 2 {
        receiver = cg.object_like();
        if receiver.is_null() {
            receiver = cg.object_literal(0);
        }
    } else if rec_type == 3 {
        receiver = make(
            t,
            id(t, cls_name).cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.value(js_type::UNKNOWN, 0)])))
                    .0,
            ),
        )
        .cast();
    } else if rec_type == 4 {
        receiver = cg.array_literal(0);
    } else if rec_type == 5 {
        receiver = cg.string();
    } else if rec_type == 6 {
        receiver = cg.number();
    } else {
        receiver = cg.value(js_type::UNKNOWN, 0);
    }
    loop_body.push_back_move(let_(t, rec_name, receiver).cast());
    if r.chance(0.5) {
        loop_body.push_back_move(
            cg.stmt(
                make(
                    t,
                    id(t, cls_name).cast(),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, rec_name).cast()])))
                            .0,
                    ),
                )
                .cast(),
            ),
        );
    }
    let num_calls = r.range(1, 4) as i32;
    for _ in 0..num_calls {
        let m = *r.pick_mut(method_names.p());
        loop_body.push_back_move(
            cg.stmt(
                call_method(
                    t,
                    id(t, cls_name).cast(),
                    m,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            id(t, rec_name).cast(),
                            cg.value(js_type::UNKNOWN, 0),
                        ])))
                        .0,
                    ),
                )
                .cast(),
            ),
        );
    }
    push(
        out,
        counted_loop(
            t,
            ctx.builder.fresh_name(string_view::of(c"i")),
            num(t, loop_count(r)).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::new_move(loop_body.p())).0)).cast(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_cross_context_private_store_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_cross_context_private_store(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// `{ using x = <disposable, null or undefined>; ... }`: see
/// generators/values_generators.cc.
pub unsafe fn gen_using_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    gen_using_block(ctx, cg, out, /* is_await= */ false)
}

pub unsafe fn gen_using_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_using_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_await_using_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    gen_using_block(ctx, cg, out, /* is_await= */ true)
}

pub unsafe fn gen_await_using_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_await_using_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static RAW_THROW_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_raw_throw_condition_chance() {
    RAW_THROW_CONDITION_CHANCE.p().construct(
        string_view::of(c"generators.RawThrow.condition_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to wrap throw in an if statement"),
    );
}

pub static RAW_THROW_RUNTIME_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_raw_throw_runtime_condition_chance() {
    RAW_THROW_RUNTIME_CONDITION_CHANCE.p().construct(
        string_view::of(c"generators.RawThrow.runtime_condition_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(
            c"probability that the condition of a wrapped throw is a runtime value rather than a boolean literal",
        ),
    );
}

/// The condition of a wrapped throw is a runtime boolean or its negation, as
/// in Fuzzilli's ConditionalThrowGenerator (CodeGenerators.swift:3123).
pub unsafe fn gen_raw_throw(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let r = ctx.rng();
    let th = throw(t, cg.value(js_type::UNKNOWN, 1)).cast::<Statement>();
    if r.chance(RAW_THROW_CONDITION_CHANCE.p().call()) {
        let mut condition: Ptr<Expression>;
        if r.chance(RAW_THROW_RUNTIME_CONDITION_CHANCE.p().call()) {
            condition = cg.variable(js_type::BOOLEAN).cast();
            if condition.is_null() {
                condition = cg.condition(1);
            }
            if r.coin() {
                condition = unary(t, UnaryOp::Not, condition).cast();
            }
        } else {
            condition = cg.boolean();
        }
        push(out, if_(t, condition, th, Ptr::null()).cast());
    } else {
        push(out, th);
    }
    true
}

pub unsafe fn gen_raw_throw_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_raw_throw(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_new_target_expr(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    push(out, let_(t, ctx.builder.fresh_name(string_view::of(c"nt")), new_target(t).cast()).cast());
    true
}

pub unsafe fn gen_new_target_expr_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_new_target_expr(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static WORKER_TERMINATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_worker_terminate_chance() {
    WORKER_TERMINATE_CHANCE.p().construct(
        string_view::of(c"generators.WorkerSpawn.terminate_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to terminate the worker immediately"),
    );
}

pub unsafe fn gen_worker_spawn(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let r = ctx.rng();
    let w_name = ctx.builder.fresh_name(string_view::of(c"w"));
    let worker_src = str_(t, string_view::of(c"onmessage = function(e) { postMessage(e.data); }")).cast::<Expression>();
    let worker_opts = object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                t,
                string_view::of(c"type"),
                str_(t, string_view::of(c"string")).cast(),
            )
            .cast()])))
            .0,
        ),
    )
    .cast::<Expression>();
    push(
        out,
        let_(
            t,
            w_name,
            make(
                t,
                id(t, string_view::of(c"Worker")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[worker_src, worker_opts]))).0,
                ),
            )
            .cast(),
        )
        .cast(),
    );
    ctx.declare(w_name, js_type::UNKNOWN, false);
    push(
        out,
        cg.stmt(
            call_method(
                t,
                id(t, w_name).cast(),
                string_view::of(c"postMessage"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        cg.value(js_type::UNKNOWN, 1)
                    ])))
                    .0,
                ),
            )
            .cast(),
        ),
    );
    if r.chance(WORKER_TERMINATE_CHANCE.p().call()) {
        push(
            out,
            cg.stmt(
                call_method(
                    t,
                    id(t, w_name).cast(),
                    string_view::of(c"terminate"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast(),
            ),
        );
    } else {
        // If we don't terminate, we can call getMessage to block and wait for the
        // message! But getMessage might hang if serialization fails! The
        // instructions say: "Keep runs deterministic and bounded: no long-lived
        // threads, and always terminate or await so programs finish within the 400
        // ms timeout." Let's just always terminate it! But wait! The tunable says
        // "chance to terminate immediately". If I don't terminate immediately, I
        // can do some operations and THEN terminate it. Actually, d8 cleans up
        // workers on exit, so if we just run, it terminates at the end. BUT to be
        // safe, I will just call terminate() at the end unconditionally, and maybe
        // getMessage() optionally.

        if r.coin() {
            push(
                out,
                cg.stmt(
                    call_method(
                        t,
                        id(t, w_name).cast(),
                        string_view::of(c"getMessage"),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                ),
            );
        }
        push(
            out,
            cg.stmt(
                call_method(
                    t,
                    id(t, w_name).cast(),
                    string_view::of(c"terminate"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast(),
            ),
        );
    }
    true
}

pub unsafe fn gen_worker_spawn_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_worker_spawn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

impl GeneratorSet {
    // --- GeneratorSet
    // -----------------------------------------------------------------

    /// All built-in generators with default weights.
    pub unsafe fn create_default() -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, set = make_unique::<_, unique_ptr<Self, default_delete<Self>>>(Self::new()));
        let add = {
            let set = set.p();
            move |name: Ptr<i8>,
                  mut description: Ptr<i8>,
                  mut weight: f64,
                  mut requirements: u32,
                  mut fn_: Option<
                unsafe fn(
                    *mut GenContext,
                    *mut CodeGen,
                    *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                ) -> bool,
            >| {
                set.generators.push_back(Ptr::to(
                    &mut rt::scoped(unique_ptr::<Generator, default_delete<Generator>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique_with_2_args_u32(
                            name,
                            description.p(),
                            weight.p(),
                            requirements.p(),
                            fn_.p(),
                        ))
                        .0,
                    )))
                    .0,
                ));
                set.candidates.push_back_move(set.generators.back_mut().get());
            }
        };
        // Values.
        add(
            c"IntegerDecl".p(),
            c"let v = <integer>".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_integer_decl_plain),
        );
        add(
            c"FloatDecl".p(),
            c"let v = <number>".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_float_decl_plain),
        );
        add(
            c"StringDecl".p(),
            c"let s = <string>".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_string_decl_plain),
        );
        add(
            c"BooleanDecl".p(),
            c"let b = <boolean>".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_boolean_decl_plain),
        );
        add(
            c"BigIntDecl".p(),
            c"let n = <bigint>".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_bigint_decl_plain),
        );
        add(
            c"RegExpDecl".p(),
            c"let re = /.../".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_regexp_decl_plain),
        );
        add(
            c"NullishDecl".p(),
            c"let v = null | undefined".p(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_nullish_decl_plain),
        );
        add(
            c"UninitializedDecl".p(),
            c"let v; with a number type guess, maybe if (c) v = n".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_uninitialized_decl_plain),
        );
        add(
            c"SymbolDecl".p(),
            c"let sym = Symbol(...)".p(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_symbol_decl_plain),
        );
        add(
            c"ArrayDecl".p(),
            c"let arr = [...]".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_array_decl_plain),
        );
        add(
            c"ObjectDecl".p(),
            c"let obj = {...}".p(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_object_decl_plain),
        );
        add(
            c"ConstructDecl".p(),
            c"let o = new Builtin(...)".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_construct_decl_plain),
        );
        add(
            c"TypedArrayDecl".p(),
            c"let ta = new XArray(...)".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_typed_array_decl_plain),
        );
        add(
            c"ComputedDecl".p(),
            c"let v = <expression>".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_computed_decl_plain),
        );
        add(
            c"TemplateDecl".p(),
            c"let s = `...${}...`".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_template_decl_plain),
        );
        add(
            c"Destructuring".p(),
            c"let {a, b} = obj / let [x, y] = arr".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_destructuring_plain),
        );
        // Functions and classes.
        add(
            c"FunctionDecl".p(),
            c"function f(a, b) {...} f();".p(),
            4.0,
            GenRequirement::Recursive as u32,
            Some(gen_function_decl_plain),
        );
        add(
            c"ArrowDecl".p(),
            c"const f = (a) => {...}".p(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_arrow_decl_plain),
        );
        add(
            c"ClassDecl".p(),
            c"class C extends ... {...}; new C()".p(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_class_decl_plain),
        );
        add(
            c"PrivateAccess".p(),
            c"o.#x / o.#x = v / o.#x op= v / o.#m() / #x in o".p(),
            8.0,
            GenRequirement::NeedsPrivate as u32,
            Some(gen_private_access_plain),
        );
        add(
            c"SuperAccess".p(),
            c"super.p / super[k] / super.p = v / super.p op= v / super.m(...)".p(),
            4.0,
            GenRequirement::NeedsMethod as u32,
            Some(gen_super_access_plain),
        );
        // Member slots only: the CodeGen mutator inserts their output into an
        // existing class body or object literal.
        add(
            c"ClassMember".p(),
            c"a field, method or accessor for an existing class".p(),
            1.0,
            GenRequirement::ClassSlot as u32,
            Some(gen_class_member_plain),
        );
        add(
            c"LiteralMember".p(),
            c"a property, method, accessor, spread or __proto__ for an existing object literal".p(),
            1.0,
            GenRequirement::LiteralSlot as u32,
            Some(gen_literal_member_plain),
        );
        add(c"Iife".p(), c"(function() {...})()".p(), 1.0, GenRequirement::Recursive as u32, Some(gen_iife_plain));
        add(
            c"Closure".p(),
            c"captured variable mutated by an arrow, called repeatedly".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_closure_plain),
        );
        // Operations.
        add(
            c"BinaryOp".p(),
            c"let v = a <op> b".p(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_binary_op_plain),
        );
        add(
            c"Compare".p(),
            c"let b = a <cmp> b".p(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_compare_plain),
        );
        add(
            c"UnaryOp".p(),
            c"let v = <op> a / a++ / delete o.p".p(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_unary_op_plain),
        );
        add(c"Update".p(), c"x++ / --o.p".p(), 1.5, GenRequirement::NoRequirement as u32, Some(gen_update_plain));
        add(
            c"Assignment".p(),
            c"target (op)= value".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_assignment_plain),
        );
        add(
            c"PropertyLoad".p(),
            c"let v = obj.p".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_load_plain),
        );
        add(
            c"PropertyStore".p(),
            c"obj.p = v".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_store_plain),
        );
        add(
            c"ElementLoad".p(),
            c"let v = arr[i]".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_element_load_plain),
        );
        add(
            c"ElementStore".p(),
            c"arr[i] = v".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_element_store_plain),
        );
        add(
            c"PropertyDelete".p(),
            c"delete obj.p".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_delete_plain),
        );
        add(
            c"MethodCall".p(),
            c"let v = obj.method(args)".p(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_method_call_plain),
        );
        add(
            c"FunctionCall".p(),
            c"let v = f(args) / f.call / f.apply".p(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_function_call_plain),
        );
        add(
            c"BuiltinCall".p(),
            c"let v = Math.max(...) / JSON.stringify(...) ...".p(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_builtin_call_plain),
        );
        add(
            c"Construct".p(),
            c"let o = new C(args)".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_construct_plain),
        );
        add(
            c"TypeCheck".p(),
            c"typeof / instanceof / in".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_type_check_plain),
        );
        add(
            c"SpreadCall".p(),
            c"f(...arr) / o.m(...arr)".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_spread_call_plain),
        );
        add(
            c"StringOps".p(),
            c"string concatenation, indexing, cons/flat strings".p(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_string_ops_plain),
        );
        add(
            c"TypedArrayOps".p(),
            c"typed array element access, detach, views".p(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_typed_array_ops_plain),
        );
        add(
            c"MapSetOps".p(),
            c"Map/Set set/get/has/delete".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_map_set_ops_plain),
        );
        add(
            c"IntlOps".p(),
            c"Intl services with valid locales and options, locale-aware primitive methods".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_intl_ops_plain),
        );
        add(
            c"FrozenArrayOps".p(),
            c"sealed and frozen arrays with includes/indexOf/concat".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_frozen_array_ops_plain),
        );
        add(
            c"TemporalOps".p(),
            c"Temporal with valid arguments and options".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_temporal_ops_plain),
        );
        // Weight 0: the A/B experiment compares JavaScript-only runs (Fuzzilli runs
        // without --wasm). The `wasm` preset enables it.
        add(
            c"WasmModule".p(),
            c"WebAssembly module from building blocks, instantiated and called".p(),
            0.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_wasm_module_plain),
        );
        add(
            c"Iteration".p(),
            c"Array.from / [...x] / Object.keys".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_iteration_plain),
        );
        add(
            c"DiscoveredApi".p(),
            c"new X()/X.m()/ns.f() for builtins the target reported".p(),
            6.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_discovered_api_plain),
        );
        add(
            c"PrototypeMethodCall".p(),
            c"Builtin.prototype.m.call(otherReceiver, ...)".p(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_prototype_method_call_plain),
        );
        add(
            c"UnboundMethodCall".p(),
            c"const m = obj.method; m.call/apply/bind(other, ...)".p(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_unbound_method_call_plain),
        );
        add(
            c"BuiltinOverwrite".p(),
            c"Builtin.prototype.m = function...; Math.max = ...; Array.prototype[i] = v".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_builtin_overwrite_plain),
        );
        add(
            c"ConstructorFunction".p(),
            c"function C(a, b) { if (!new.target) ...; this.x = a; }; new C()".p(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_constructor_function_plain),
        );
        // Control flow.
        add(
            c"CountedLoop".p(),
            c"for (let i = 0; i < N; i++) {...}".p(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_counted_loop_plain),
        );
        add(
            c"WhileLoop".p(),
            c"bounded while / do-while".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_while_loop_plain),
        );
        add(
            c"ForOf".p(),
            c"for (const e of iterable) {...}".p(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_for_of_plain),
        );
        add(
            c"ForIn".p(),
            c"for (let k in obj) {...}".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_for_in_plain),
        );
        add(
            c"IfElse".p(),
            c"if (cond) {...} else {...}".p(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_if_else_plain),
        );
        add(
            c"Switch".p(),
            c"switch (v) { case ...: }".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_switch_plain),
        );
        add(
            c"TryCatch".p(),
            c"try {...} catch (e) {...} finally {...}".p(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_try_catch_plain),
        );
        add(
            c"Throw".p(),
            c"try { throw ... } catch {}".p(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_throw_plain),
        );
        add(
            c"LabeledBlock".p(),
            c"L: { ... break L; }".p(),
            0.5,
            GenRequirement::Recursive as u32,
            Some(gen_labeled_block_plain),
        );
        add(
            c"Return".p(),
            c"if (cond) return v;".p(),
            1.0,
            GenRequirement::NeedsFunction as u32,
            Some(gen_return_plain),
        );
        add(
            c"BreakContinue".p(),
            c"if (cond) break/continue;".p(),
            0.5,
            GenRequirement::NeedsBreak as u32,
            Some(gen_break_continue_plain),
        );
        // JIT.
        add(
            c"JitOptimize".p(),
            c"%PrepareFunctionForOptimization(f); f(); %OptimizeFunctionOnNextCall(f); f();".p(),
            4.0,
            GenRequirement::Recursive as u32,
            Some(gen_jit_optimize_plain),
        );
        add(
            c"JitBaseline".p(),
            c"%CompileBaseline(f); f();".p(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_jit_baseline_plain),
        );
        add(
            c"Deopt".p(),
            c"%DeoptimizeNow() / %DeoptimizeFunction(f)".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_deopt_plain),
        );
        add(
            c"OsrLoop".p(),
            c"loop with %OptimizeOsr()".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_osr_loop_plain),
        );
        add(
            c"JitTricky".p(),
            c"function f(i, ...) { if (i === k) {...} } called in a loop of i, optimized, sometimes twice".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_jit_tricky_plain),
        );
        add(
            c"LazyDeopt".p(),
            c"active optimized frame deoptimized by a callback, a coercion hook or a bounded recursion".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_lazy_deopt_plain),
        );
        // Typed functions, destructuring and scopes (typing_generators.cc).
        register_typing_generators(Ptr::to(
            &mut rt::scoped::<crate::experimental::redline::copies::lib::functional::function>(rt::function!(add(
                _,
                _,
                _,
                _,
                _
            )))
            .0,
        ));
        add(
            c"NativeCall".p(),
            c"%Native(...) from the environment table".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_native_call_plain),
        );
        add(
            c"Gc".p(),
            c"gc() / %SimulateNewspaceFull()".p(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_gc_plain),
        );
        // Object model.
        add(
            c"PrototypeSet".p(),
            c"Object.setPrototypeOf / __proto__ =".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_prototype_set_plain),
        );
        add(
            c"DefineProperty".p(),
            c"Object.defineProperty(obj, k, {get/value...})".p(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_define_property_plain),
        );
        add(
            c"ValueOfOverride".p(),
            c"obj.valueOf / toString / Symbol.toPrimitive = () => ...".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_value_of_override_plain),
        );
        add(
            c"ElementsKind".p(),
            c"array elements kind transitions".p(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_elements_kind_plain),
        );
        add(
            c"FreezeSeal".p(),
            c"Object.freeze/seal/preventExtensions".p(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_freeze_seal_plain),
        );
        add(
            c"ProxyDecl".p(),
            c"let p = new Proxy(target, {traps})".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_proxy_decl_plain),
        );
        add(
            c"With".p(),
            c"with (obj) {...}".p(),
            0.3,
            GenRequirement::NeedsSloppy as u32 | GenRequirement::Recursive as u32,
            Some(gen_with_plain),
        );
        add(
            c"ShapeChange".p(),
            c"add/delete properties on an object".p(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_shape_change_plain),
        );
        add(
            c"Eval".p(),
            c"eval / indirect eval of a snippet".p(),
            0.3,
            GenRequirement::NoRequirement as u32,
            Some(gen_eval_plain),
        );
        // Stress patterns.
        add(
            c"Recursion".p(),
            c"f calls itself under try/catch, bounded or until a caught stack overflow".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_recursion_plain),
        );
        add(
            c"WrapperChain".p(),
            c"w = wrap(w) N times (bind, Object.create, [w], proxy, string), then consumed".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_wrapper_chain_plain),
        );
        add(
            c"ManyProperties".p(),
            c"N distinct property names via stores, defineProperty or eval'd literals".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_many_properties_plain),
        );
        add(
            c"ReturnOverride".p(),
            c"class B { constructor(o) { return o; } } class D extends B { #p; static get(o) {...} }; new D(x)".p(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_return_override_plain),
        );
        add(
            c"ArgumentsUse".p(),
            c"arguments.length / arguments[i] / [...arguments]".p(),
            0.5,
            GenRequirement::NeedsArguments as u32,
            Some(gen_arguments_use_plain),
        );
        add(c"ThisUse".p(), c"this.p load/store".p(), 1.0, GenRequirement::NeedsThis as u32, Some(gen_this_use_plain));
        // Async and generators.
        add(c"Await".p(), c"let v = await ...".p(), 2.0, GenRequirement::NeedsAsync as u32, Some(gen_await_plain));
        add(c"Yield".p(), c"let v = yield ...".p(), 2.0, GenRequirement::NeedsGenerator as u32, Some(gen_yield_plain));
        add(
            c"AsyncIife".p(),
            c"(async () => { ... await ... })()".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_async_iife_plain),
        );
        add(
            c"GeneratorIterate".p(),
            c"function* g(a) {...}; for (const x of g(v)) / it.next(), sometimes optimized".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_generator_iterate_plain),
        );
        add(
            c"PromiseThen".p(),
            c"promise.then(v => ..., e => ...)".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_promise_then_plain),
        );
        // Typed builtin APIs that need several calls (api_generators.h).
        {
            rt::object!(vector<ApiGenerator, allocator<ApiGenerator>>, range = api_generators());
            for g in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                add(g.name, g.description, g.weight, g.requirements, g.fn_);
            }
        }
        add(
            c"WorkerSpawn".p(),
            c"spawn a WebWorker".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_worker_spawn_plain),
        );
        add(
            c"ArrowStore".p(),
            c"store an object or smi to an arrow function".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_arrow_store_plain),
        );
        add(
            c"DynamicFunctionTransition".p(),
            c"dynamic function with map transition".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_dynamic_function_transition_plain),
        );
        add(
            c"CrossContextPrivateStore".p(),
            c"cross-context private field store".p(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_cross_context_private_store_plain),
        );
        add(
            c"UsingDecl".p(),
            c"{ using x = <disposable>; ... }".p(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_using_decl_plain),
        );
        add(
            c"AwaitUsingDecl".p(),
            c"{ await using x = <disposable>; ... }".p(),
            1.0,
            GenRequirement::NeedsAsync as u32 | GenRequirement::Recursive as u32,
            Some(gen_await_using_decl_plain),
        );
        add(c"RawThrow".p(), c"throw ...".p(), 0.5, GenRequirement::NoRequirement as u32, Some(gen_raw_throw_plain));
        add(
            c"NewTargetExpr".p(),
            c"let nt = new.target".p(),
            1.0,
            GenRequirement::NeedsArguments as u32,
            Some(gen_new_target_expr_plain),
        );
        // generators/values_generators.cc: builtin instances, constructor
        // functions, iterables, disposables, resizable buffers, special values.
        add_value_generators(Ptr::to(
            &mut rt::scoped::<crate::experimental::redline::copies::lib::functional::function>(rt::function!(add(
                _,
                _,
                _,
                _,
                _
            )))
            .0,
        ));
        // Program shapes and templates from Fuzzilli (shapes_generators.h).
        {
            rt::object!(vector<ShapesGenerator, allocator<ShapesGenerator>>, range = shapes_generators());
            for g in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                add(g.name, g.description, g.weight, g.requirements, g.fn_);
            }
        }
        {
            rt::object!(vector<ShapesGenerator, allocator<ShapesGenerator>>, range = template_generators());
            for g in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                add(g.name, g.description, g.weight, g.requirements, g.fn_);
            }
        }
        rt::scoped!(string, error = string::new());
        if !set.set_selector(
            UniquePtrGeneratorSelector::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_string_pair::<10, Generator>(
                    Ptr::new(rt::literal(b"generator\0")),
                    Ptr::to(&mut rt::scoped(VectorStringPairF64::new()).0),
                ))
                .0,
            )),
            error.p(),
        ) {
            redline_error!(c"generators".p(), c"default generator strategy: %s".p(), error.c_str());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(set.p())
    }

    /// Installs a selection strategy and initializes it with the generators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn set_selector(&self, mut selector: UniquePtrGeneratorSelector, error: Ptr<string>) -> bool {
        let _selector = rt::guard(selector.p());
        if !selector.arrow().dyn_initialize(self.candidates.p(), error) {
            return false;
        }
        self.selector.assign_move::<*mut Generator, (), ()>(selector.p());
        true
    }

    pub unsafe fn find(&self, name: string_view) -> Ptr<Generator> {
        for g in rt::each(self.generators.begin().__i, self.generators.end().__i) {
            if eq(name, g.name().to_basic_string_view()) {
                return g.get();
            }
        }
        Ptr::null()
    }

    pub unsafe fn names(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        ret.reserve(self.generators.size());
        for g in rt::each(self.generators.begin().__i, self.generators.end().__i) {
            ret.push_back_copy_3(g.name());
        }
        core::mem::forget(_names);
    }

    /// Picks an applicable generator with the strategy, or nullptr.
    pub unsafe fn pick(&self, ctx: Ptr<GenContext>) -> Ptr<Generator> {
        let index = self.selector.arrow().pick::<*mut Generator>(
            self.candidates.p(),
            ctx.builder.rng(),
            Ptr::to(
                &mut rt::scoped::<function_2<*const Generator>>(rt::function!(
                    move |g: Ptr<Generator>| g.applicable(ctx)
                ))
                .0,
            ),
        );
        if index == NO_CHOICE { Ptr::null() } else { *self.candidates.index(index) }
    }
}

// --- selection strategies for generators -----------------------------------
//
// To add one: derive from Selector<Generator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn register_builtin_selectors(registry: Ptr<SelectorRegistry<Generator>>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Generator>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_string_view(*ADAPTIVE_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"weighted draw whose weights follow each generator's recent yield".p(),
                rt::zeroed!(allocator<i8>),
            );
            AdaptiveSelector::<Generator>::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrGeneratorSelector {
                let params = Ptr::new(params);
                let error = Ptr::new(error);
                rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
                if !read_weight_overrides(params, overrides.p(), error) {
                    return UniquePtrGeneratorSelector::from_ptrrtcvoid(Ptr::null());
                }
                let mut p = AdaptiveSelector::<Generator>::read_params(params);
                if !AdaptiveSelector::validate(p.p(), error) {
                    return UniquePtrGeneratorSelector::from_ptrrtcvoid(Ptr::null());
                }
                UniquePtrGeneratorSelector::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_i8::<10, _>(
                        Ptr::new(rt::literal(b"generator\0")),
                        overrides.p(),
                        p.p(),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Generator>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_string_view(*WEIGHTED_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"one weighted random draw among the applicable generators".p(),
                rt::zeroed!(allocator<i8>),
            );
            WeightedSelector::<Generator>::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrGeneratorSelector {
                let params = Ptr::new(params);
                let error = Ptr::new(error);
                rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
                if !read_weight_overrides(params, overrides.p(), error) {
                    return UniquePtrGeneratorSelector::from_ptrrtcvoid(Ptr::null());
                }
                // Names are checked against the generators in
                // Initialize().
                UniquePtrGeneratorSelector::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_string_pair::<10, Generator>(
                        Ptr::new(rt::literal(b"generator\0")),
                        overrides.p(),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    registry.set_default(*WEIGHTED_SELECTOR_NAME.p());
}

impl GeneratorSet {
    /// Generates roughly `count` statements at ctx.slot, appending them to
    /// `out`. Returns the number of generator invocations that produced code.
    pub unsafe fn generate(
        &self,
        ctx: Ptr<GenContext>,
        count: i32,
        out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ) -> i32 {
        let mut produced: i32 = 0;
        let saved_out = ctx.out;
        for _ in 0..count {
            let g = self.pick(ctx);
            if g.is_null() {
                break;
            }
            g.stats_mut().invocations.post_inc(0);
            let before = out.size();
            ctx.m().out = out;
            if g.cast::<FnGenerator>().generate(ctx, out) && out.size() > before {
                g.stats_mut().produced.post_inc(0);
                produced = produced.wrapping_add(1);
            } else {
                out.resize(before);
            }
        }
        ctx.m().out = saved_out;
        produced
    }

    pub unsafe fn components(&self, ret: Ptr<vector<Ptr<Component>, allocator<Ptr<Component>>>>) {
        *ret.m() = vector::new();
        let _components = rt::guard(ret);
        ret.reserve(self.generators.size());
        for g in rt::each(self.generators.begin().__i, self.generators.end().__i) {
            ret.push_back_move(g.get().cast());
        }
        core::mem::forget(_components);
    }
}

/// A generation context for inserting statements at `slot`: syntactic
/// context and visible variables are computed from the builder.
pub unsafe fn make_gen_context(
    ret: Ptr<GenContext>,
    builder: Ptr<Builder>,
    slot: Ptr<BuilderSlot>,
    generators: Ptr<GeneratorSet>,
    env: Ptr<Environment>,
) {
    ret.construct(builder, generators, env);
    let _ctx = rt::guard(ret);
    ret.m().slot = *slot;
    {
        rt::object!(BuilderContext, t = builder.context_at_slot(slot));
        ret.syntax.assign_move(t);
    }
    {
        rt::object!(vector<Variable, allocator<Variable>>, t = builder.visible_at_slot(slot));
        ret.visible.assign_move(t);
    }
    core::mem::forget(_ctx);
}

/// One list for each thread. The list is never deleted, so that the thread has
/// no destructor to run when it exits.
pub unsafe fn used_generators() -> Ptr<vector<Ptr<Generator>, allocator<Ptr<Generator>>>> {
    if !*USED_GENERATORS_USED_GUARD.p() {
        *USED_GENERATORS_USED.p().m() = rt::new_at(
            rt::operator_new(size_of::<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>())
                .cast::<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>(),
            vector::<Ptr<Generator>, allocator<Ptr<Generator>>>::new(),
        );
        *USED_GENERATORS_USED_GUARD.p().m() = true;
    }
    *USED_GENERATORS_USED.p()
}

rt::thread_local! { pub static USED_GENERATORS_USED: Ptr<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>; }

rt::thread_local! { pub static USED_GENERATORS_USED_GUARD: bool; }

/// The generators that produced output on this thread since the last
/// begin_generator_usage() (deduplicated). The engine credits them with the
/// execution of the mutation result and with its coverage, which feeds the
/// "adaptive" generator strategy.
pub unsafe fn begin_generator_usage() { used_generators().clear(); }

pub unsafe fn note_generator_used(g: Ptr<Generator>) {
    let used = used_generators();
    if eq_wrap_iter(find_wrap_iter::<_, _, *mut Generator>(used.begin_mut(), used.end_mut(), g.p()), used.end_mut()) {
        used.push_back_copy(g);
    }
}

pub unsafe fn generators_used(ret: Ptr<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>) {
    *ret.m() = vector::new_copy(used_generators());
}
